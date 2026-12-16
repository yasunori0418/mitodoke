//! 設定のモジュール。読む設定ファイルを決めて読み、検証する。設定ファイルのあるディレクトリからの相対パスも作る。

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::de::{Error as _, Unexpected};
use serde::{Deserialize, Deserializer};
use serde_yaml::Value;

use crate::builtin;

/// `--config` を省いたときに作業ディレクトリで読む設定ファイルの名前。
pub const FILE_NAME: &str = "mitodoke.yaml";

/// 読む設定ファイル。パスはシンボリックリンクを解決しない絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigFile {
    /// 設定ファイルの絶対パス。
    pub path: PathBuf,
    /// 設定ファイルのあるディレクトリの絶対パス。
    pub dir: PathBuf,
}

/// 設定ファイルを決められないか、読めないか、検証で拒んだ理由。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// 選んだパスに通常のファイルが無い。
    #[error("config file not found: {}", path.display())]
    NotFound { path: PathBuf },
    /// 設定ファイルを読めない。
    #[error("cannot read the config file {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// YAML として読めないか、規則を破る設定である。
    #[error("invalid config file {}: {message}", path.display())]
    Invalid { path: PathBuf, message: String },
    /// 組み込みの定義を削除または変更する設定である。
    #[error("config file {} changes the built-in definitions: {message}", path.display())]
    AltersBuiltin { path: PathBuf, message: String },
}

/// 読む設定ファイルを決める。`config` があればそのパス、無ければ作業ディレクトリの `mitodoke.yaml` を選ぶ。
/// 上のディレクトリは探さず、ファイルの中身は読まない。`working_dir` は絶対パスで渡す。
pub fn locate(working_dir: &Path, config: Option<&Path>) -> Result<ConfigFile, ConfigError> {
    debug_assert!(working_dir.is_absolute());
    let chosen = config.unwrap_or(Path::new(FILE_NAME));
    let path = fold(&working_dir.join(chosen));
    if !path.is_file() {
        return Err(ConfigError::NotFound { path });
    }
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    Ok(ConfigFile { path, dir })
}

impl ConfigFile {
    /// 絶対パスを、設定ファイルのあるディレクトリからの相対パスにする。ディレクトリの外なら `None` を返す。
    /// 渡されたパスの `.` と `..` は先に畳むので、`..` で始まる相対パスは返さない。
    pub fn relative(&self, path: &Path) -> Option<PathBuf> {
        fold(path)
            .strip_prefix(&self.dir)
            .ok()
            .map(Path::to_path_buf)
    }
}

/// `.` と `..` を文字の上で畳む。ファイルシステムは見ないので、シンボリックリンクは解決しない。
fn fold(path: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                folded.pop();
            }
            other => folded.push(other),
        }
    }
    folded
}

/// 型の置き場所。`path` は設定ファイルのあるディレクトリからの相対パスで、`.` を畳んである。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    #[serde(deserialize_with = "text")]
    pub path: PathBuf,
    #[serde(deserialize_with = "text")]
    pub title: String,
}

/// section の値 1 つと、その index.md の節の見出し。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    #[serde(deserialize_with = "text")]
    pub value: String,
    #[serde(deserialize_with = "text")]
    pub heading: String,
}

/// 検証した設定。省けるキーを省いた設定は、空の値を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// 型の名前から置き場所。
    pub locations: BTreeMap<String, Location>,
    pub test_categories: Vec<String>,
    /// 型の名前から section の値の列。値の列が空の型は持たない。
    pub sections: BTreeMap<String, Vec<Section>>,
    pub term_languages: Vec<String>,
    /// 型の名前から `stale_after` の間隔の日数。
    pub stale_after_days: BTreeMap<String, u32>,
}

/// 設定ファイルを読んで検証する。規則を破る設定は、最初に見つけた違反 1 つで拒む。
pub fn read(file: &ConfigFile) -> Result<Config, ConfigError> {
    std::fs::read_to_string(&file.path)
        .map_err(|source| ConfigError::Read {
            path: file.path.clone(),
            source,
        })
        .and_then(|text| parse(&text).map_err(|problem| problem.at(&file.path)))
}

/// 検証で見つけた違反 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Problem {
    Invalid(String),
}

impl Problem {
    fn at(self, path: &Path) -> ConfigError {
        let path = path.to_path_buf();
        match self {
            Self::Invalid(message) => ConfigError::Invalid { path, message },
        }
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem::Invalid(message.into()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    locations: BTreeMap<String, Location>,
    test_categories: Vec<Text>,
    sections: Option<BTreeMap<String, Option<Vec<Section>>>>,
    term_languages: Option<Vec<Text>>,
    stale_after_days: Option<BTreeMap<String, u32>>,
}

/// 列の要素にする文字列の欄。
#[derive(Deserialize)]
struct Text(#[serde(deserialize_with = "text")] String);

/// 文字列の欄を読む。引用符の無い null は拒み、数値と真偽値は書かれた文字のまま読む。
fn text<'de, D: Deserializer<'de>, T: From<String>>(deserializer: D) -> Result<T, D::Error> {
    Option::<String>::deserialize(deserializer)?
        .map(T::from)
        .ok_or_else(|| D::Error::invalid_type(Unexpected::Other("null"), &"a string"))
}

/// 設定の文字列を、読み込みとキーごとの規則のステップに順に通す。
fn parse(text: &str) -> Result<Config, Problem> {
    reject_duplicate_keys(text)
        .and_then(|()| deserialize(text))
        .map(config_of)
        .and_then(check_test_categories)
        .and_then(check_term_languages)
        .and_then(check_location_types)
        .and_then(fold_location_paths)
        .and_then(check_location_overlaps)
        .and_then(check_location_titles)
        .and_then(check_builtin_locations)
        .and_then(check_sections)
        .and_then(check_stale_after_days)
}

/// 型つきの読み込みは同じキーの重なりを後勝ちで通すので、先に `Value` として読んで拒む。
fn reject_duplicate_keys(text: &str) -> Result<(), Problem> {
    serde_yaml::from_str::<Value>(text)
        .map(|_| ())
        .map_err(|e| Problem::Invalid(e.to_string()))
}

/// 知らないキーと形の違う値を拒んで読む。中身の無い設定は必須のキーが無い設定として拒む。
fn deserialize(text: &str) -> Result<RawConfig, Problem> {
    serde_yaml::from_str::<Option<RawConfig>>(text)
        .map_err(|e| Problem::Invalid(e.to_string()))
        .and_then(|raw| {
            raw.ok_or_else(|| {
                Problem::Invalid(
                    "the file is empty; `locations` and `test_categories` are required".to_string(),
                )
            })
        })
}

/// 省けるキーを空の値にした設定にする。値の規則はまだ確かめない。
fn config_of(raw: RawConfig) -> Config {
    Config {
        locations: raw.locations,
        test_categories: raw.test_categories.into_iter().map(|t| t.0).collect(),
        sections: raw
            .sections
            .unwrap_or_default()
            .into_iter()
            .map(|(type_id, values)| (type_id, values.unwrap_or_default()))
            .collect(),
        term_languages: raw
            .term_languages
            .unwrap_or_default()
            .into_iter()
            .map(|t| t.0)
            .collect(),
        stale_after_days: raw.stale_after_days.unwrap_or_default(),
    }
}

/// モデルが持つ型の名前か。
fn is_model_type(type_id: &str) -> bool {
    builtin::type_def(type_id).is_some()
}

/// 区分の一覧が空でなく、重ならず、どの値もディレクトリの名前 1 つとして使えることを確かめる。
fn check_test_categories(config: Config) -> Result<Config, Problem> {
    let categories = &config.test_categories;
    if categories.is_empty() {
        return invalid("test_categories is empty");
    }
    let mut seen = BTreeSet::new();
    for category in categories {
        let unusable = category.is_empty()
            || category == "."
            || category == ".."
            || category.contains(['/', '\\', '\0']);
        if unusable {
            return invalid(format!(
                "test_categories has `{category}`, which is not a single directory name"
            ));
        }
        if !seen.insert(category) {
            return invalid(format!("test_categories has `{category}` more than once"));
        }
    }
    Ok(config)
}

/// 言語が英小文字・数字・アンダースコアだけの名前で、重ならないことを確かめる。
fn check_term_languages(config: Config) -> Result<Config, Problem> {
    let mut seen = BTreeSet::new();
    for language in &config.term_languages {
        let valid = !language.is_empty()
            && language
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !valid {
            return invalid(format!(
                "term_languages has `{language}`; use lowercase letters, digits and underscores"
            ));
        }
        if !seen.insert(language) {
            return invalid(format!("term_languages has `{language}` more than once"));
        }
    }
    Ok(config)
}

/// 置き場所の型が、モデルの型で、置き場所の決まった型でないことを確かめる。
fn check_location_types(config: Config) -> Result<Config, Problem> {
    for type_id in config.locations.keys() {
        if builtin::FIXED_LOCATION_TYPES.contains(&type_id.as_str()) {
            return invalid(format!(
                "locations has `{type_id}`, whose items live under {}/<category>/",
                builtin::TEST_ROOT
            ));
        }
        if !is_model_type(type_id) {
            return invalid(format!(
                "locations has `{type_id}`, which is not a type of the model"
            ));
        }
    }
    Ok(config)
}

/// 置き場所のパスの `.` を畳む。空のパス、絶対パス、`..` を含むパスは拒む。
fn fold_location_paths(mut config: Config) -> Result<Config, Problem> {
    for (type_id, location) in &mut config.locations {
        let Some(folded) = relative_location(&location.path) else {
            return invalid(format!(
                "locations.{type_id}.path `{}` is not a relative path inside the config directory",
                location.path.display()
            ));
        };
        location.path = folded;
    }
    Ok(config)
}

fn relative_location(path: &Path) -> Option<PathBuf> {
    let mut folded = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => folded.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!path.as_os_str().is_empty()).then_some(folded)
}

/// 畳んだパスの書き方。設定ファイルのあるディレクトリと同じパスは、空でなく `.` と書く。
fn shown(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        ".".to_string()
    } else {
        path.display().to_string()
    }
}

/// 2 つの型の置き場所が同じか入れ子になる設定と、置き場所がテストの置き場所と入れ子になる設定を拒む。
fn check_location_overlaps(config: Config) -> Result<Config, Problem> {
    let test_root = Path::new(builtin::TEST_ROOT);
    for (type_id, location) in &config.locations {
        let path = &location.path;
        if path.starts_with(test_root) || test_root.starts_with(path) {
            return invalid(format!(
                "locations.{type_id}.path `{}` overlaps {}, which the test categories own",
                shown(path),
                builtin::TEST_ROOT
            ));
        }
        for (other, other_location) in &config.locations {
            if other != type_id && other_location.path.starts_with(path) {
                return invalid(format!(
                    "locations.{type_id}.path `{}` contains or equals locations.{other}.path",
                    shown(path)
                ));
            }
        }
    }
    Ok(config)
}

/// 置き場所の題が空でないことを確かめる。
fn check_location_titles(config: Config) -> Result<Config, Problem> {
    match config
        .locations
        .iter()
        .find(|(_, l)| l.title.trim().is_empty())
    {
        Some((type_id, _)) => invalid(format!("locations.{type_id}.title is empty")),
        None => Ok(config),
    }
}

/// 置き場所の決まった型のほかの組み込みの型が、どれも置き場所を持つことを確かめる。
fn check_builtin_locations(config: Config) -> Result<Config, Problem> {
    let missing = builtin::TYPES.iter().find(|def| {
        !builtin::FIXED_LOCATION_TYPES.contains(&def.id) && !config.locations.contains_key(def.id)
    });
    match missing {
        Some(def) => invalid(format!(
            "locations has no entry for the built-in type `{}`",
            def.id
        )),
        None => Ok(config),
    }
}

/// section の型の名前と値と見出しを確かめ、値の列が空の型を除く。
fn check_sections(mut config: Config) -> Result<Config, Problem> {
    for (type_id, values) in &config.sections {
        if type_id == builtin::RISK {
            return invalid("sections has `risk`, whose values are the test_categories");
        }
        if !is_model_type(type_id) {
            return invalid(format!(
                "sections has `{type_id}`, which is not a type of the model"
            ));
        }
        let mut seen = BTreeSet::new();
        for section in values {
            if section.value.is_empty() {
                return invalid(format!("sections.{type_id} has an empty value"));
            }
            if !seen.insert(&section.value) {
                return invalid(format!(
                    "sections.{type_id} has the value `{}` more than once",
                    section.value
                ));
            }
            if section.heading.trim().is_empty() {
                return invalid(format!(
                    "sections.{type_id} has an empty heading for `{}`",
                    section.value
                ));
            }
        }
    }
    config.sections.retain(|_, values| !values.is_empty());
    Ok(config)
}

/// 間隔の型がモデルの型で、日数が 1 以上であることを確かめる。
fn check_stale_after_days(config: Config) -> Result<Config, Problem> {
    for (type_id, days) in &config.stale_after_days {
        if !is_model_type(type_id) {
            return invalid(format!(
                "stale_after_days has `{type_id}`, which is not a type of the model"
            ));
        }
        if *days == 0 {
            return invalid(format!(
                "stale_after_days.{type_id} is 0; use 1 or more days"
            ));
        }
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn tree(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        dir
    }

    fn assert_not_found(result: Result<ConfigFile, ConfigError>, expected: PathBuf) {
        match result {
            Err(ConfigError::NotFound { path }) => assert_eq!(path, expected),
            other => panic!("NotFound でない: {other:?}"),
        }
    }

    #[test]
    fn option_selects_file_in_another_directory() {
        let root = tree(&["work/mitodoke.yaml", "other/custom.yaml"]);
        let work = root.path().join("work");
        let other = root.path().join("other/custom.yaml");

        let config = locate(&work, Some(&other)).unwrap();

        assert_eq!(config.path, other);
        assert_eq!(config.dir, root.path().join("other"));
    }

    #[test]
    fn without_option_selects_working_directory_file() {
        let root = tree(&["work/mitodoke.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, None).unwrap();

        assert_eq!(config.path, work.join(FILE_NAME));
        assert_eq!(config.dir, work);
    }

    #[test]
    fn without_option_selects_working_directory_over_parent() {
        let root = tree(&["mitodoke.yaml", "work/mitodoke.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, None).unwrap();

        assert_eq!(config.path, work.join(FILE_NAME));
        assert_eq!(config.dir, work);
    }

    #[test]
    fn without_option_does_not_search_parent() {
        let root = tree(&["mitodoke.yaml", "work/doc.md"]);
        let work = root.path().join("work");

        assert_not_found(locate(&work, None), work.join(FILE_NAME));
    }

    #[test]
    fn without_option_and_no_file_anywhere_is_not_found() {
        let root = tree(&["work/doc.md"]);
        let work = root.path().join("work");

        assert_not_found(locate(&work, None), work.join(FILE_NAME));
    }

    #[test]
    fn option_to_missing_file_or_directory_is_not_found() {
        let root = tree(&["mitodoke.yaml", "other/custom.yaml"]);
        let missing = root.path().join("other/missing.yaml");

        assert_not_found(locate(root.path(), Some(&missing)), missing.clone());
        assert_not_found(
            locate(root.path(), Some(Path::new("other"))),
            root.path().join("other"),
        );
    }

    #[test]
    fn relative_option_is_joined_to_working_directory() {
        let root = tree(&["work/conf/custom.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, Some(Path::new("conf/custom.yaml"))).unwrap();

        assert_eq!(config.path, work.join("conf/custom.yaml"));
        assert!(config.path.is_absolute());
        assert_eq!(config.dir, work.join("conf"));
    }

    #[test]
    fn current_and_parent_components_are_folded() {
        let root = tree(&["work/mitodoke.yaml", "other/custom.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, Some(Path::new("./../other/./custom.yaml"))).unwrap();

        assert_eq!(
            config.path.as_os_str(),
            root.path().join("other/custom.yaml").as_os_str()
        );
        assert_eq!(
            config.dir.as_os_str(),
            root.path().join("other").as_os_str()
        );
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_kept_unresolved() {
        let root = tree(&["real/mitodoke.yaml"]);
        let link = root.path().join("link");
        std::os::unix::fs::symlink(root.path().join("real"), &link).unwrap();

        let config = locate(&link, None).unwrap();

        assert_eq!(config.path, link.join(FILE_NAME));
        assert_eq!(config.dir, link);
    }

    #[test]
    fn relative_distinguishes_paths_inside_and_outside_config_directory() {
        let root = tree(&["mitodoke.yaml"]);
        let config = locate(root.path(), None).unwrap();

        assert_eq!(
            config.relative(&root.path().join("docs/req/a.md")),
            Some(PathBuf::from("docs/req/a.md"))
        );
        assert_eq!(
            config
                .relative(&root.path().join("docs/./../b.md"))
                .unwrap()
                .as_os_str(),
            "b.md"
        );
        assert_eq!(config.relative(&root.path().join("../a.md")), None);
        assert_eq!(config.relative(Path::new("/elsewhere/a.md")), None);
        let sibling = format!("{}-sibling/a.md", root.path().display());
        assert_eq!(config.relative(Path::new(&sibling)), None);
    }

    #[test]
    fn not_found_message_names_the_path() {
        let error = ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        };

        assert_eq!(
            error.to_string(),
            "config file not found: /work/mitodoke.yaml"
        );
    }

    /// 組み込みの 10 型の置き場所と区分 1 つだけの設定。
    const BASE: &str = "\
locations:
  solution: {path: docs/solution, title: Solution}
  use_case: {path: docs/use-cases, title: Use cases}
  requirement: {path: docs/requirements, title: Requirements}
  design: {path: docs/design, title: Design}
  quality: {path: docs/quality, title: Quality}
  test_plan: {path: docs/test-plan, title: Test plan}
  infrastructure: {path: docs/infrastructure, title: Infrastructure}
  risk: {path: docs/risks, title: Risks}
  adr: {path: docs/adr, title: ADR}
  ubiquitous_term: {path: docs/ubiquitous-language, title: Ubiquitous language}
test_categories: [general]
";

    fn with(extra: &str) -> String {
        format!("{BASE}{extra}")
    }

    fn replacing(old: &str, new: &str) -> String {
        assert!(BASE.contains(old), "{old}");
        BASE.replace(old, new)
    }

    /// 読み込みのステップだけを通した、規則を確かめる前の設定。
    fn draft(text: &str) -> Config {
        reject_duplicate_keys(text)
            .and_then(|()| deserialize(text))
            .map(config_of)
            .unwrap_or_else(|p| panic!("読めない: {p:?}\n{text}"))
    }

    fn assert_invalid(result: Result<Config, Problem>, needle: &str) {
        match result {
            Err(Problem::Invalid(message)) => assert!(message.contains(needle), "{message}"),
            other => panic!("不正な設定として拒まれない: {other:?}"),
        }
    }

    #[test]
    fn parse_reads_minimal_config_with_empty_optional_values() {
        let config = parse(BASE).unwrap();

        assert_eq!(config.locations.len(), 10);
        assert_eq!(config.test_categories, ["general"]);
        assert!(config.sections.is_empty());
        assert!(config.term_languages.is_empty());
        assert!(config.stale_after_days.is_empty());
    }

    #[test]
    fn parse_reads_config_with_every_optional_key() {
        let text = replacing("docs/solution", "./docs/solution/")
            + "sections:\n  design:\n    - {value: scope, heading: Scope}\n"
            + "term_languages: [ja]\nstale_after_days: {solution: 90}\n";

        let config = parse(&text).unwrap();

        assert_eq!(
            config.locations["solution"],
            Location {
                path: PathBuf::from("docs/solution"),
                title: "Solution".to_string(),
            }
        );
        assert_eq!(
            config.sections["design"],
            [Section {
                value: "scope".to_string(),
                heading: "Scope".to_string(),
            }]
        );
        assert_eq!(config.term_languages, ["ja"]);
        assert_eq!(config.stale_after_days["solution"], 90);
    }

    #[test]
    fn parse_treats_empty_optional_values_as_absent() {
        let absent = parse(BASE).unwrap();
        for extra in [
            "sections:\nterm_languages:\nstale_after_days:\n",
            "sections: {}\nterm_languages: []\nstale_after_days: {}\n",
            "sections:\n  design:\n",
            "sections:\n  design: []\n",
        ] {
            assert_eq!(parse(&with(extra)).unwrap(), absent, "{extra}");
        }
    }

    #[test]
    fn parse_reports_the_first_violation_of_the_chain() {
        let text = BASE.replace("test_categories: [general]", "test_categories: []")
            + "term_languages: [JA]\n";

        assert_invalid(parse(&text), "test_categories is empty");
    }

    #[test]
    fn parse_runs_every_rule_step() {
        for (text, needle) in [
            (
                BASE.replace("[general]", "[a, a]"),
                "test_categories has `a` more",
            ),
            (with("term_languages: [JA]\n"), "term_languages has `JA`"),
            (
                BASE.replace("locations:\n", "locations:\n  spec: {path: s, title: S}\n"),
                "locations has `spec`",
            ),
            (
                replacing("docs/solution", "/solution"),
                "locations.solution.path `/solution` is not",
            ),
            (
                replacing("docs/solution", "docs/test"),
                "locations.solution.path `docs/test` overlaps",
            ),
            (
                replacing("title: Solution", "title: ''"),
                "locations.solution.title is empty",
            ),
            (
                replacing(&format!("  {SOLUTION}\n"), ""),
                "locations has no entry for",
            ),
            (with("sections: {risk: []}\n"), "sections has `risk`"),
            (
                with("stale_after_days: {solution: 0}\n"),
                "stale_after_days.solution is 0",
            ),
        ] {
            assert_invalid(parse(&text), needle);
        }
    }

    #[test]
    fn parse_rejects_empty_file_and_broken_yaml_with_their_reasons() {
        for (text, needle) in [
            ("", "the file is empty; `locations` and `test_categories`"),
            ("# comment only\n", "the file is empty"),
            ("locations: [\n", "did not find expected"),
        ] {
            assert_invalid(parse(text), needle);
        }
    }

    #[test]
    fn duplicate_keys_are_rejected_anywhere() {
        assert_eq!(reject_duplicate_keys(BASE), Ok(()));
        for text in [
            with("stale_after_days:\n  solution: 90\n  solution: 30\n"),
            format!("{BASE}test_categories: [other]\n"),
            with("sections:\n  design:\n    - {value: a, value: b, heading: A}\n"),
        ] {
            assert!(
                matches!(reject_duplicate_keys(&text), Err(Problem::Invalid(m)) if m.contains("duplicate entry")),
                "{text}"
            );
        }
    }

    #[test]
    fn deserialize_rejects_empty_file_missing_keys_unknown_keys_and_wrong_shapes() {
        for (text, needle) in [
            (String::new(), "empty"),
            ("# comment only\n".to_string(), "empty"),
            (
                "test_categories: [general]\n".to_string(),
                "missing field `locations`",
            ),
            (
                BASE.replace("test_categories: [general]\n", ""),
                "missing field `test_categories`",
            ),
            (with("stale_after: {}\n"), "unknown field `stale_after`"),
            (
                replacing(
                    "solution: {path: docs/solution, title: Solution}",
                    "solution: {path: docs/solution, title: Solution, heading: x}",
                ),
                "unknown field `heading`",
            ),
            (
                with("sections:\n  design:\n    - {value: a, heading: A, order: 1}\n"),
                "unknown field `order`",
            ),
            (
                replacing("title: Solution", "title: "),
                "locations.solution: invalid type: null",
            ),
            (with("stale_after_days: {solution: 1.5}\n"), "invalid type"),
            (with("stale_after_days: {solution: -1}\n"), "expected u32"),
            (with("stale_after_days: {solution: '90'}\n"), "invalid type"),
            (with("term_languages: ja\n"), "invalid type"),
            (with("custom: {}\n"), "unknown field `custom`"),
        ] {
            match deserialize(&text) {
                Err(Problem::Invalid(message)) => assert!(message.contains(needle), "{message}"),
                Ok(_) => panic!("拒まれない: {text}"),
            }
        }
    }

    /// 文字列の欄 1 つ。誤りの文が名指すキーと、欄に値を書いた設定を作る関数と、読んだ設定から欄の文字を取り出す関数。
    type TextField = (&'static str, fn(&str) -> String, fn(&Config) -> &str);

    const TEXT_FIELDS: [TextField; 6] = [
        (
            "locations.solution",
            |v| replacing("path: docs/solution", &format!("path: {v}")),
            |c| c.locations["solution"].path.to_str().unwrap(),
        ),
        (
            "locations.solution",
            |v| replacing("title: Solution", &format!("title: {v}")),
            |c| &c.locations["solution"].title,
        ),
        (
            "test_categories",
            |v| replacing("[general]", &format!("[{v}]")),
            |c| &c.test_categories[0],
        ),
        (
            "sections.design[0]",
            |v| {
                with(&format!(
                    "sections: {{design: [{{value: {v}, heading: A}}]}}\n"
                ))
            },
            |c| &c.sections["design"][0].value,
        ),
        (
            "sections.design[0]",
            |v| {
                with(&format!(
                    "sections: {{design: [{{value: a, heading: {v}}}]}}\n"
                ))
            },
            |c| &c.sections["design"][0].heading,
        ),
        (
            "term_languages",
            |v| with(&format!("term_languages: [{v}]\n")),
            |c| &c.term_languages[0],
        ),
    ];

    #[test]
    fn text_fields_reject_unquoted_null() {
        for (key, text, _) in TEXT_FIELDS {
            for written in ["~", "null", "Null", "NULL"] {
                assert_invalid(
                    parse(&text(written)),
                    &format!("{key}: invalid type: null, expected a string"),
                );
            }
        }
    }

    #[test]
    fn text_fields_keep_other_scalars_as_written() {
        for (key, text, read) in TEXT_FIELDS {
            for (written, expected) in [
                ("2026", "2026"),
                ("2026.0", "2026.0"),
                ("1e3", "1e3"),
                ("true", "true"),
                ("'null'", "null"),
                ("'~'", "~"),
            ] {
                let config = draft(&text(written));
                assert_eq!(read(&config), expected, "{key}: {written}");
            }
        }
    }

    #[test]
    fn test_categories_follow_directory_name_rules() {
        let categories = |list: &str| draft(&BASE.replace("test_categories: [general]", list));
        for (list, needle) in [
            ("test_categories: []", "test_categories is empty"),
            (
                "test_categories: [a, a]",
                "test_categories has `a` more than once",
            ),
            (
                "test_categories: [a/b]",
                "test_categories has `a/b`, which is not a single",
            ),
            (
                "test_categories: ['a\\b']",
                "test_categories has `a\\b`, which",
            ),
            ("test_categories: ['.']", "test_categories has `.`, which"),
            ("test_categories: ['..']", "test_categories has `..`, which"),
            ("test_categories: ['']", "test_categories has ``, which"),
            (
                "test_categories: [\"a\\0b\"]",
                "test_categories has `a\0b`, which",
            ),
        ] {
            assert_invalid(check_test_categories(categories(list)), needle);
        }
        let config =
            check_test_categories(categories("test_categories: [foundation, config-model]"));
        assert_eq!(
            config.unwrap().test_categories,
            ["foundation", "config-model"]
        );
    }

    #[test]
    fn term_languages_are_lowercase_names_without_duplicates() {
        for (list, needle) in [
            ("[JA]", "term_languages has `JA`; use lowercase"),
            ("[ja-jp]", "term_languages has `ja-jp`; use lowercase"),
            ("['']", "term_languages has ``; use lowercase"),
            ("[ja, ja]", "term_languages has `ja` more than once"),
        ] {
            assert_invalid(
                check_term_languages(draft(&with(&format!("term_languages: {list}\n")))),
                needle,
            );
        }
        let config =
            check_term_languages(draft(&with("term_languages: [ja, zh_hant, es_419]\n"))).unwrap();
        assert_eq!(config.term_languages, ["ja", "zh_hant", "es_419"]);
    }

    #[test]
    fn location_types_are_model_types_without_fixed_locations() {
        let add =
            |line: &str| draft(&BASE.replace("locations:\n", &format!("locations:\n  {line}\n")));
        for type_id in ["test_condition", "test_case"] {
            assert_invalid(
                check_location_types(add(&format!("{type_id}: {{path: docs/x, title: X}}"))),
                &format!("locations has `{type_id}`, whose items live under docs/test/<category>/"),
            );
        }
        assert_invalid(
            check_location_types(add("spec: {path: docs/spec, title: Spec}")),
            "locations has `spec`, which is not",
        );
        assert!(check_location_types(draft(BASE)).is_ok());
    }

    const SOLUTION: &str = "solution: {path: docs/solution, title: Solution}";

    #[test]
    fn location_paths_are_folded_relative_paths() {
        for path in ["''", "/docs/solution", "docs/../solution"] {
            let config = draft(&replacing(
                SOLUTION,
                &format!("solution: {{path: {path}, title: S}}"),
            ));
            assert_invalid(
                fold_location_paths(config),
                &format!(
                    "locations.solution.path `{}` is not",
                    path.trim_matches('\'')
                ),
            );
        }
        let config = draft(&replacing(
            SOLUTION,
            "solution: {path: ./docs/./sol/, title: S}",
        ));
        let folded = fold_location_paths(config).unwrap();
        assert_eq!(folded.locations["solution"].path, PathBuf::from("docs/sol"));
    }

    #[test]
    fn location_paths_do_not_overlap_each_other_or_test_root() {
        let overlap = |path: &str| {
            let config = draft(&replacing(
                SOLUTION,
                &format!("solution: {{path: '{path}', title: S}}"),
            ));
            check_location_overlaps(fold_location_paths(config).unwrap())
        };
        for (path, needle) in [
            ("docs/test", "overlaps docs/test"),
            ("docs/test/x", "overlaps docs/test"),
            ("docs", "overlaps docs/test"),
            ("./", "path `.` overlaps docs/test"),
            ("docs/design", "contains or equals locations.solution.path"),
            (
                "./docs/design/",
                "contains or equals locations.solution.path",
            ),
            (
                "docs/design/sub",
                "contains or equals locations.solution.path",
            ),
        ] {
            assert_invalid(overlap(path), needle);
        }
        assert!(overlap("docs/testing").is_ok());
        assert!(overlap("solution").is_ok());
    }

    #[test]
    fn location_titles_are_not_empty() {
        let config = draft(&replacing(
            SOLUTION,
            "solution: {path: docs/solution, title: ' '}",
        ));
        assert_invalid(
            check_location_titles(config),
            "locations.solution.title is empty",
        );
        assert!(check_location_titles(draft(BASE)).is_ok());
    }

    #[test]
    fn every_builtin_type_without_fixed_location_has_a_location() {
        let config = draft(&replacing(&format!("  {SOLUTION}\n"), ""));
        assert_invalid(
            check_builtin_locations(config),
            "no entry for the built-in type `solution`",
        );
        assert!(check_builtin_locations(draft(BASE)).is_ok());
    }

    #[test]
    fn sections_follow_type_and_value_rules() {
        let sections = |body: &str| check_sections(draft(&with(&format!("sections:\n{body}"))));
        for (body, needle) in [
            (
                "  risk:\n    - {value: a, heading: A}\n",
                "sections has `risk`",
            ),
            ("  risk: []\n", "sections has `risk`"),
            ("  spec: []\n", "sections has `spec`, which is not"),
            (
                "  design:\n    - {value: a, heading: A}\n    - {value: a, heading: B}\n",
                "sections.design has the value `a` more than once",
            ),
            (
                "  design:\n    - {value: a, heading: ''}\n",
                "sections.design has an empty heading for `a`",
            ),
            (
                "  design:\n    - {value: '', heading: A}\n",
                "sections.design has an empty value",
            ),
        ] {
            assert_invalid(sections(body), needle);
        }
        let config = sections(
            "  design:\n    - {value: a, heading: A}\n  adr:\n    - {value: a, heading: A}\n  test_case:\n    - {value: b, heading: B}\n  test_condition:\n    - {value: c, heading: C}\n  quality: []\n",
        )
        .unwrap();
        assert_eq!(config.sections["design"][0].value, "a");
        assert_eq!(config.sections["adr"][0].heading, "A");
        assert_eq!(config.sections["test_case"][0].value, "b");
        assert_eq!(config.sections["test_condition"][0].value, "c");
        assert!(!config.sections.contains_key("quality"));
    }

    #[test]
    fn stale_after_days_are_positive_for_model_types() {
        assert_invalid(
            check_stale_after_days(draft(&with("stale_after_days: {spec: 30}\n"))),
            "stale_after_days has `spec`, which is not",
        );
        assert_invalid(
            check_stale_after_days(draft(&with("stale_after_days: {solution: 0}\n"))),
            "stale_after_days.solution is 0; use 1 or more",
        );
        let config =
            check_stale_after_days(draft(&with("stale_after_days: {solution: 90, adr: 1}\n")))
                .unwrap();
        assert_eq!(config.stale_after_days["solution"], 90);
        assert_eq!(config.stale_after_days["adr"], 1);
    }

    #[test]
    fn read_names_the_file_in_errors() {
        let root = tree(&["mitodoke.yaml"]);
        let file = locate(root.path(), None).unwrap();

        for (text, reason) in [
            ("unknown: 1\n", "unknown field `unknown`"),
            ("locations: [\n", "did not find expected"),
        ] {
            fs::write(&file.path, text).unwrap();
            let error = read(&file).unwrap_err();

            assert!(matches!(error, ConfigError::Invalid { .. }), "{error:?}");
            let message = error.to_string();
            let start = format!("invalid config file {}: ", file.path.display());
            assert!(message.starts_with(&start), "{message}");
            assert!(message.contains(reason), "{message}");
        }
        let missing = ConfigFile {
            path: root.path().join("missing.yaml"),
            dir: root.path().to_path_buf(),
        };
        let error = read(&missing).unwrap_err();
        assert!(
            matches!(&error, ConfigError::Read { source, .. } if source.kind() == io::ErrorKind::NotFound),
            "{error:?}"
        );
        let start = format!("cannot read the config file {}: ", missing.path.display());
        assert!(error.to_string().starts_with(&start), "{error}");
    }
}
