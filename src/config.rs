//! 設定のモジュール。読む設定ファイルを決めて読み、検証する。設定ファイルのあるディレクトリからの相対パスも作る。

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;
use serde_yaml::Value;

use crate::builtin;
use crate::outturn::Strength;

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
    let path = path_of(working_dir, config);
    if !path.is_file() {
        return Err(ConfigError::NotFound { path });
    }
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    Ok(ConfigFile { path, dir })
}

/// 設定ファイルの絶対パスを決める。`config` があればそのパス、無ければ作業ディレクトリの `mitodoke.yaml` にする。
/// ファイルがあるかは確かめない。`working_dir` は絶対パスで渡す。
pub fn path_of(working_dir: &Path, config: Option<&Path>) -> PathBuf {
    debug_assert!(working_dir.is_absolute());
    let chosen = config.unwrap_or(Path::new(FILE_NAME));
    fold(&working_dir.join(chosen))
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

/// level の導出表。`rows` の 1 行は `axes` の順の軸の値と、最後の level の値である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskMatrix {
    pub axes: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// 組み込みの型 1 つに加える独自のフィールドと relation の張り先。sara の model.yaml の書き方のまま持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Addition {
    pub type_id: String,
    pub fields: Vec<Value>,
    pub allowed_targets: Vec<Value>,
    /// 設定に書いた項目そのもの。組み込みの型の属性を書いていないかを確かめるのに使う。
    definition: Value,
}

/// 独自の定義。型と relation の定義は sara の model.yaml の書き方のまま持つ。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Custom {
    /// 組み込みの型への追加。設定に書いた順に並ぶ。
    pub additions: Vec<Addition>,
    /// 独自の型の定義。
    pub item_types: Vec<Value>,
    /// 独自の relation の定義。
    pub relations: Vec<Value>,
}

/// 設定に書くコマンドの段 1 つ。段を並べると、前の段の標準出力を次の段の標準入力につなぐ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandStage {
    /// 起動するコマンド。`PATH` から探す。
    pub command: String,
    pub args: Vec<String>,
}

/// 対象外にした品質特性 1 つと、その理由。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualityCharacteristicExclusion {
    pub quality_characteristic: String,
    pub reason: String,
}

/// テスト資産の一覧から外す資産 1 つと、その理由。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestAssetExclusion {
    /// 外す資産の資産識別子。書かれたままの文字列で、パスとして解釈しない。
    pub resource: String,
    pub reason: String,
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
    /// 設定に書いた導出表。書いていなければ `None`。
    pub risk_matrix: Option<RiskMatrix>,
    /// 再確認待ちを伝播させる独自の relation の名前。
    pub propagating_relations: Vec<String>,
    pub custom: Custom,
    /// 人の識別子を取るコマンドの段の列。空ならコマンドは無い。
    pub human_id_command: Vec<CommandStage>,
    /// `verify` の対話が item を表示するコマンド。書いていなければ `None`。
    pub viewer_command: Option<CommandStage>,
    /// `verify` がコメントを書かせるコマンド。書いていなければ `None`。
    pub editor_command: Option<CommandStage>,
    /// 対象外にした品質特性の宣言。空なら対象外の特性は無い。
    pub quality_characteristic_exclusions: Vec<QualityCharacteristicExclusion>,
    /// 契約名から、設定に書いた強さ。書いていない契約は持たない。
    pub inspection_strengths: BTreeMap<String, Strength>,
    /// テスト資産を列挙するコマンド。外側がコマンド、内側が段の列。空ならコマンドは無い。
    pub test_asset_commands: Vec<Vec<CommandStage>>,
    /// テスト資産の一覧のファイル。設定ファイルのあるディレクトリからの相対パスで、`.` を畳んである。
    pub test_asset_files: Vec<PathBuf>,
    /// テスト資産の一覧から外す資産の宣言。空なら外す資産は無い。
    pub test_asset_exclusions: Vec<TestAssetExclusion>,
    /// 更新漏れの比較で除く行の、先頭の文字列。書かれたままの文字列で、空なら除く行は無い。
    pub generated_update_excluded_prefixes: Vec<String>,
}

impl Config {
    /// `check` でその契約の指摘に働く強さ。設定に無ければ、つながりの欠けと見直しの義務の契約は報告、ほかは失敗にする。
    pub fn strength_of(&self, inspection: &str) -> Strength {
        let reported = builtin::CONNECTION_CONTRACTS.contains(&inspection)
            || builtin::REVIEW_OBLIGATION_CONTRACTS.contains(&inspection);
        let default = if reported {
            Strength::Report
        } else {
            Strength::Failure
        };
        let set = self.inspection_strengths.get(inspection).copied();
        set.unwrap_or(default)
    }

    /// 働く導出表。設定に無ければ既定の表を返す。
    pub fn risk_matrix_or_default(&self) -> RiskMatrix {
        self.risk_matrix.clone().unwrap_or_else(|| RiskMatrix {
            axes: [builtin::LIKELIHOOD, builtin::IMPACT]
                .map(str::to_string)
                .to_vec(),
            rows: builtin::DEFAULT_RISK_MATRIX
                .iter()
                .map(|row| row.map(str::to_string).to_vec())
                .collect(),
        })
    }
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
    AltersBuiltin(String),
}

impl Problem {
    fn at(self, path: &Path) -> ConfigError {
        let path = path.to_path_buf();
        match self {
            Self::Invalid(message) => ConfigError::Invalid { path, message },
            Self::AltersBuiltin(message) => ConfigError::AltersBuiltin { path, message },
        }
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem::Invalid(message.into()))
}

fn alters<T>(message: impl Into<String>) -> Result<T, Problem> {
    Err(Problem::AltersBuiltin(message.into()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    locations: BTreeMap<String, Location>,
    test_categories: Vec<String>,
    sections: Option<BTreeMap<String, Option<Vec<Section>>>>,
    term_languages: Option<Vec<String>>,
    stale_after_days: Option<BTreeMap<String, u32>>,
    risk_matrix: Option<RawRiskMatrix>,
    propagating_relations: Option<Vec<String>>,
    custom: Option<RawCustom>,
    human_id_command: Option<Vec<RawCommandStage>>,
    viewer_command: Option<RawCommand>,
    editor_command: Option<RawCommand>,
    quality_characteristic_exclusions: Option<Vec<QualityCharacteristicExclusion>>,
    inspection_strengths: Option<BTreeMap<String, RawStrength>>,
    test_asset_commands: Option<Vec<Vec<RawCommandStage>>>,
    test_asset_files: Option<Vec<PathBuf>>,
    test_asset_exclusions: Option<Vec<TestAssetExclusion>>,
    generated_update_excluded_prefixes: Option<Vec<String>>,
}

/// 設定に書く強さの綴り。
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawStrength {
    Failure,
    Report,
}

/// `args` を省くか null にした段は、引数の無い段として読む。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCommandStage {
    command: String,
    args: Option<Vec<String>>,
}

/// 中身が空の `viewer_command` と `editor_command` を省いたときと同じに扱うために、キーの有無を残して読む。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCommand {
    command: Option<String>,
    args: Option<Vec<String>>,
}

/// 中身が空の `risk_matrix` を省いたときと同じに扱うために、キーの有無を残して読む。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRiskMatrix {
    axes: Option<Vec<String>>,
    rows: Option<Vec<Vec<String>>>,
}

/// `custom` の中は sara-core の読み方に従い、知らないキーを拒まない。
#[derive(Default, Deserialize)]
struct RawCustom {
    item_types: Option<Vec<Value>>,
    relations: Option<Vec<Value>>,
}

/// 設定の文字列を、読み込みとキーごとの規則のステップに順に通す。
fn parse(text: &str) -> Result<Config, Problem> {
    reject_duplicate_keys(text)
        .and_then(|()| reject_non_strings(text))
        .and_then(|()| deserialize(text))
        .map(config_of)
        .and_then(check_custom_ids)
        .and_then(check_builtin_attributes)
        .and_then(check_builtin_relations)
        .and_then(check_field_names)
        .and_then(check_test_categories)
        .and_then(check_term_languages)
        .and_then(check_location_types)
        .and_then(fold_location_paths)
        .and_then(check_location_overlaps)
        .and_then(check_location_titles)
        .and_then(check_builtin_locations)
        .and_then(check_sections)
        .and_then(check_stale_after_days)
        .and_then(check_risk_matrix)
        .and_then(check_propagating_relations)
        .and_then(check_human_id_command)
        .and_then(check_viewer_and_editor_commands)
        .and_then(check_quality_characteristic_exclusions)
        .and_then(check_inspection_strengths)
        .and_then(check_test_asset_commands)
        .and_then(fold_test_asset_files)
        .and_then(check_test_asset_exclusions)
        .and_then(check_generated_update_excluded_prefixes)
}

/// 文字列の欄と、キーに書く型の名前と契約名を調べ、YAML が数値・真偽値・null として読む値を拒む。
/// 型つきの読み込みは引用符の無い数値を文字列として通すので、先に `Value` として読んで調べる。
fn reject_non_strings(text: &str) -> Result<(), Problem> {
    let root: Value = serde_yaml::from_str(text).map_err(|e| Problem::Invalid(e.to_string()))?;
    for key in [
        "locations",
        "sections",
        "stale_after_days",
        "inspection_strengths",
    ] {
        for (name, _) in entries_at(&root, key) {
            check_text(Some(name), || format!("a key of {key}"))?;
        }
    }
    for (name, location) in entries_at(&root, "locations") {
        let at = format!("locations.{}", name.as_str().unwrap_or_default());
        check_texts(location, &["path", "title"], &at)?;
    }
    for (name, sections) in entries_at(&root, "sections") {
        for (i, section) in sections.as_sequence().into_iter().flatten().enumerate() {
            let at = format!("sections.{}[{i}]", name.as_str().unwrap_or_default());
            check_texts(section, &["value", "heading"], &at)?;
        }
    }
    for key in ["test_categories", "term_languages", "propagating_relations"] {
        check_text_list(root.get(key), key)?;
    }
    if let Some(matrix) = root.get("risk_matrix") {
        check_text_list(matrix.get("axes"), "risk_matrix.axes")?;
        for (i, row) in seq_at(matrix, "rows").iter().enumerate() {
            check_text_list(Some(row), &format!("risk_matrix.rows[{i}]"))?;
        }
    }
    for (i, stage) in seq_at(&root, "human_id_command").iter().enumerate() {
        check_stage_texts(stage, &format!("human_id_command[{i}]"))?;
    }
    for key in ["viewer_command", "editor_command"] {
        if let Some(command) = root.get(key) {
            check_stage_texts(command, key)?;
        }
    }
    for (i, exclusion) in seq_at(&root, "quality_characteristic_exclusions")
        .iter()
        .enumerate()
    {
        let at = format!("quality_characteristic_exclusions[{i}]");
        check_texts(exclusion, &["quality_characteristic", "reason"], &at)?;
    }
    for (name, strength) in entries_at(&root, "inspection_strengths") {
        let name = name.as_str().unwrap_or_default();
        check_text(Some(strength), || format!("inspection_strengths.{name}"))?;
    }
    for (i, stages) in seq_at(&root, "test_asset_commands").iter().enumerate() {
        for (j, stage) in stages.as_sequence().into_iter().flatten().enumerate() {
            check_stage_texts(stage, &format!("test_asset_commands[{i}][{j}]"))?;
        }
    }
    check_text_list(root.get("test_asset_files"), "test_asset_files")?;
    for (i, exclusion) in seq_at(&root, "test_asset_exclusions").iter().enumerate() {
        let at = format!("test_asset_exclusions[{i}]");
        check_texts(exclusion, &["resource", "reason"], &at)?;
    }
    check_text_list(
        root.get("generated_update_excluded_prefixes"),
        "generated_update_excluded_prefixes",
    )?;
    root.get("custom").map_or(Ok(()), check_custom_texts)
}

fn check_stage_texts(stage: &Value, at: &str) -> Result<(), Problem> {
    check_texts(stage, &["command"], at)?;
    check_text_list(stage.get("args"), &format!("{at}.args"))
}

/// 列や対応を書いた欄と、sara-core が読まないキーは、sara-core の読み込みに任せる。
fn check_custom_texts(custom: &Value) -> Result<(), Problem> {
    for (i, item_type) in seq_at(custom, "item_types").iter().enumerate() {
        check_item_type_texts(item_type, &format!("custom.item_types[{i}]"))?;
    }
    for (i, relation) in seq_at(custom, "relations").iter().enumerate() {
        let at = format!("custom.relations[{i}]");
        check_texts(relation, &["id", "display_name", "inverse"], &at)?;
    }
    Ok(())
}

fn check_item_type_texts(item_type: &Value, at: &str) -> Result<(), Problem> {
    check_texts(
        item_type,
        &["id", "display_name", "prefix", "id_format"],
        at,
    )?;
    check_text_list(item_type.get("parent_types"), &format!("{at}.parent_types"))?;
    for (i, target) in seq_at(item_type, "allowed_targets").iter().enumerate() {
        let at = format!("{at}.allowed_targets[{i}]");
        check_texts(target, &["relation"], &at)?;
        check_text_list(target.get("targets"), &format!("{at}.targets"))?;
    }
    for (i, field) in seq_at(item_type, "fields").iter().enumerate() {
        let at = format!("{at}.fields[{i}]");
        check_texts(field, &["name", "display_name"], &at)?;
        // タグの無い null の `placeholder` は、sara-core が値の無いものとして読む。
        if field.get("placeholder") != Some(&Value::Null) {
            check_texts(field, &["placeholder"], &at)?;
        }
        if let Some(field_type) = field.get("field_type") {
            check_text_list(field_type.get("values"), &format!("{at}.field_type.values"))?;
        }
    }
    Ok(())
}

fn check_texts(value: &Value, keys: &[&str], at: &str) -> Result<(), Problem> {
    keys.iter()
        .try_for_each(|key| check_text(value.get(key), || format!("{at}.{key}")))
}

fn check_text_list(list: Option<&Value>, at: &str) -> Result<(), Problem> {
    let values = list.and_then(Value::as_sequence).into_iter().flatten();
    for (i, value) in values.enumerate() {
        check_text(Some(value), || format!("{at}[{i}]"))?;
    }
    Ok(())
}

fn check_text(value: Option<&Value>, at: impl Fn() -> String) -> Result<(), Problem> {
    match value.and_then(not_string) {
        Some(kind) => invalid(format!(
            "{}: YAML reads this value as {kind}, not a string; enclose it in quotes",
            at()
        )),
        None => Ok(()),
    }
}

/// YAML が数値・真偽値・null として読む値の呼び方。ほかの値なら `None` を返す。タグは除いて調べる。
fn not_string(value: &Value) -> Option<&'static str> {
    match value {
        Value::Null => Some("null"),
        Value::Bool(_) => Some("a boolean"),
        Value::Number(_) => Some("a number"),
        Value::Tagged(tagged) => not_string(&tagged.value),
        Value::String(_) | Value::Sequence(_) | Value::Mapping(_) => None,
    }
}

/// 型つきの読み込みは同じキーの重なりを後勝ちで通すので、先に `Value` として読んで拒む。
fn reject_duplicate_keys(text: &str) -> Result<(), Problem> {
    serde_yaml::from_str::<Value>(text)
        .map(|_| ())
        .map_err(|e| {
            let mut message = e.to_string();
            // 64 ビットに収まらず 128 ビットに収まる整数は `Value` に読めず、欄によらずここで誤りになる。
            if message.contains("expected any YAML value") {
                message.push_str("; if it is meant to be a string, enclose it in quotes");
            }
            Problem::Invalid(message)
        })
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
        risk_matrix: raw.risk_matrix.and_then(risk_matrix_of),
        propagating_relations: raw.propagating_relations.unwrap_or_default(),
        custom: custom_of(raw.custom.unwrap_or_default()),
        human_id_command: raw
            .human_id_command
            .unwrap_or_default()
            .into_iter()
            .map(stage_of)
            .collect(),
        viewer_command: raw.viewer_command.and_then(command_of),
        editor_command: raw.editor_command.and_then(command_of),
        quality_characteristic_exclusions: raw
            .quality_characteristic_exclusions
            .unwrap_or_default(),
        inspection_strengths: raw
            .inspection_strengths
            .unwrap_or_default()
            .into_iter()
            .map(|(name, strength)| (name, strength_of(strength)))
            .collect(),
        test_asset_commands: raw
            .test_asset_commands
            .unwrap_or_default()
            .into_iter()
            .map(|stages| stages.into_iter().map(stage_of).collect())
            .collect(),
        test_asset_files: raw.test_asset_files.unwrap_or_default(),
        test_asset_exclusions: raw.test_asset_exclusions.unwrap_or_default(),
        generated_update_excluded_prefixes: raw
            .generated_update_excluded_prefixes
            .unwrap_or_default(),
    }
}

fn stage_of(raw: RawCommandStage) -> CommandStage {
    CommandStage {
        command: raw.command,
        args: raw.args.unwrap_or_default(),
    }
}

/// 要素のある `args` だけを書いたコマンドは、`command` を空にして残し、ビューアとエディタのステップで拒む。
fn command_of(raw: RawCommand) -> Option<CommandStage> {
    let args = raw.args.unwrap_or_default();
    (raw.command.is_some() || !args.is_empty()).then(|| CommandStage {
        command: raw.command.unwrap_or_default(),
        args,
    })
}

fn strength_of(raw: RawStrength) -> Strength {
    match raw {
        RawStrength::Failure => Strength::Failure,
        RawStrength::Report => Strength::Report,
    }
}

/// `axes` と `rows` の片方だけを書いた導出表は、もう片方を空にして残し、導出表のステップで拒む。
fn risk_matrix_of(raw: RawRiskMatrix) -> Option<RiskMatrix> {
    (raw.axes.is_some() || raw.rows.is_some()).then(|| RiskMatrix {
        axes: raw.axes.unwrap_or_default(),
        rows: raw.rows.unwrap_or_default(),
    })
}

/// 型の定義を、組み込みの型と同じ `id` の項目（追加）と独自の型に分ける。
fn custom_of(raw: RawCustom) -> Custom {
    let mut custom = Custom {
        relations: raw.relations.unwrap_or_default(),
        ..Custom::default()
    };
    for definition in raw.item_types.unwrap_or_default() {
        match str_at(&definition, "id").filter(|id| builtin::type_def(id).is_some()) {
            Some(id) => custom.additions.push(Addition {
                type_id: id.to_string(),
                fields: seq_at(&definition, "fields").to_vec(),
                allowed_targets: seq_at(&definition, "allowed_targets").to_vec(),
                definition,
            }),
            None => custom.item_types.push(definition),
        }
    }
    custom
}

/// モデルが持つ型の名前か。組み込みの型と独自の型を数える。
fn is_model_type(config: &Config, type_id: &str) -> bool {
    let mut custom_types = config.custom.item_types.iter();
    builtin::type_def(type_id).is_some() || custom_types.any(|t| str_at(t, "id") == Some(type_id))
}

fn str_at<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn seq_at<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_sequence)
        .map_or(&[], Vec::as_slice)
}

fn entries_at<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = (&'a Value, &'a Value)> {
    let map = value.get(key).and_then(Value::as_mapping);
    map.into_iter().flatten()
}

/// relation の向き。sara-core は `upstream` のほかに、タグで書いた `!upstream` も受け付ける。
fn direction(relation: &Value) -> Option<String> {
    match relation.get("direction")? {
        Value::Tagged(tagged) => Some(tagged.tag.to_string().trim_start_matches('!').to_string()),
        other => other.as_str().map(str::to_string),
    }
}

/// 独自の型・組み込みの型への追加・独自の relation の `id` の重なりと、`prefix` の重なりを拒む。
fn check_custom_ids(config: Config) -> Result<Config, Problem> {
    let custom = &config.custom;
    let mut types = BTreeSet::new();
    let ids = custom
        .additions
        .iter()
        .map(|a| a.type_id.as_str())
        .chain(custom.item_types.iter().filter_map(|t| str_at(t, "id")));
    for id in ids {
        if !types.insert(id) {
            return invalid(format!("custom.item_types defines `{id}` more than once"));
        }
    }
    let mut relations = BTreeSet::new();
    for id in custom.relations.iter().filter_map(|r| str_at(r, "id")) {
        if !relations.insert(id) {
            return invalid(format!("custom.relations defines `{id}` more than once"));
        }
    }
    let mut prefixes: BTreeSet<&str> = builtin::TYPES.iter().map(|t| t.prefix).collect();
    for item_type in &custom.item_types {
        if let Some(prefix) = str_at(item_type, "prefix")
            && !prefixes.insert(prefix)
        {
            let id = str_at(item_type, "id").unwrap_or_default();
            return invalid(format!(
                "custom.item_types `{id}` reuses the prefix `{prefix}`"
            ));
        }
    }
    Ok(config)
}

/// 組み込みの型の定義のうち、設定で書けない属性。
const BUILTIN_ATTRIBUTES: [&str; 4] = ["display_name", "prefix", "id_format", "parent_types"];

/// 組み込みの型への追加に、組み込みの型の属性を書いた設定を拒む。値が組み込みの定義と同じでも拒む。
/// 追加は sara-core が型の定義として読まないので、`fields` と `allowed_targets` が列であることもここで確かめる。
fn check_builtin_attributes(config: Config) -> Result<Config, Problem> {
    for addition in &config.custom.additions {
        if let Some(attribute) = BUILTIN_ATTRIBUTES
            .iter()
            .find(|a| addition.definition.get(**a).is_some())
        {
            return alters(format!(
                "custom.item_types `{}` sets `{attribute}` of the built-in type",
                addition.type_id
            ));
        }
        let not_list = ["fields", "allowed_targets"].into_iter().find(|key| {
            let value = addition.definition.get(key);
            value.is_some_and(|v| !v.is_null() && !v.is_sequence())
        });
        if let Some(key) = not_list {
            return invalid(format!(
                "custom.item_types `{}` has `{key}`, which is not a list",
                addition.type_id
            ));
        }
    }
    Ok(config)
}

/// 組み込みの relation を定義し直す設定を拒む。組み込みの型に加えてよい relation は、上流を向く独自の
/// relation で、張り先が独自の型だけのものに限る。
fn check_builtin_relations(config: Config) -> Result<Config, Problem> {
    let custom = &config.custom;
    if let Some(id) = custom
        .relations
        .iter()
        .filter_map(|r| str_at(r, "id"))
        .find(|id| builtin::is_relation(id))
    {
        return alters(format!(
            "custom.relations redefines the built-in relation `{id}`"
        ));
    }
    let custom_types: BTreeSet<&str> = custom
        .item_types
        .iter()
        .filter_map(|t| str_at(t, "id"))
        .collect();
    for addition in &custom.additions {
        let type_id = &addition.type_id;
        for target in &addition.allowed_targets {
            let relation = str_at(target, "relation").unwrap_or_default();
            if builtin::is_relation(relation) {
                return alters(format!(
                    "custom.item_types `{type_id}` adds targets to the built-in relation `{relation}`"
                ));
            }
            // `custom.relations` に無い relation は向きが分からないので通し、sara-core の読み込みに任せる。
            let direction = custom
                .relations
                .iter()
                .find(|r| str_at(r, "id") == Some(relation))
                .and_then(direction);
            if direction.is_some_and(|d| d != "upstream") {
                return alters(format!(
                    "custom.item_types `{type_id}` adds `{relation}`, which is not an upstream relation"
                ));
            }
            if let Some(t) = seq_at(target, "targets")
                .iter()
                .filter_map(Value::as_str)
                .find(|t| !custom_types.contains(t))
            {
                return alters(format!(
                    "custom.item_types `{type_id}` points `{relation}` at `{t}`, which is not a custom type"
                ));
            }
        }
    }
    Ok(config)
}

/// 独自のフィールドの名前が、使えない名前・組み込みのフィールド・用語の名前のフィールドと重ならず、
/// 同じ型の中で重ならないことを確かめる。組み込みの型への追加は組み込みの定義の変更として拒む。
fn check_field_names(config: Config) -> Result<Config, Problem> {
    for addition in &config.custom.additions {
        let def =
            builtin::type_def(&addition.type_id).expect("additions exist only for built-in types");
        let term_names: Vec<String> = if def.id == builtin::UBIQUITOUS_TERM {
            config
                .term_languages
                .iter()
                .map(|l| format!("{}{l}", builtin::TERM_NAME_PREFIX))
                .collect()
        } else {
            Vec::new()
        };
        let mut names = BTreeSet::new();
        for name in addition.fields.iter().filter_map(|f| str_at(f, "name")) {
            let taken = builtin::RESERVED_FIELDS.contains(&name)
                || def.fields.iter().any(|f| f.name == name)
                || term_names.iter().any(|n| n == name);
            if taken {
                return alters(format!(
                    "custom.item_types `{}` adds `{name}`, a name that mitodoke reserves",
                    def.id
                ));
            }
            if !names.insert(name) {
                return invalid(format!(
                    "custom.item_types `{}` adds `{name}` more than once",
                    def.id
                ));
            }
        }
    }
    for item_type in &config.custom.item_types {
        let type_id = str_at(item_type, "id").unwrap_or_default();
        let mut names = BTreeSet::new();
        for name in seq_at(item_type, "fields")
            .iter()
            .filter_map(|f| str_at(f, "name"))
        {
            if builtin::RESERVED_FIELDS.contains(&name) {
                return invalid(format!(
                    "custom.item_types `{type_id}` defines `{name}`, a name that mitodoke reserves"
                ));
            }
            if !names.insert(name) {
                return invalid(format!(
                    "custom.item_types `{type_id}` defines `{name}` more than once"
                ));
            }
        }
    }
    Ok(config)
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
        if !is_model_type(&config, type_id) {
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

/// 相対パスの `.` と重なった区切りと末尾の区切りを畳む。空のパス、絶対パス、`..` を含むパスなら `None` を返す。
pub fn relative_location(path: &Path) -> Option<PathBuf> {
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
        if !is_model_type(&config, type_id) {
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
        if !is_model_type(&config, type_id) {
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

/// `!enum` のフィールドの値の集合を返す。`!enum` でないか、文字列でない値があれば `None` を返す。
fn enum_values(field: &Value) -> Option<BTreeSet<&str>> {
    let Some(Value::Tagged(tagged)) = field.get("field_type") else {
        return None;
    };
    (tagged.tag == "enum").then(|| {
        seq_at(&tagged.value, "values")
            .iter()
            .map(Value::as_str)
            .collect()
    })?
}

/// 導出表の軸と行を確かめる。導出表が無い設定は既定の表を使うので確かめない。
fn check_risk_matrix(config: Config) -> Result<Config, Problem> {
    let Some(matrix) = &config.risk_matrix else {
        return Ok(config);
    };
    check_axes(&matrix.axes, &config.custom).and_then(|()| check_rows(matrix))?;
    Ok(config)
}

/// 軸が重ならず、`likelihood` と `impact` を含み、ほかの軸が risk に加えた採点のフィールドであることを確かめる。
fn check_axes(axes: &[String], custom: &Custom) -> Result<(), Problem> {
    let scores = BTreeSet::from(builtin::SCORE_VALUES);
    let mut seen = BTreeSet::new();
    for axis in axes {
        if !seen.insert(axis.as_str()) {
            return invalid(format!("risk_matrix.axes names `{axis}` more than once"));
        }
        if axis == builtin::LIKELIHOOD || axis == builtin::IMPACT {
            continue;
        }
        let field = custom
            .additions
            .iter()
            .filter(|a| a.type_id == builtin::RISK)
            .flat_map(|a| &a.fields)
            .find(|f| str_at(f, "name") == Some(axis));
        let Some(field) = field else {
            return invalid(format!(
                "risk_matrix.axes names `{axis}`, which is not a field that custom adds to risk"
            ));
        };
        if enum_values(field).as_ref() != Some(&scores) {
            return invalid(format!(
                "risk_matrix.axes names `{axis}`, whose values are not exactly high, medium and low"
            ));
        }
    }
    for axis in [builtin::LIKELIHOOD, builtin::IMPACT] {
        if !seen.contains(axis) {
            return invalid(format!("risk_matrix.axes lacks `{axis}`"));
        }
    }
    Ok(())
}

/// 行が、軸の値の組のすべてをちょうど 1 回ずつ level に対応させることを確かめる。
fn check_rows(matrix: &RiskMatrix) -> Result<(), Problem> {
    let width = matrix.axes.len();
    let mut combinations = BTreeSet::new();
    for (index, row) in matrix.rows.iter().enumerate() {
        if row.len() != width + 1 {
            return invalid(format!(
                "risk_matrix.rows[{index}] has {} values; write {width} axis values and the level",
                row.len()
            ));
        }
        if let Some(value) = row
            .iter()
            .find(|v| !builtin::SCORE_VALUES.contains(&v.as_str()))
        {
            return invalid(format!(
                "risk_matrix.rows[{index}] has `{value}`; use high, medium or low"
            ));
        }
        if !combinations.insert(&row[..width]) {
            return invalid(format!(
                "risk_matrix.rows[{index}] repeats the combination {}",
                row[..width].join(", ")
            ));
        }
    }
    let expected = u32::try_from(width)
        .ok()
        .and_then(|w| builtin::SCORE_VALUES.len().checked_pow(w))
        .unwrap_or(usize::MAX);
    if combinations.len() != expected {
        return invalid(format!(
            "risk_matrix.rows covers {} of the {expected} combinations of the axes",
            combinations.len()
        ));
    }
    Ok(())
}

/// 伝播の宣言が、`custom` に定義した上流を向く独自の relation を 1 回ずつ名指すことを確かめる。
fn check_propagating_relations(config: Config) -> Result<Config, Problem> {
    let mut seen = BTreeSet::new();
    for name in &config.propagating_relations {
        if builtin::is_relation(name) {
            return invalid(format!(
                "propagating_relations has the built-in relation `{name}`"
            ));
        }
        let Some(relation) = config
            .custom
            .relations
            .iter()
            .find(|r| str_at(r, "id") == Some(name.as_str()))
        else {
            return invalid(format!(
                "propagating_relations has `{name}`, which custom.relations does not define"
            ));
        };
        if direction(relation).as_deref() != Some("upstream") {
            return invalid(format!(
                "propagating_relations has `{name}`, whose direction is not upstream"
            ));
        }
        if !seen.insert(name) {
            return invalid(format!("propagating_relations has `{name}` more than once"));
        }
    }
    Ok(config)
}

/// 人の識別子を取るコマンドの段が、どれも空でないコマンドを持つことを確かめる。
fn check_human_id_command(config: Config) -> Result<Config, Problem> {
    match config
        .human_id_command
        .iter()
        .position(|stage| stage.command.is_empty())
    {
        Some(i) => invalid(format!("human_id_command[{i}].command is empty")),
        None => Ok(config),
    }
}

/// ビューアとエディタのコマンドが、書いてあれば空でない `command` を持つことを確かめる。
fn check_viewer_and_editor_commands(config: Config) -> Result<Config, Problem> {
    for (key, command) in [
        ("viewer_command", &config.viewer_command),
        ("editor_command", &config.editor_command),
    ] {
        if command.as_ref().is_some_and(|c| c.command.is_empty()) {
            return invalid(format!("{key}.command is missing or empty"));
        }
    }
    Ok(config)
}

/// 対象外の宣言が、9 つの品質特性のどれかを 1 回ずつ、空でない理由とともに名指すことを確かめる。
fn check_quality_characteristic_exclusions(config: Config) -> Result<Config, Problem> {
    let mut seen = BTreeSet::new();
    for (i, exclusion) in config.quality_characteristic_exclusions.iter().enumerate() {
        let name = exclusion.quality_characteristic.as_str();
        if !builtin::QUALITY_CHARACTERISTICS.contains(&name) {
            return invalid(format!(
                "quality_characteristic_exclusions[{i}] has `{name}`, which is not a quality characteristic"
            ));
        }
        if exclusion.reason.is_empty() {
            return invalid(format!(
                "quality_characteristic_exclusions[{i}] has an empty reason for `{name}`"
            ));
        }
        if !seen.insert(name) {
            return invalid(format!(
                "quality_characteristic_exclusions has `{name}` more than once"
            ));
        }
    }
    Ok(config)
}

/// 強さの設定が、強さを設定できる契約の名前だけを持つことを確かめる。
fn check_inspection_strengths(config: Config) -> Result<Config, Problem> {
    let known: Vec<&str> = builtin::inspections().collect();
    match unknown_inspection(&config.inspection_strengths, &known) {
        Some(name) => invalid(format!(
            "inspection_strengths has `{name}`, which is not an inspection whose strength can be set"
        )),
        None => Ok(config),
    }
}

/// 一覧に無い契約名のうち、名前の順で最初のもの。
fn unknown_inspection<'a>(
    strengths: &'a BTreeMap<String, Strength>,
    known: &[&str],
) -> Option<&'a str> {
    let mut names = strengths.keys().map(String::as_str);
    names.find(|name| !known.contains(name))
}

/// テスト資産を列挙するコマンドが、どれも段を持ち、段が空でないコマンドを持つことを確かめる。
fn check_test_asset_commands(config: Config) -> Result<Config, Problem> {
    for (i, stages) in config.test_asset_commands.iter().enumerate() {
        if stages.is_empty() {
            return invalid(format!("test_asset_commands[{i}] has no stages"));
        }
        if let Some(j) = stages.iter().position(|stage| stage.command.is_empty()) {
            return invalid(format!("test_asset_commands[{i}][{j}].command is empty"));
        }
    }
    Ok(config)
}

/// テスト資産の一覧のファイルのパスの `.` を畳む。空のパス、絶対パス、`..` を含むパスは拒む。
fn fold_test_asset_files(mut config: Config) -> Result<Config, Problem> {
    for (i, path) in config.test_asset_files.iter_mut().enumerate() {
        let Some(folded) = relative_location(path) else {
            return invalid(format!(
                "test_asset_files[{i}] `{}` is not a relative path inside the config directory",
                path.display()
            ));
        };
        *path = folded;
    }
    Ok(config)
}

/// 一覧から外す資産の宣言が、空でない資産識別子を 1 回ずつ、空でない理由とともに名指すことを確かめる。
fn check_test_asset_exclusions(config: Config) -> Result<Config, Problem> {
    let mut seen = BTreeSet::new();
    for (i, exclusion) in config.test_asset_exclusions.iter().enumerate() {
        let resource = exclusion.resource.as_str();
        if resource.is_empty() {
            return invalid(format!("test_asset_exclusions[{i}] has an empty resource"));
        }
        if exclusion.reason.is_empty() {
            return invalid(format!(
                "test_asset_exclusions[{i}] has an empty reason for `{resource}`"
            ));
        }
        if !seen.insert(resource) {
            return invalid(format!(
                "test_asset_exclusions has `{resource}` more than once"
            ));
        }
    }
    Ok(config)
}

/// 更新漏れの比較で除く行の先頭の文字列が、どれも空でなく、重ならないことを確かめる。
fn check_generated_update_excluded_prefixes(config: Config) -> Result<Config, Problem> {
    let mut seen = BTreeSet::new();
    for (i, prefix) in config.generated_update_excluded_prefixes.iter().enumerate() {
        if prefix.is_empty() {
            return invalid(format!("generated_update_excluded_prefixes[{i}] is empty"));
        }
        if !seen.insert(prefix) {
            return invalid(format!(
                "generated_update_excluded_prefixes has `{prefix}` more than once"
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
            other => panic!("not NotFound: {other:?}"),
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
            .and_then(|()| reject_non_strings(text))
            .and_then(|()| deserialize(text))
            .map(config_of)
            .unwrap_or_else(|p| panic!("unreadable: {p:?}\n{text}"))
    }

    fn assert_invalid(result: Result<Config, Problem>, needle: &str) {
        match result {
            Err(Problem::Invalid(message)) => assert!(message.contains(needle), "{message}"),
            other => panic!("not rejected as an invalid config: {other:?}"),
        }
    }

    fn assert_alters(result: Result<Config, Problem>, needle: &str) {
        match result {
            Err(Problem::AltersBuiltin(message)) => assert!(message.contains(needle), "{message}"),
            other => panic!("not rejected as altering a built-in definition: {other:?}"),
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
        assert_eq!(config.risk_matrix, None);
        assert!(config.propagating_relations.is_empty());
        assert_eq!(config.custom, Custom::default());
        assert!(config.human_id_command.is_empty());
        assert_eq!(config.viewer_command, None);
        assert_eq!(config.editor_command, None);
        assert!(config.quality_characteristic_exclusions.is_empty());
        assert!(config.inspection_strengths.is_empty());
        assert!(config.test_asset_commands.is_empty());
        assert!(config.test_asset_files.is_empty());
        assert!(config.test_asset_exclusions.is_empty());
        assert!(config.generated_update_excluded_prefixes.is_empty());
    }

    #[test]
    fn parse_reads_config_with_every_optional_key() {
        let text = replacing("docs/solution", "./docs/solution/")
            + "sections:\n  design:\n    - {value: scope, heading: Scope}\n"
            + "term_languages: [ja]\nstale_after_days: {solution: 90}\n"
            + "propagating_relations: [specified_by]\n"
            + "human_id_command:\n  - {command: git, args: [config, user.name]}\n  - command: cat\n  - {command: sort, args: ~}\n"
            + "viewer_command: {command: less, args: [-R, --tabs=4]}\neditor_command: {command: vi}\n"
            + "quality_characteristic_exclusions:\n  - {quality_characteristic: safety, reason: No hazard}\n  - {reason: One platform, quality_characteristic: compatibility}\n"
            + "test_asset_commands:\n  - - {command: git, args: [ls-files]}\n    - {command: sort, args: ~}\n  - [{command: list-manuals}]\n"
            + "test_asset_files: [./docs/./assets.tsv/, manuals.tsv]\n"
            + "test_asset_exclusions:\n  - {resource: ./src/x.rs, reason: Generated}\n  - {reason: ' ', resource: src/x.rs}\n"
            + "generated_update_excluded_prefixes: ['- Status:', ' ', '- Date:']\n"
            + SEVERITY
            + SPEC
            + SPECIFIED_BY
            + "risk_matrix:\n  axes: [likelihood, impact, severity]\n  rows:\n"
            + &full_rows(3).concat();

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
        assert_eq!(config.propagating_relations, ["specified_by"]);
        assert_eq!(
            config.human_id_command,
            [
                CommandStage {
                    command: "git".to_string(),
                    args: vec!["config".to_string(), "user.name".to_string()],
                },
                CommandStage {
                    command: "cat".to_string(),
                    args: Vec::new(),
                },
                CommandStage {
                    command: "sort".to_string(),
                    args: Vec::new(),
                },
            ]
        );
        assert_eq!(
            config.quality_characteristic_exclusions,
            [
                QualityCharacteristicExclusion {
                    quality_characteristic: "safety".to_string(),
                    reason: "No hazard".to_string(),
                },
                QualityCharacteristicExclusion {
                    quality_characteristic: "compatibility".to_string(),
                    reason: "One platform".to_string(),
                },
            ]
        );
        let stage = |command: &str, args: &[&str]| CommandStage {
            command: command.to_string(),
            args: args.iter().map(|a| (*a).to_string()).collect(),
        };
        assert_eq!(
            config.viewer_command,
            Some(stage("less", &["-R", "--tabs=4"]))
        );
        assert_eq!(config.editor_command, Some(stage("vi", &[])));
        assert_eq!(
            config.test_asset_commands,
            [
                vec![stage("git", &["ls-files"]), stage("sort", &[])],
                vec![stage("list-manuals", &[])],
            ]
        );
        assert_eq!(
            config.test_asset_files,
            ["docs/assets.tsv", "manuals.tsv"].map(PathBuf::from)
        );
        assert_eq!(
            config.test_asset_exclusions,
            [("./src/x.rs", "Generated"), ("src/x.rs", " ")].map(|(resource, reason)| {
                TestAssetExclusion {
                    resource: resource.to_string(),
                    reason: reason.to_string(),
                }
            })
        );
        assert_eq!(
            config.generated_update_excluded_prefixes,
            ["- Status:", " ", "- Date:"]
        );
        assert_eq!(config.custom.additions[0].type_id, "risk");
        assert_eq!(config.custom.item_types.len(), 1);
        let matrix = config.risk_matrix.unwrap();
        assert_eq!(matrix.axes, ["likelihood", "impact", "severity"]);
        assert_eq!(matrix.rows.len(), 27);
        assert_eq!(matrix.rows[1], ["high", "high", "medium", "medium"]);
    }

    #[test]
    fn parse_treats_empty_optional_values_as_absent() {
        let absent = parse(BASE).unwrap();
        for extra in [
            "sections:\nterm_languages:\nstale_after_days:\n",
            "sections: {}\nterm_languages: []\nstale_after_days: {}\n",
            "risk_matrix:\npropagating_relations:\ncustom:\n",
            "risk_matrix: {}\npropagating_relations: []\ncustom: {}\n",
            "custom:\n  item_types:\n  relations: []\n",
            "custom:\n  item_types: []\n  relations: ~\n",
            "sections:\n  design:\n",
            "sections:\n  design: []\n",
            "human_id_command:\n",
            "human_id_command: []\n",
            "viewer_command:\neditor_command:\n",
            "viewer_command: {}\neditor_command: {}\n",
            "viewer_command: {args: ~}\neditor_command: {args: ~}\n",
            "viewer_command: {args: []}\neditor_command: {args: []}\n",
            "quality_characteristic_exclusions:\n",
            "quality_characteristic_exclusions: []\n",
            "inspection_strengths:\n",
            "inspection_strengths: {}\n",
            "test_asset_commands:\ntest_asset_files:\ntest_asset_exclusions:\n",
            "test_asset_commands: []\ntest_asset_files: []\ntest_asset_exclusions: []\n",
            "generated_update_excluded_prefixes:\n",
            "generated_update_excluded_prefixes: []\n",
        ] {
            assert_eq!(parse(&with(extra)).unwrap(), absent, "{extra}");
        }
    }

    /// YAML が文字列として読まない値と、誤りの文での呼び方。
    const NOT_STRINGS: [(&str, &str); 14] = [
        ("1.10", "a number"),
        ("0x10", "a number"),
        ("0b1", "a number"),
        ("+5", "a number"),
        ("1e3", "a number"),
        ("2026", "a number"),
        ("true", "a boolean"),
        ("True", "a boolean"),
        ("FALSE", "a boolean"),
        ("~", "null"),
        ("null", "null"),
        ("Null", "null"),
        ("NULL", "null"),
        (".inf", "a number"),
    ];

    /// 独自のタグを付けた、YAML が文字列として読まない値。タグの後ろは空白で区切る。
    const TAGGED_NOT_STRINGS: [(&str, &str); 4] = [
        ("!any 1.10 ", "a number"),
        ("!any True ", "a boolean"),
        ("!any ~ ", "null"),
        ("!foo ", "null"),
    ];

    /// 引用符が無くても YAML のライブラリが文字列として読む値。
    const PLAIN_STRINGS: [&str; 3] = ["007", "1e400", "yes"];

    /// 独自の定義の文字列の欄 1 つ。誤りの文が名指す位置と、欄に値を書いた `custom` を作る関数。
    type CustomText = (&'static str, fn(&str) -> String);

    const CUSTOM_TEXTS: [CustomText; 15] = [
        ("item_types[0].id", |v| format!("item_types: [{{id: {v}}}]")),
        ("item_types[0].display_name", |v| {
            format!("item_types: [{{id: a, display_name: {v}}}]")
        }),
        ("item_types[0].prefix", |v| {
            format!("item_types: [{{id: a, prefix: {v}}}]")
        }),
        ("item_types[0].id_format", |v| {
            format!("item_types: [{{id: a, id_format: {v}}}]")
        }),
        ("item_types[0].parent_types[1]", |v| {
            format!("item_types: [{{id: a, parent_types: [b, {v}]}}]")
        }),
        ("item_types[0].allowed_targets[0].relation", |v| {
            format!("item_types: [{{id: a, allowed_targets: [{{relation: {v}}}]}}]")
        }),
        ("item_types[0].allowed_targets[0].targets[0]", |v| {
            format!("item_types: [{{id: a, allowed_targets: [{{targets: [{v}]}}]}}]")
        }),
        ("item_types[1].fields[0].name", |v| {
            format!("item_types: [{{id: a}}, {{id: risk, fields: [{{name: {v}}}]}}]")
        }),
        ("item_types[0].fields[0].display_name", |v| {
            format!("item_types: [{{id: a, fields: [{{display_name: {v}}}]}}]")
        }),
        ("item_types[0].fields[0].field_type.values[1]", |v| {
            format!("item_types: [{{id: a, fields: [{{field_type: !enum {{values: [x, {v}]}}}}]}}]")
        }),
        ("relations[0].id", |v| format!("relations: [{{id: {v}}}]")),
        ("relations[0].display_name", |v| {
            format!("relations: [{{display_name: {v}}}]")
        }),
        ("relations[1].inverse", |v| {
            format!("relations: [{{id: a}}, {{inverse: {v}}}]")
        }),
        ("item_types[0].display_name", |v| {
            format!("item_types: [!any {{id: a, display_name: !any {v}}}]")
        }),
        ("item_types[0].fields[0].name", |v| {
            format!("item_types: [{{id: a, fields: !any [{{name: {v}}}]}}]")
        }),
    ];

    #[test]
    fn custom_text_fields_reject_values_yaml_does_not_read_as_strings() {
        for (at, custom) in CUSTOM_TEXTS {
            for (written, kind) in NOT_STRINGS {
                assert_invalid(
                    parse(&with(&format!("custom:\n  {}\n", custom(written)))),
                    &format!(
                        "custom.{at}: YAML reads this value as {kind}, not a string; enclose it in quotes"
                    ),
                );
            }
        }
    }

    #[test]
    fn custom_text_fields_reject_tagged_values_by_what_the_tag_holds() {
        for (at, custom) in CUSTOM_TEXTS {
            // 1 つの値にタグは 2 つ書けないので、もとからタグの付いた欄は除く。
            if custom("").contains("!any") {
                continue;
            }
            for (written, kind) in TAGGED_NOT_STRINGS {
                assert_invalid(
                    parse(&with(&format!("custom:\n  {}\n", custom(written)))),
                    &format!("custom.{at}: YAML reads this value as {kind}"),
                );
            }
        }
    }

    #[test]
    fn custom_text_fields_accept_quoted_tagged_and_plain_strings() {
        for (at, custom) in CUSTOM_TEXTS {
            for written in PLAIN_STRINGS {
                let text = with(&format!("custom:\n  {}\n", custom(written)));
                assert_eq!(reject_non_strings(&text), Ok(()), "{at}: {text}");
            }
            for (written, _) in NOT_STRINGS {
                for value in [format!("'{written}'"), format!("!!str {written} ")] {
                    // 1 つの値にタグは 2 つ書けないので、`!!str` だけを残す。
                    let text = custom(&value).replace("!any !!str", "!!str");
                    let text = with(&format!("custom:\n  {text}\n"));
                    assert_eq!(reject_non_strings(&text), Ok(()), "{at}: {text}");
                }
            }
        }
    }

    #[test]
    fn custom_placeholder_is_text_or_untagged_null() {
        let custom = |value: &str| {
            parse(&with(&format!(
                "custom:\n  item_types: [{{id: a, fields: [{{name: f, required: True, placeholder: {value}}}]}}]\n"
            )))
        };

        for value in ["~", "null", "", "'1.10'", "text", "007"] {
            assert!(custom(value).is_ok(), "{value}");
        }
        for value in ["1.10", "True", "!any 1.10 ", "!any ~ ", "!foo "] {
            assert_invalid(
                custom(value),
                "custom.item_types[0].fields[0].placeholder: YAML reads",
            );
        }
    }

    #[test]
    fn custom_keeps_values_outside_text_fields() {
        let config = parse(&with(
            "custom: !any\n  note: 1.10\n  item_types: [{id: a, note: {id: 1}, fields: ~, parent_types: ~, allowed_targets: ~}, {id: b, fields: [{name: f, field_type: !date }]}]\n  relations: [{id: r, primary: True, direction: !upstream }]\n",
        ))
        .unwrap();

        assert_eq!(config.custom.item_types.len(), 2);
        let field_type = &config.custom.item_types[1]["fields"][0]["field_type"];
        assert!(matches!(field_type, Value::Tagged(t) if t.tag == "date" && t.value.is_null()));
        assert_eq!(config.custom.relations[0]["primary"], true);
        assert_eq!(direction(&config.custom.relations[0]).unwrap(), "upstream");
        assert_invalid(
            parse(&with("custom:\n  note: 123456789012345678901234567890\n")),
            "as u128, expected any YAML value",
        );
    }

    #[test]
    fn integers_of_any_size_need_quotes_inside_and_outside_custom() {
        let custom = |value: &str| with(&format!("custom:\n  relations: [{{id: {value}}}]\n"));
        let title = |value: &str| replacing("title: Solution", &format!("title: {value}"));
        let number = (
            "YAML reads this value as a number",
            ", not a string; enclose it in quotes",
        );
        let hint = "; if it is meant to be a string, enclose it in quotes";
        for (digits, (reason, advice)) in [
            ("18446744073709551615", number),
            (
                "123456789012345678901234567890",
                ("as u128, expected any YAML value", hint),
            ),
            (
                "-123456789012345678901234567890",
                ("as i128, expected any YAML value", hint),
            ),
            ("1234567890123456789012345678901234567890123", number),
        ] {
            for text in [custom(digits), title(digits)] {
                assert_invalid(parse(&text), reason);
                assert_invalid(parse(&text), advice);
            }
            let quoted = format!("'{digits}'");
            assert!(parse(&custom(&quoted)).is_ok());
            let config = parse(&title(&quoted)).unwrap();
            assert_eq!(config.locations["solution"].title, digits);
        }
    }

    #[test]
    fn quoted_number_like_custom_names_are_compared_as_text() {
        for (custom, message) in [
            (
                "item_types: [{id: '10', prefix: A}, {id: '10', prefix: B}]",
                "defines `10` more than once",
            ),
            (
                "item_types: [{id: a, prefix: '10'}, {id: b, prefix: '10'}]",
                "reuses the prefix `10`",
            ),
            (
                "item_types: [{id: risk, fields: [{name: '1'}, {name: '1'}]}]",
                "`1` more than once",
            ),
            (
                "relations: [{id: '1.10'}, {id: '1.10'}]",
                "defines `1.10` more than once",
            ),
        ] {
            assert_invalid(parse(&with(&format!("custom:\n  {custom}\n"))), message);
        }
        assert!(parse(&with("custom:\n  relations: [{id: '1.10'}, {id: '1.1'}]\n")).is_ok());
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
            (
                with(&format!("custom:\n  item_types:\n{SPEC}{SPEC}")),
                "custom.item_types defines `spec` more than once",
            ),
            (
                with(&format!(
                    "custom:\n  item_types:\n{SPEC}      fields: [{{name: status}}]\n"
                )),
                "custom.item_types `spec` defines `status`",
            ),
            (
                with("risk_matrix: {axes: [likelihood]}\n"),
                "risk_matrix.axes lacks `impact`",
            ),
            (
                with("propagating_relations: [refines]\n"),
                "propagating_relations has the built-in relation `refines`",
            ),
            (
                with("human_id_command: [{command: gh}, {command: ''}]\n"),
                "human_id_command[1].command is empty",
            ),
            (
                with("viewer_command: {command: ''}\n"),
                "viewer_command.command is missing or empty",
            ),
            (
                with(
                    "quality_characteristic_exclusions: [{quality_characteristic: nosuch, reason: r}]\n",
                ),
                "quality_characteristic_exclusions[0] has `nosuch`",
            ),
            (
                with("inspection_strengths: {nosuch: report}\n"),
                "inspection_strengths has `nosuch`",
            ),
            (
                with("test_asset_commands: [[]]\n"),
                "test_asset_commands[0] has no stages",
            ),
            (
                with("test_asset_files: [../x]\n"),
                "test_asset_files[0] `../x` is not",
            ),
            (
                with("test_asset_exclusions: [{resource: '', reason: r}]\n"),
                "test_asset_exclusions[0] has an empty resource",
            ),
            (
                with("generated_update_excluded_prefixes: ['']\n"),
                "generated_update_excluded_prefixes[0] is empty",
            ),
        ] {
            assert_invalid(parse(&text), needle);
        }
        for (custom, needle) in [
            (
                "item_types: [{id: adr, prefix: ADR}]",
                "custom.item_types `adr` sets `prefix`",
            ),
            (
                "relations: [{id: refines}]",
                "custom.relations redefines the built-in relation `refines`",
            ),
            (
                "item_types: [{id: adr, fields: [{name: status}]}]",
                "custom.item_types `adr` adds `status`",
            ),
        ] {
            assert_alters(parse(&with(&format!("custom: {{{custom}}}\n"))), needle);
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
            with("inspection_strengths: {orphan_item: report, orphan_item: failure}\n"),
        ] {
            assert!(
                matches!(reject_duplicate_keys(&text), Err(Problem::Invalid(m)) if m.contains("duplicate entry") && !m.contains("quotes")),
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
                with("human_id_command: [{command: gh, type: string}]\n"),
                "unknown field `type`",
            ),
            (with("human_id_command: gh\n"), "invalid type"),
            (
                with("human_id_command: [{command: git, args: config}]\n"),
                "invalid type",
            ),
            (
                with("human_id_command: [{args: [a]}]\n"),
                "missing field `command`",
            ),
            (
                with("quality_characteristic_exclusions: [{quality_characteristic: safety}]\n"),
                "quality_characteristic_exclusions[0]: missing field `reason` at line",
            ),
            (
                with("quality_characteristic_exclusions: [{reason: r}]\n"),
                "quality_characteristic_exclusions[0]: missing field `quality_characteristic`",
            ),
            (
                with(
                    "quality_characteristic_exclusions: [{quality_characteristic: safety, reason: r, by: x}]\n",
                ),
                "unknown field `by`",
            ),
            (
                with("quality_characteristic_exclusions: {safety: r}\n"),
                "invalid type",
            ),
            (
                with("inspection_strengths: {orphan_item: off}\n"),
                "inspection_strengths.orphan_item: unknown variant `off`, expected `failure` or `report` at line",
            ),
            (
                with("inspection_strengths: {orphan_item: Report}\n"),
                "unknown variant `Report`",
            ),
            (
                with("inspection_strengths: [orphan_item]\n"),
                "invalid type",
            ),
            (with("inspection_strengths: report\n"), "invalid type"),
            (with("test_asset_commands: list\n"), "invalid type"),
            (
                with("test_asset_commands: [{command: list}]\n"),
                "invalid type",
            ),
            (
                with("test_asset_commands: [[{command: list, args: all}]]\n"),
                "invalid type",
            ),
            (
                with("test_asset_commands: [[{args: [a]}]]\n"),
                "missing field `command`",
            ),
            (
                with("test_asset_commands: [[{command: list, type: string}]]\n"),
                "unknown field `type`",
            ),
            (with("test_asset_files: assets.tsv\n"), "invalid type"),
            (with("test_asset_exclusions: {a: r}\n"), "invalid type"),
            (
                with("test_asset_exclusions: [{resource: a}]\n"),
                "test_asset_exclusions[0]: missing field `reason`",
            ),
            (
                with("test_asset_exclusions: [{reason: r}]\n"),
                "test_asset_exclusions[0]: missing field `resource`",
            ),
            (
                with("test_asset_exclusions: [{resource: a, reason: r, by: x}]\n"),
                "unknown field `by`",
            ),
            (
                with("generated_update_excluded_prefixes: '- Status:'\n"),
                "invalid type",
            ),
            (with("stale_after_days: {solution: 1.5}\n"), "invalid type"),
            (with("stale_after_days: {solution: -1}\n"), "expected u32"),
            (with("stale_after_days: {solution: '90'}\n"), "invalid type"),
            (with("term_languages: ja\n"), "invalid type"),
            (
                with("risk_matrix: {axes: [], rows: [], axis: x}\n"),
                "unknown field `axis`",
            ),
            (with("propagating_relations: refines\n"), "invalid type"),
            (with("custom: {item_types: {id: spec}}\n"), "invalid type"),
        ] {
            match deserialize(&text) {
                Err(Problem::Invalid(message)) => assert!(message.contains(needle), "{message}"),
                Err(other) => panic!("{other:?}"),
                Ok(_) => panic!("not rejected: {text}"),
            }
        }
    }

    /// 文字列の欄 1 つ。誤りの文が名指す位置と、欄に値を書いた設定を作る関数と、読んだ設定から欄の文字を取り出す関数。
    type TextField = (&'static str, fn(&str) -> String, fn(&Config) -> &str);

    const TEXT_FIELDS: [TextField; 23] = [
        (
            "locations.solution.path",
            |v| replacing("path: docs/solution", &format!("path: {v}")),
            |c| c.locations["solution"].path.to_str().unwrap(),
        ),
        (
            "locations.solution.title",
            |v| replacing("title: Solution", &format!("title: {v}")),
            |c| &c.locations["solution"].title,
        ),
        (
            "test_categories[0]",
            |v| replacing("[general]", &format!("[{v}]")),
            |c| &c.test_categories[0],
        ),
        (
            "sections.design[0].value",
            |v| {
                with(&format!(
                    "sections: {{design: [{{value: {v}, heading: A}}]}}\n"
                ))
            },
            |c| &c.sections["design"][0].value,
        ),
        (
            "sections.design[0].heading",
            |v| {
                with(&format!(
                    "sections: {{design: [{{value: a, heading: {v}}}]}}\n"
                ))
            },
            |c| &c.sections["design"][0].heading,
        ),
        (
            "term_languages[0]",
            |v| with(&format!("term_languages: [{v}]\n")),
            |c| &c.term_languages[0],
        ),
        (
            "risk_matrix.axes[0]",
            |v| with(&format!("risk_matrix: {{axes: [{v}]}}\n")),
            |c| &c.risk_matrix.as_ref().unwrap().axes[0],
        ),
        (
            "risk_matrix.rows[0][0]",
            |v| with(&format!("risk_matrix: {{rows: [[{v}]]}}\n")),
            |c| &c.risk_matrix.as_ref().unwrap().rows[0][0],
        ),
        (
            "propagating_relations[0]",
            |v| with(&format!("propagating_relations: [{v}]\n")),
            |c| &c.propagating_relations[0],
        ),
        (
            "human_id_command[1].command",
            |v| {
                with(&format!(
                    "human_id_command: [{{command: a}}, {{command: {v}}}]\n"
                ))
            },
            |c| &c.human_id_command[1].command,
        ),
        (
            "human_id_command[0].args[1]",
            |v| {
                with(&format!(
                    "human_id_command: [{{command: a, args: [b, {v}]}}]\n"
                ))
            },
            |c| &c.human_id_command[0].args[1],
        ),
        (
            "viewer_command.command",
            |v| with(&format!("viewer_command: {{command: {v}}}\n")),
            |c| &c.viewer_command.as_ref().unwrap().command,
        ),
        (
            "viewer_command.args[1]",
            |v| with(&format!("viewer_command: {{command: a, args: [b, {v}]}}\n")),
            |c| &c.viewer_command.as_ref().unwrap().args[1],
        ),
        (
            "editor_command.command",
            |v| with(&format!("editor_command: {{command: {v}}}\n")),
            |c| &c.editor_command.as_ref().unwrap().command,
        ),
        (
            "editor_command.args[1]",
            |v| with(&format!("editor_command: {{command: a, args: [b, {v}]}}\n")),
            |c| &c.editor_command.as_ref().unwrap().args[1],
        ),
        (
            "quality_characteristic_exclusions[0].quality_characteristic",
            |v| {
                with(&format!(
                    "quality_characteristic_exclusions: [{{quality_characteristic: {v}, reason: a}}]\n"
                ))
            },
            |c| &c.quality_characteristic_exclusions[0].quality_characteristic,
        ),
        (
            "quality_characteristic_exclusions[1].reason",
            |v| {
                with(&format!(
                    "quality_characteristic_exclusions: [{{quality_characteristic: safety, reason: a}}, {{quality_characteristic: security, reason: {v}}}]\n"
                ))
            },
            |c| &c.quality_characteristic_exclusions[1].reason,
        ),
        (
            "test_asset_commands[1][0].command",
            |v| {
                with(&format!(
                    "test_asset_commands: [[{{command: a}}], [{{command: {v}}}]]\n"
                ))
            },
            |c| &c.test_asset_commands[1][0].command,
        ),
        (
            "test_asset_commands[0][1].args[1]",
            |v| {
                with(&format!(
                    "test_asset_commands: [[{{command: a}}, {{command: b, args: [c, {v}]}}]]\n"
                ))
            },
            |c| &c.test_asset_commands[0][1].args[1],
        ),
        (
            "test_asset_files[1]",
            |v| with(&format!("test_asset_files: [a, {v}]\n")),
            |c| c.test_asset_files[1].to_str().unwrap(),
        ),
        (
            "test_asset_exclusions[0].resource",
            |v| {
                with(&format!(
                    "test_asset_exclusions: [{{resource: {v}, reason: a}}]\n"
                ))
            },
            |c| &c.test_asset_exclusions[0].resource,
        ),
        (
            "test_asset_exclusions[1].reason",
            |v| {
                with(&format!(
                    "test_asset_exclusions: [{{resource: a, reason: a}}, {{resource: b, reason: {v}}}]\n"
                ))
            },
            |c| &c.test_asset_exclusions[1].reason,
        ),
        (
            "generated_update_excluded_prefixes[1]",
            |v| with(&format!("generated_update_excluded_prefixes: [a, {v}]\n")),
            |c| &c.generated_update_excluded_prefixes[1],
        ),
    ];

    #[test]
    fn text_fields_reject_values_yaml_does_not_read_as_strings() {
        for (key, text, _) in TEXT_FIELDS {
            for (written, kind) in NOT_STRINGS.into_iter().chain(TAGGED_NOT_STRINGS) {
                assert_invalid(
                    parse(&text(written)),
                    &format!(
                        "{key}: YAML reads this value as {kind}, not a string; enclose it in quotes"
                    ),
                );
            }
        }
    }

    #[test]
    fn text_fields_read_quoted_tagged_and_plain_strings_as_written() {
        for (key, text, read) in TEXT_FIELDS {
            for written in PLAIN_STRINGS {
                assert_eq!(read(&draft(&text(written))), written, "{key}: {written}");
            }
            for (written, _) in NOT_STRINGS {
                for value in [format!("'{written}'"), format!("!!str {written}")] {
                    let config = draft(&text(&value));
                    assert_eq!(read(&config), written, "{key}: {value}");
                }
            }
        }
    }

    #[test]
    fn names_written_as_keys_are_strings() {
        let location = |key: &str| {
            BASE.replace(
                "locations:\n",
                &format!("locations:\n  {key}: {{path: s, title: S}}\n"),
            )
        };
        let section = |key: &str| with(&format!("sections: {{{key}: []}}\n"));
        let days = |key: &str| with(&format!("stale_after_days: {{{key}: 5}}\n"));
        let strength = |key: &str| with(&format!("inspection_strengths: {{{key}: report}}\n"));
        for (written, kind) in NOT_STRINGS.into_iter().chain(TAGGED_NOT_STRINGS) {
            for (at, text) in [
                ("a key of locations", location(written)),
                ("a key of sections", section(written)),
                ("a key of stale_after_days", days(written)),
                ("a key of inspection_strengths", strength(written)),
            ] {
                assert_invalid(
                    parse(&text),
                    &format!(
                        "{at}: YAML reads this value as {kind}, not a string; enclose it in quotes"
                    ),
                );
            }
        }
        let written = NOT_STRINGS.map(|(v, _)| v).into_iter();
        let tagged = written.clone().map(|v| (format!("!!str {v} "), v));
        let quoted = written.map(|v| (format!("'{v}'"), v));
        let plain = PLAIN_STRINGS.map(|v| (v.to_string(), v));
        for (key, name) in quoted.chain(tagged).chain(plain) {
            assert!(draft(&location(&key)).locations.contains_key(name), "{key}");
            assert!(draft(&section(&key)).sections.contains_key(name), "{key}");
            assert!(
                draft(&days(&key)).stale_after_days.contains_key(name),
                "{key}"
            );
            let strengths = draft(&strength(&key)).inspection_strengths;
            assert!(strengths.contains_key(name), "{key}");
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
    fn viewer_and_editor_commands_are_single_commands() {
        for key in ["viewer_command", "editor_command"] {
            let text = |value: &str| with(&format!("{key}: {value}\n"));

            for value in ["{command: a}", "{command: a, args: ~}"] {
                let config = check_viewer_and_editor_commands(draft(&text(value))).unwrap();
                let commands = [config.viewer_command, config.editor_command];
                let read: Vec<CommandStage> = commands.into_iter().flatten().collect();
                let expected = CommandStage {
                    command: "a".to_string(),
                    args: Vec::new(),
                };
                assert_eq!(read, [expected], "{key}: {value}");
            }
            for value in ["{args: [-R]}", "{command: ''}", "{command: '', args: [-R]}"] {
                assert_eq!(
                    check_viewer_and_editor_commands(draft(&text(value))),
                    Err(Problem::Invalid(format!(
                        "{key}.command is missing or empty"
                    ))),
                    "{key}: {value}"
                );
            }
            for (value, needle) in [
                ("[{command: a}]", "invalid type"),
                ("a", "invalid type"),
                ("{command: a, args: b}", "invalid type"),
                ("{command: a, type: b}", "unknown field `type`"),
            ] {
                assert_invalid(parse(&text(value)), needle);
            }
        }
    }

    #[test]
    fn quality_characteristic_exclusions_name_each_characteristic_once_with_a_reason() {
        let check = |declared: &[(&str, &str)]| {
            let exclusions: String = declared
                .iter()
                .map(|(name, reason)| {
                    format!("  - {{quality_characteristic: {name}, reason: '{reason}'}}\n")
                })
                .collect();
            check_quality_characteristic_exclusions(draft(&with(&format!(
                "quality_characteristic_exclusions:\n{exclusions}"
            ))))
        };

        let all = [
            ("functional_suitability", "r"),
            ("performance_efficiency", "r"),
            ("compatibility", "r"),
            ("interaction_capability", "r"),
            ("reliability", "r"),
            ("security", "r"),
            ("maintainability", "r"),
            ("flexibility", "r"),
            ("safety", "r"),
        ];
        assert!(check(&all).is_ok());
        assert!(check(&[("safety", " ")]).is_ok());
        for (declared, message) in [
            (
                &[("safety", "r"), ("nosuch", "")][..],
                "quality_characteristic_exclusions[1] has `nosuch`, which is not a quality characteristic",
            ),
            (
                &[("safety", "")],
                "quality_characteristic_exclusions[0] has an empty reason for `safety`",
            ),
            (
                &[("safety", "a"), ("safety", "")],
                "quality_characteristic_exclusions[1] has an empty reason for `safety`",
            ),
            (
                &[("safety", "a"), ("security", "b"), ("safety", "c")],
                "quality_characteristic_exclusions has `safety` more than once",
            ),
        ] {
            assert_eq!(check(declared), Err(Problem::Invalid(message.to_string())));
        }
    }

    #[test]
    fn inspection_strengths_are_failure_or_report_strings() {
        let text = |value: &str| with(&format!("inspection_strengths: {{orphan_item: {value}}}\n"));

        for (written, strength) in [
            ("failure", Strength::Failure),
            ("report", Strength::Report),
            ("'report'", Strength::Report),
        ] {
            assert_eq!(
                draft(&text(written)).inspection_strengths,
                BTreeMap::from([("orphan_item".to_string(), strength)]),
                "{written}"
            );
        }
        for (written, kind) in NOT_STRINGS.into_iter().chain(TAGGED_NOT_STRINGS) {
            assert_invalid(
                parse(&text(written)),
                &format!(
                    "inspection_strengths.orphan_item: YAML reads this value as {kind}, not a string; enclose it in quotes"
                ),
            );
        }
    }

    #[test]
    fn inspection_strengths_name_only_known_inspections() {
        let known = ["orphan_item", "unmitigated_risk"];
        let unknown = |entries: &str| {
            let config = draft(&with(&format!("inspection_strengths: {{{entries}}}\n")));
            unknown_inspection(&config.inspection_strengths, &known).map(str::to_string)
        };

        assert_eq!(unknown(""), None);
        assert_eq!(
            unknown("unmitigated_risk: report, orphan_item: failure"),
            None
        );
        for name in ["nosuch", "unreadable_file", "Orphan_item"] {
            assert_eq!(
                unknown(&format!("orphan_item: report, {name}: report")),
                Some(name.to_string())
            );
        }
        for name in ["nosuch", "unreadable_file"] {
            let text = with(&format!("inspection_strengths: {{{name}: report}}\n"));
            assert_eq!(
                parse(&text),
                Err(Problem::Invalid(format!(
                    "inspection_strengths has `{name}`, which is not an inspection whose strength can be set"
                )))
            );
        }
    }

    #[test]
    fn inspection_strengths_override_the_default_of_the_named_inspection_only() {
        let config = parse(&with(
            "inspection_strengths: {orphan_item: report, unmitigated_risk: failure, invalid_id: failure, expired_item: failure}\n",
        ))
        .unwrap();

        for (inspection, strength) in [
            ("orphan_item", Strength::Report),
            ("unmitigated_risk", Strength::Failure),
            ("invalid_id", Strength::Failure),
            ("broken_reference", Strength::Failure),
            ("uncovered_test_condition", Strength::Report),
            ("generated_not_updated", Strength::Report),
            ("expired_item", Strength::Failure),
        ] {
            assert_eq!(config.strength_of(inspection), strength, "{inspection}");
        }
    }

    #[test]
    fn review_obligations_can_be_set_and_are_reported_by_default() {
        for name in [
            "stale_item",
            "generated_not_updated",
            "unverified_high_risk",
            "unverified_validation",
            "expired_item",
            "stale_after_beyond_interval",
        ] {
            let default = parse(&with("")).unwrap();
            let text = with(&format!("inspection_strengths: {{{name}: failure}}\n"));
            let failing = parse(&text).unwrap();

            assert_eq!(default.strength_of(name), Strength::Report, "{name}");
            assert_eq!(failing.strength_of(name), Strength::Failure, "{name}");
        }
    }

    #[test]
    fn test_asset_commands_have_stages_with_commands() {
        let check = |commands: &str| {
            check_test_asset_commands(draft(&with(&format!("test_asset_commands: {commands}\n"))))
        };

        assert!(check("[[{command: a}, {command: b}], [{command: a}, {command: b}]]").is_ok());
        for (commands, message) in [
            (
                "[[{command: a}], []]",
                "test_asset_commands[1] has no stages",
            ),
            (
                "[[{command: a}, {command: ''}], []]",
                "test_asset_commands[0][1].command is empty",
            ),
        ] {
            assert_eq!(check(commands), Err(Problem::Invalid(message.to_string())));
        }
    }

    #[test]
    fn test_asset_files_are_folded_relative_paths() {
        let fold = |files: &str| {
            fold_test_asset_files(draft(&with(&format!("test_asset_files: {files}\n"))))
        };

        let folded = fold("[./a/./b/, a/b, a/b, .]").unwrap().test_asset_files;
        assert_eq!(folded, ["a/b", "a/b", "a/b", ""].map(PathBuf::from));
        for path in ["", "/a", "a/../b"] {
            assert_eq!(
                fold(&format!("[ok, '{path}']")),
                Err(Problem::Invalid(format!(
                    "test_asset_files[1] `{path}` is not a relative path inside the config directory"
                )))
            );
        }
    }

    #[test]
    fn test_asset_exclusions_name_each_resource_once_with_a_reason() {
        let check = |declared: &[(&str, &str)]| {
            let exclusions: String = declared
                .iter()
                .map(|(resource, reason)| {
                    format!("  - {{resource: '{resource}', reason: '{reason}'}}\n")
                })
                .collect();
            check_test_asset_exclusions(draft(&with(&format!(
                "test_asset_exclusions:\n{exclusions}"
            ))))
        };

        assert!(check(&[("a", " "), ("./a", "r")]).is_ok());
        for (declared, message) in [
            (
                &[("a", "r"), ("", "")][..],
                "test_asset_exclusions[1] has an empty resource",
            ),
            (
                &[("a", "r"), ("a", "")],
                "test_asset_exclusions[1] has an empty reason for `a`",
            ),
            (
                &[("a", "r"), ("b", "r"), ("a", "s")],
                "test_asset_exclusions has `a` more than once",
            ),
        ] {
            assert_eq!(check(declared), Err(Problem::Invalid(message.to_string())));
        }
    }

    #[test]
    fn generated_update_excluded_prefixes_are_distinct_and_not_empty() {
        let check = |prefixes: &str| {
            check_generated_update_excluded_prefixes(draft(&with(&format!(
                "generated_update_excluded_prefixes: {prefixes}\n"
            ))))
        };

        let accepted = check("['a', ' a', 'a ', ' ', '  ']").unwrap();
        assert_eq!(
            accepted.generated_update_excluded_prefixes,
            ["a", " a", "a ", " ", "  "]
        );
        for (prefixes, message) in [
            (
                "['a', '', 'a']",
                "generated_update_excluded_prefixes[1] is empty",
            ),
            (
                "['- Status:', 'b', '- Status:', '']",
                "generated_update_excluded_prefixes has `- Status:` more than once",
            ),
        ] {
            assert_eq!(check(prefixes), Err(Problem::Invalid(message.to_string())));
        }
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

    /// risk に軸のフィールドを加える `custom`。
    const SEVERITY: &str = concat!(
        "custom:\n",
        "  item_types:\n",
        "    - id: risk\n",
        "      fields:\n",
        "        - name: severity\n",
        "          display_name: Severity\n",
        "          field_type: !enum\n",
        "            values: [low, medium, high]\n",
    );

    const SPEC: &str = concat!(
        "    - id: spec\n",
        "      display_name: Spec\n",
        "      prefix: SPEC\n",
        "      id_format: '{prefix}-{uuid4}'\n",
    );

    const SPECIFIED_BY: &str = concat!(
        "  relations:\n",
        "    - {id: specified_by, display_name: Specified by, inverse: specifies, direction: upstream, primary: true}\n",
        "    - {id: specifies, display_name: Specifies, inverse: specified_by, direction: downstream, primary: false}\n",
        "    - {id: pairs_with, display_name: Pairs with, inverse: paired_by, direction: peer, primary: true}\n",
        "    - {id: paired_by, display_name: Paired by, inverse: pairs_with, direction: peer, primary: false}\n",
    );

    #[test]
    fn config_of_splits_custom_into_additions_and_custom_types() {
        let config = draft(&with(&format!(
            "custom:\n  note: x\n  item_types:\n{SPEC}    - id: requirement\n      note: x\n      fields: []\n{SPECIFIED_BY}"
        )));

        assert_eq!(config.custom.additions.len(), 1);
        assert_eq!(config.custom.additions[0].type_id, "requirement");
        assert_eq!(config.custom.item_types.len(), 1);
        assert_eq!(config.custom.relations.len(), 4);
    }

    #[test]
    fn custom_ids_and_prefixes_are_unique() {
        assert_invalid(
            check_custom_ids(draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}{SPEC}"
            )))),
            "defines `spec` more than once",
        );
        assert_invalid(
            check_custom_ids(draft(&with(
                "custom:\n  item_types:\n    - {id: adr, fields: []}\n    - {id: adr, fields: []}\n",
            ))),
            "defines `adr` more than once",
        );
        assert_invalid(
            check_custom_ids(draft(&with(&format!(
                "custom:\n  item_types:\n{}",
                SPEC.replace("prefix: SPEC", "prefix: REQ")
            )))),
            "reuses the prefix `REQ`",
        );
        assert_invalid(
            check_custom_ids(draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}{}",
                SPEC.replace("id: spec", "id: note")
            )))),
            "custom.item_types `note` reuses the prefix `SPEC`",
        );
        let twice = format!(
            "custom:\n{SPECIFIED_BY}{}",
            &SPECIFIED_BY["  relations:\n".len()..]
        );
        assert_invalid(
            check_custom_ids(draft(&with(&twice))),
            "custom.relations defines `specified_by` more than once",
        );
    }

    #[test]
    fn builtin_type_attributes_are_builtin_changes() {
        for attribute in [
            "display_name: Requirement",
            "prefix: REQ",
            "id_format: '{prefix}-{uuid4}'",
            "parent_types: [use_case]",
        ] {
            let config = draft(&with(&format!(
                "custom:\n  item_types:\n    - id: requirement\n      {attribute}\n"
            )));
            assert_alters(check_builtin_attributes(config), "of the built-in type");
        }
    }

    #[test]
    fn builtin_type_additions_are_written_as_lists() {
        let addition = |line: &str| {
            check_builtin_attributes(draft(&with(&format!(
                "custom:\n  item_types:\n    - id: requirement\n      {line}\n"
            ))))
        };
        for key in ["fields", "allowed_targets"] {
            for value in ["{name: owner}", "owner"] {
                assert_invalid(
                    addition(&format!("{key}: {value}")),
                    &format!("custom.item_types `requirement` has `{key}`, which is not a list"),
                );
            }
            assert!(addition(&format!("{key}:")).is_ok());
        }
    }

    #[test]
    fn builtin_types_gain_only_upstream_custom_relations_to_custom_types() {
        let addition = |target: &str| {
            draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}    - id: requirement\n      allowed_targets:\n        - {target}\n{SPECIFIED_BY}"
            )))
        };
        assert!(
            check_builtin_relations(addition("{relation: specified_by, targets: [spec]}")).is_ok()
        );
        assert!(check_builtin_relations(addition("{relation: unknown, targets: [spec]}")).is_ok());
        for (target, needle) in [
            (
                "{relation: depends_on, targets: [spec]}",
                "built-in relation `depends_on`",
            ),
            (
                "{relation: derives, targets: [spec]}",
                "built-in relation `derives`",
            ),
            (
                "{relation: pairs_with, targets: [spec]}",
                "not an upstream relation",
            ),
            (
                "{relation: specifies, targets: [spec]}",
                "not an upstream relation",
            ),
            (
                "{relation: specified_by, targets: [use_case]}",
                "not a custom type",
            ),
            (
                "{relation: specified_by, targets: [spec, use_case]}",
                "not a custom type",
            ),
        ] {
            assert_alters(check_builtin_relations(addition(target)), needle);
        }
        for (direction, accepted) in [
            ("!upstream", true),
            ("!peer", false),
            ("!downstream", false),
        ] {
            let config = draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}    - id: requirement\n      allowed_targets:\n        - {{relation: specified_by, targets: [spec]}}\n{}",
                SPECIFIED_BY.replace("upstream", direction)
            )));
            if accepted {
                assert!(check_builtin_relations(config).is_ok());
            } else {
                assert_alters(check_builtin_relations(config), "not an upstream relation");
            }
        }
        for id in ["refines", "is_refined_by"] {
            let redefined = draft(&with(&format!(
                "custom:\n  relations:\n    - {{id: {id}, display_name: R, inverse: x, direction: upstream, primary: true}}\n"
            )));
            assert_alters(
                check_builtin_relations(redefined),
                &format!("redefines the built-in relation `{id}`"),
            );
        }
        let custom_type_to_builtin = draft(&with(&format!(
            "custom:\n  item_types:\n{SPEC}      allowed_targets:\n        - {{relation: derives_from, targets: [requirement]}}\n"
        )));
        assert!(check_builtin_relations(custom_type_to_builtin).is_ok());
    }

    #[test]
    fn reserved_field_names_are_rejected_in_additions_and_custom_types() {
        let field =
            |name: &str| format!("        - {{name: {name}, display_name: X, field_type: text}}\n");
        for name in builtin::RESERVED_FIELDS
            .iter()
            .copied()
            .chain(["risk_exempt"])
        {
            let addition = draft(&with(&format!(
                "custom:\n  item_types:\n    - id: requirement\n      fields:\n{}",
                field(name)
            )));
            assert_alters(check_field_names(addition), "reserves");
        }
        for name in builtin::RESERVED_FIELDS {
            let custom = draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}      fields:\n{}",
                field(name)
            )));
            assert_invalid(check_field_names(custom), "reserves");
        }
        let term = draft(&with(&format!(
            "term_languages: [ja]\ncustom:\n  item_types:\n    - id: ubiquitous_term\n      fields:\n{}",
            field("name_ja")
        )));
        assert_alters(check_field_names(term), "reserves");
        for (type_id, name) in [("requirement", "name_ja"), ("ubiquitous_term", "name_en")] {
            let config = draft(&with(&format!(
                "term_languages: [ja]\ncustom:\n  item_types:\n    - id: {type_id}\n      fields:\n{}",
                field(name)
            )));
            assert!(check_field_names(config).is_ok(), "{type_id}: {name}");
        }
        for name in [builtin::LIKELIHOOD, builtin::IMPACT, builtin::LEVEL] {
            let values = draft(&with(
                &SEVERITY
                    .replace("severity", name)
                    .replace("[low, medium, high]", "[low, high]"),
            ));
            assert_alters(check_field_names(values), "reserves");
        }
        let twice = field("owner") + &field("owner");
        for (item_type, needle) in [
            (SPEC, "`spec` defines `owner` more than once"),
            (
                "    - id: requirement\n",
                "`requirement` adds `owner` more than once",
            ),
        ] {
            let config = draft(&with(&format!(
                "custom:\n  item_types:\n{item_type}      fields:\n{twice}"
            )));
            assert_invalid(check_field_names(config), needle);
        }
        let custom_risk_exempt = draft(&with(&format!(
            "custom:\n  item_types:\n{SPEC}      fields:\n{}",
            field("risk_exempt")
        )));
        assert!(check_field_names(custom_risk_exempt).is_ok());
    }

    #[test]
    fn tags_are_kept_and_aliases_are_expanded_in_custom() {
        let config = draft(&with(&format!(
            "custom:\n  item_types:\n{SPEC}      fields:\n        - &kind\n          name: kind\n          display_name: Kind\n          field_type: !enum\n            values: [a, b]\n        - name: tags\n          display_name: Tags\n          field_type: !list text\n    - id: note\n      display_name: Note\n      prefix: NOTE\n      id_format: '{{prefix}}-{{uuid4}}'\n      fields:\n        - *kind\n"
        )));

        let spec = &config.custom.item_types[0]["fields"];
        assert!(matches!(&spec[0]["field_type"], Value::Tagged(t) if t.tag == "enum"));
        assert!(matches!(&spec[1]["field_type"], Value::Tagged(t) if t.tag == "list"));
        assert_eq!(config.custom.item_types[1]["fields"][0], spec[0]);
    }

    fn full_rows(axes: usize) -> Vec<String> {
        let mut rows = vec![Vec::new()];
        for _ in 0..axes {
            rows = rows
                .into_iter()
                .flat_map(|row: Vec<&str>| {
                    ["high", "medium", "low"].map(|v| {
                        let mut next = row.clone();
                        next.push(v);
                        next
                    })
                })
                .collect();
        }
        rows.into_iter()
            .map(|row| format!("    - [{}, medium]\n", row.join(", ")))
            .collect()
    }

    fn matrix(custom: &str, axes: &str, rows: &[String]) -> Config {
        draft(&with(&format!(
            "{custom}risk_matrix:\n  axes: [{axes}]\n  rows:\n{}",
            rows.concat()
        )))
    }

    #[test]
    fn risk_matrix_with_added_axis_covers_every_combination_once() {
        assert!(check_risk_matrix(draft(BASE)).is_ok());
        assert!(
            check_risk_matrix(matrix(
                SEVERITY,
                "likelihood, impact, severity",
                &full_rows(3)
            ))
            .is_ok()
        );
        assert!(check_risk_matrix(matrix("", "impact, likelihood", &full_rows(2))).is_ok());
    }

    #[test]
    fn risk_matrix_or_default_prefers_the_configured_table() {
        let default = parse(BASE).unwrap().risk_matrix_or_default();

        assert_eq!(default.axes, ["likelihood", "impact"]);
        assert_eq!(default.rows, builtin::DEFAULT_RISK_MATRIX);

        let configured = matrix("", "impact, likelihood", &full_rows(2));
        assert_eq!(
            Some(configured.risk_matrix_or_default()),
            configured.risk_matrix
        );
    }

    #[test]
    fn risk_matrix_rejects_wrong_axes() {
        let rows = full_rows(2);
        assert_invalid(
            check_risk_matrix(matrix(SEVERITY, "likelihood, severity", &rows)),
            "lacks `impact`",
        );
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, likelihood", &rows)),
            "more than once",
        );
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact, level", &full_rows(3))),
            "not a field",
        );
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact, severity", &full_rows(3))),
            "names `severity`, which is not a field",
        );
        assert_invalid(
            check_risk_matrix(matrix(
                &SEVERITY.replace("id: risk", "id: requirement"),
                "likelihood, impact, severity",
                &full_rows(3),
            )),
            "names `severity`, which is not a field",
        );
        for wrong in [
            SEVERITY.replace("[low, medium, high]", "[low, high]"),
            SEVERITY.replace("[low, medium, high]", "[low, medium, high, '4']"),
            SEVERITY.replace("!enum\n            values: [low, medium, high]", "text"),
        ] {
            assert_invalid(
                check_risk_matrix(matrix(
                    &wrong,
                    "likelihood, impact, severity",
                    &full_rows(3),
                )),
                "not exactly high, medium and low",
            );
        }
        assert_invalid(
            check_risk_matrix(draft(&with("risk_matrix: {rows: [[high, high, high]]}\n"))),
            "lacks `likelihood`",
        );
    }

    #[test]
    fn risk_matrix_rejects_wrong_rows() {
        let mut rows = full_rows(2);
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact", &rows[..8])),
            "covers 8 of the 9",
        );
        rows.push("    - [high, high, high]\n".to_string());
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact", &rows)),
            "repeats",
        );
        let mut cells = full_rows(2);
        for row in ["[high, high, critical]", "[critical, high, high]"] {
            cells[0] = format!("    - {row}\n");
            assert_invalid(
                check_risk_matrix(matrix("", "likelihood, impact", &cells)),
                "`critical`",
            );
        }
        cells[0] = "    - [high, high]\n".to_string();
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact", &cells)),
            "has 2 values",
        );
        cells[0] = "    - [high, high, high, high]\n".to_string();
        assert_invalid(
            check_risk_matrix(matrix("", "likelihood, impact", &cells)),
            "has 4 values",
        );
        assert_invalid(
            check_risk_matrix(draft(&with("risk_matrix: {axes: [likelihood, impact]}\n"))),
            "covers 0 of the 9",
        );
    }

    #[test]
    fn propagation_is_declared_only_on_upstream_custom_relations() {
        let declared = |names: &str| {
            draft(&with(&format!(
                "custom:\n  item_types:\n{SPEC}{SPECIFIED_BY}propagating_relations: [{names}]\n"
            )))
        };
        assert_eq!(
            check_propagating_relations(declared("specified_by"))
                .unwrap()
                .propagating_relations,
            ["specified_by"]
        );
        let tagged = draft(&with(&format!(
            "custom:\n{}propagating_relations: [specified_by]\n",
            SPECIFIED_BY.replace("upstream", "!upstream")
        )));
        assert!(check_propagating_relations(tagged).is_ok());
        for (names, needle) in [
            ("specifies", "not upstream"),
            ("pairs_with", "not upstream"),
            ("refines", "built-in relation"),
            ("unknown", "does not define"),
            ("specified_by, specified_by", "more than once"),
        ] {
            assert_invalid(check_propagating_relations(declared(names)), needle);
        }
    }

    #[test]
    fn custom_types_take_locations_sections_and_intervals() {
        let text = with(&format!(
            "custom:\n  item_types:\n{SPEC}sections:\n  spec:\n    - {{value: api, heading: API}}\nstale_after_days: {{spec: 30}}\n"
        ))
        .replace("locations:\n", "locations:\n  spec: {path: docs/spec, title: Spec}\n");

        let config = parse(&text).unwrap();

        assert_eq!(config.locations["spec"].title, "Spec");
        assert_eq!(config.sections["spec"][0].value, "api");
        assert_eq!(config.stale_after_days["spec"], 30);
    }

    #[test]
    fn builtin_change_names_the_file() {
        let root = tree(&["mitodoke.yaml"]);
        fs::write(
            root.path().join(FILE_NAME),
            with("custom:\n  item_types:\n    - {id: adr, prefix: DEC}\n"),
        )
        .unwrap();
        let file = locate(root.path(), None).unwrap();

        let error = read(&file).unwrap_err();

        assert!(
            matches!(error, ConfigError::AltersBuiltin { .. }),
            "{error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!(
                "config file {} changes the built-in definitions: custom.item_types `adr` sets `prefix` of the built-in type",
                file.path.display()
            )
        );
    }
}
