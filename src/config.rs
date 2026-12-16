//! 設定のモジュール。読む設定ファイルを決めて読み、検証する。設定ファイルのあるディレクトリからの相対パスも作る。

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;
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
    pub path: PathBuf,
    pub title: String,
}

/// section の値 1 つと、その index.md の節の見出し。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub value: String,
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
    test_categories: Vec<String>,
    sections: Option<BTreeMap<String, Option<Vec<Section>>>>,
    term_languages: Option<Vec<String>>,
    stale_after_days: Option<BTreeMap<String, u32>>,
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
        test_categories: raw.test_categories,
        sections: raw
            .sections
            .unwrap_or_default()
            .into_iter()
            .map(|(type_id, values)| (type_id, values.unwrap_or_default()))
            .collect(),
        term_languages: raw.term_languages.unwrap_or_default(),
        stale_after_days: raw.stale_after_days.unwrap_or_default(),
    }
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
        if builtin::type_def(type_id).is_none() {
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
        if builtin::type_def(type_id).is_none() {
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
        if builtin::type_def(type_id).is_none() {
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
}
