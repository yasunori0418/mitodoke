//! outturn のエンベロープを組み立て、mitodoke のコードと exit code を決める。
//! outturn の crate の型はこのモジュールの外へ出さない。

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use outturn::{Identity, Key, derive_id};
use serde_json::{Map, Value, json};

/// `results[]` のただ 1 つの要素の `subject.name`。
pub const SUBJECT: &str = "documents";

/// 書いたファイルを表す item の `kind`。
pub const FILE_KIND: &str = "file";

/// `--check` で、生成した内容と違うか無いファイルを表す契約名。
pub const OUTDATED_FILE: &str = "outdated_file";

/// その実行で指摘に働く強さ。exit code を 0 でなくするなら失敗、しないなら報告である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    Failure,
    Report,
}

/// 契約名から item の `kind` を作る。契約名をそのまま使う。
pub fn kind_of(contract: &str) -> String {
    contract.to_string()
}

/// 契約名と強さから指摘のコードを作る。失敗は `E_MITODOKE_`、報告は `W_MITODOKE_` で始まる。
pub fn code_of(contract: &str, strength: Strength) -> String {
    let prefix = match strength {
        Strength::Failure => "E",
        Strength::Report => "W",
    };
    format!("{prefix}_MITODOKE_{}", contract.to_ascii_uppercase())
}

/// サブコマンドが決まる前に誤りで終わった実行の `command`。
pub const UNKNOWN_COMMAND: &str = "mitodoke";

/// 入力や環境の誤り（exit code 2）に使う outturn の共通コード。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonCode {
    Input,
    NotFound,
    Io,
    Permission,
    Precondition,
    Internal,
}

impl CommonCode {
    /// コードの文字列を返す。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Input => "E_INPUT",
            Self::NotFound => "E_NOTFOUND",
            Self::Io => "E_IO",
            Self::Permission => "E_PERMISSION",
            Self::Precondition => "E_PRECONDITION",
            Self::Internal => "E_INTERNAL",
        }
    }
}

/// 入力や環境の誤り 1 つ。`message` は英語で、原因の入力を名指す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunError {
    pub code: CommonCode,
    pub message: String,
    /// `detail` に置くキーと値の組。
    pub detail: Vec<(String, String)>,
}

/// item 1 つに付く指摘。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub strength: Strength,
    pub message: String,
}

/// item が表すもの。`key` と `label` と item の `info` はここから決まる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// 文書。`key` は ID、`label` は `name`、`info.file` は設定ファイルのあるディレクトリからの相対パス。
    Document {
        id: String,
        name: String,
        file: PathBuf,
    },
    /// 文書の ID を持たないファイル。`key` と `label` は設定ファイルのあるディレクトリからの相対パス。
    File { path: PathBuf },
    /// 値で表すもの。`key` と `label` は値。
    Value { value: String },
}

/// ファイルに加えた変更、または加えるはずだった変更。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Add,
    Modify,
}

/// 再確認待ちの item に添える、基準時刻より新しい上流 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    pub id: String,
    /// たどった relation の名前。
    pub relation: String,
    /// 上流の `generated.at` の書かれたままの値。
    pub at: String,
}

/// 結果の item 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultItem {
    pub kind: String,
    pub target: Target,
    pub findings: Vec<Finding>,
    pub change: Option<Change>,
    /// 再確認待ちの item の `info` に置く上流。ほかの item では空にする。
    pub upstreams: Vec<Upstream>,
}

impl ResultItem {
    /// 契約と対象の組の item を作る。指摘が 1 つも無ければ item にしないので `None` を返す。
    pub fn contract(contract: &str, target: Target, findings: Vec<Finding>) -> Option<Self> {
        (!findings.is_empty()).then(|| Self {
            kind: kind_of(contract),
            target,
            findings,
            change: None,
            upstreams: Vec::new(),
        })
    }

    /// 生成した内容と違うか無いファイルの item を、渡された強さの指摘で作る。`change` は書くはずだった変更で、
    /// `Add` なら無いこと、`Modify` なら内容が違うことを指摘にする。
    pub fn outdated_file(path: PathBuf, change: Change, strength: Strength) -> Self {
        let message = match change {
            Change::Add => "does not exist",
            Change::Modify => "differs from the generated content",
        };
        Self {
            kind: kind_of(OUTDATED_FILE),
            target: Target::File { path },
            findings: vec![Finding {
                strength,
                message: message.to_string(),
            }],
            change: Some(change),
            upstreams: Vec::new(),
        }
    }

    /// 生成の対象に無いのに残っているファイルの item を、渡された強さの指摘で作る。`changes[]` には並べない。
    pub fn leftover_file(path: PathBuf, strength: Strength) -> Self {
        Self {
            kind: kind_of(OUTDATED_FILE),
            target: Target::File { path },
            findings: vec![Finding {
                strength,
                message: "is not a generated file".to_string(),
            }],
            change: None,
            upstreams: Vec::new(),
        }
    }

    /// 書いたファイル、または書くはずだったファイルの item を作る。パスは設定ファイルのあるディレクトリからの相対パス。
    pub fn file(path: PathBuf, change: Change) -> Self {
        Self {
            kind: FILE_KIND.to_string(),
            target: Target::File { path },
            findings: Vec::new(),
            change: Some(change),
            upstreams: Vec::new(),
        }
    }
}

/// サブコマンドの種類。`dryRun` と `changes[]` の出し方を決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// 読むだけ。`dryRun` は真で、`changes[]` を出さない。
    ReadOnly,
    /// ファイルを書く。`dryRun` は偽で、`changes[]` に書いた変更を並べる。
    Writes,
    /// `--check` を付けた生成。`dryRun` は真で、`changes[]` に書くはずだった変更を並べる。
    WritesChecked,
}

impl CommandKind {
    fn dry_run(self) -> bool {
        self != Self::Writes
    }
}

/// 実行 1 つの情報。時刻は書く書式の文字列で受ける。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// サブコマンドの名前。決まる前の誤りでは `UNKNOWN_COMMAND` を使う。
    pub command: String,
    pub started_at: String,
    pub finished_at: String,
    /// 実行時の作業ディレクトリの絶対パス。
    pub working_directory: PathBuf,
    pub info: RunInfo,
}

/// トップレベルの `info` に記録する暗黙の入力。読んだものと使ったものだけを `Some` にする。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunInfo {
    /// 読んだ設定ファイルの絶対パス（`configFile`）。
    pub config_file: Option<PathBuf>,
    /// 環境変数 `MITODOKE_GENERATED_BY` から取った値（`generatedByEnv`）。
    pub generated_by_env: Option<String>,
    /// 設定のコマンドの出力から作った人の識別子（`humanId`）。
    pub human_id: Option<String>,
}

/// 組み立てた結果と exit code。
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    envelope: outturn::Envelope,
    text: String,
    exit_code: u8,
}

impl Report {
    /// exit code（0・1・2 と、割り込みの中断の 130）を返す。
    pub fn exit_code(&self) -> u8 {
        self.exit_code
    }

    /// `--json` で出すエンベロープの文字列を返す。末尾に改行を付ける。
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(&self.envelope)
            .expect("envelope has only JSON values with string keys");
        json.push('\n');
        json
    }

    /// 標準出力に出す汎用の text 出力を返す。exit code 2 の結果では空の文字列を返す。
    pub fn to_text(&self) -> String {
        self.text.clone()
    }
}

/// 結果のエンベロープを組み立てる。`failed` の item があれば exit code は 1、無ければ 0 になる。
/// 同じ `kind` と `key` の item は最初の位置に 1 つにまとめ、item は渡された順に並べる。
/// item の id を導出できなければ `E_INTERNAL` の誤りの結果を返す。
pub fn report(
    run: &Run,
    kind: CommandKind,
    items: Vec<ResultItem>,
    result_info: Option<Map<String, Value>>,
) -> Report {
    let items = merge_same_items(items);
    let mut built = Vec::with_capacity(items.len());
    let mut changes = Vec::new();
    for item in &items {
        let id = match derive_id(&Identity {
            kind: item.kind.clone(),
            key: Key::String(key_of(&item.target)),
        }) {
            Ok(id) => id,
            Err(e) => {
                return error_report(
                    run,
                    Some(kind),
                    vec![RunError {
                        code: CommonCode::Internal,
                        message: e.to_string(),
                        detail: Vec::new(),
                    }],
                );
            }
        };
        if let (Some(change), true) = (item.change, kind != CommandKind::ReadOnly) {
            changes.push(outturn::Change {
                kind: match change {
                    Change::Add => outturn::ChangeKind::Add,
                    Change::Modify => outturn::ChangeKind::Modify,
                },
                item_id: id.clone(),
                reversible: true,
                info: None,
            });
        }
        built.push(item_of(id, item));
    }
    let failed = built
        .iter()
        .any(|i| i.status == outturn::ItemStatus::Failed);
    let status = if failed {
        outturn::Status::Error
    } else {
        outturn::Status::Success
    };
    let envelope = outturn::Envelope {
        spec_version: 1,
        tool: tool(),
        command: run.command.clone(),
        status,
        dry_run: kind.dry_run(),
        started_at: run.started_at.clone(),
        finished_at: run.finished_at.clone(),
        working_directory: path_string(&run.working_directory),
        errors: Vec::new(),
        warnings: Vec::new(),
        info: run_info(&run.info),
        results: vec![outturn::SubjectResult {
            subject: outturn::Subject {
                name: SUBJECT.to_string(),
            },
            status,
            generation: None,
            started_at: run.started_at.clone(),
            finished_at: run.finished_at.clone(),
            errors: Vec::new(),
            warnings: Vec::new(),
            result: outturn::ResultBody {
                items: built,
                changes,
                info: result_info.map(Value::Object),
            },
        }],
    };
    Report {
        envelope,
        text: text_of(&items, kind),
        exit_code: u8::from(failed),
    }
}

/// 起票の結果を組み立てる。item は書いたファイル 1 つで、ID を `results[].result.info.id` に置く。
/// text は `id:` と `file:` の 2 行にする。`file` は設定ファイルのあるディレクトリからの相対パス。
pub fn created_report(run: &Run, id: &str, file: PathBuf) -> Report {
    let text = format!("id: {id}\nfile: {}\n", path_string(&file));
    let info = Map::from_iter([("id".to_string(), Value::String(id.to_string()))]);
    let mut built = report(
        run,
        CommandKind::Writes,
        vec![ResultItem::file(file, Change::Add)],
        Some(info),
    );
    if built.exit_code == 0 {
        built.text = text;
    }
    built
}

/// 情報の一覧に出す文書 1 つ。`file` は設定ファイルのあるディレクトリからの相対パス。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedDocument {
    pub id: String,
    pub name: String,
    pub file: PathBuf,
}

/// 到達率 1 つ。`type_id` は分母にする型の名前。
#[derive(Debug, Clone, PartialEq)]
pub struct ReachRate {
    pub type_id: &'static str,
    pub total: usize,
    pub reached: usize,
    pub ratio: f64,
}

/// `gap` の、item にしない情報の一覧と到達率。どれも渡された順に出す。
#[derive(Debug, Clone, PartialEq)]
pub struct GapInfo {
    pub exempt: Vec<ListedDocument>,
    pub exempt_quality: Vec<ListedDocument>,
    pub human_judgement: Vec<ListedDocument>,
    pub reach: Vec<ReachRate>,
}

/// `gap` の結果を組み立てる。情報の一覧と到達率を `results[].result.info` に置き、text では item の後ろに続ける。
/// text では空の一覧の見出しを出さない。
pub fn gap_report(run: &Run, items: Vec<ResultItem>, info: &GapInfo) -> Report {
    let mut result_info = Map::new();
    let mut text = String::new();
    for (key, documents) in [
        ("exempt", &info.exempt),
        ("exempt_quality", &info.exempt_quality),
        ("human_judgement", &info.human_judgement),
    ] {
        if !documents.is_empty() {
            let _ = writeln!(text, "## {key}");
        }
        let mut rows = Vec::with_capacity(documents.len());
        for d in documents {
            let file = path_string(&d.file);
            let _ = writeln!(text, "{}\t{}\t{file}", d.id, d.name);
            rows.push(json!({"id": d.id, "name": d.name, "file": file}));
        }
        result_info.insert(key.to_string(), Value::Array(rows));
    }
    text.push_str("## reach\n");
    let mut reach = Map::new();
    for r in &info.reach {
        // text の綴りも JSON の数値から作り、1 を `1.0` と書く。
        let ratio = json!(r.ratio);
        let _ = writeln!(text, "{}\t{}\t{}\t{ratio}", r.type_id, r.reached, r.total);
        let rate = json!({"total": r.total, "reached": r.reached, "ratio": ratio});
        reach.insert(r.type_id.to_string(), rate);
    }
    result_info.insert("reach".to_string(), Value::Object(reach));
    let mut built = report(run, CommandKind::ReadOnly, items, Some(result_info));
    if built.exit_code != 2 {
        built.text.push_str(&text);
    }
    built
}

/// 対応表の test_condition と、その test_condition が軽減する risk。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixCondition {
    pub document: ListedDocument,
    pub risks: Vec<ListedDocument>,
}

/// 対応表の test_case と、その test_case が覆う test_condition。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixCase {
    pub document: ListedDocument,
    pub test_conditions: Vec<MatrixCondition>,
}

/// 設定で外していないテスト資産と、その資産を指す test_case。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixAsset {
    pub resource: String,
    pub kind: String,
    pub tests: Vec<String>,
    pub test_cases: Vec<MatrixCase>,
}

/// 設定の除外 1 つと、外した資産を指す test_case。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcludedAsset {
    pub resource: String,
    pub reason: String,
    pub test_cases: Vec<MatrixCase>,
}

/// 一覧に無い資産を指す test_case。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlistedCase {
    pub resource: String,
    pub test_case: MatrixCase,
}

/// `matrix` の対応表。どの列も渡された順に出す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixInfo {
    pub assets: Vec<MatrixAsset>,
    pub excluded_assets: Vec<ExcludedAsset>,
    pub test_cases_without_asset: Vec<UnlistedCase>,
}

/// `matrix` の結果を組み立てる。対応表を `results[].result.info` に置き、item は常に空にする。
/// text は同じキーを見出しにした節だけにする。`assets` のほかの空の節は、見出しも出さない。
pub fn matrix_report(run: &Run, info: &MatrixInfo) -> Report {
    let mut text = "## assets\n".to_string();
    let mut assets = Vec::with_capacity(info.assets.len());
    for asset in &info.assets {
        let (resource, kind, tests) = (&asset.resource, &asset.kind, &asset.tests);
        let _ = writeln!(text, "{resource}\t{kind}\t{}", tests.len());
        push_cases(&mut text, &asset.test_cases);
        let cases = cases_json(&asset.test_cases);
        assets
            .push(json!({"resource": resource, "kind": kind, "tests": tests, "test_cases": cases}));
    }
    if !info.excluded_assets.is_empty() {
        text.push_str("## excluded_assets\n");
    }
    let mut excluded = Vec::with_capacity(info.excluded_assets.len());
    for asset in &info.excluded_assets {
        let (resource, reason) = (&asset.resource, &asset.reason);
        let _ = writeln!(text, "{resource}\t{reason}");
        push_cases(&mut text, &asset.test_cases);
        let cases = cases_json(&asset.test_cases);
        excluded.push(json!({"resource": resource, "reason": reason, "test_cases": cases}));
    }
    if !info.test_cases_without_asset.is_empty() {
        text.push_str("## test_cases_without_asset\n");
    }
    let mut unlisted = Vec::with_capacity(info.test_cases_without_asset.len());
    for case in &info.test_cases_without_asset {
        let document = &case.test_case.document;
        let _ = writeln!(
            text,
            "{}\t{}\t{}",
            document.id, document.name, case.resource
        );
        push_conditions(&mut text, 1, &case.test_case.test_conditions);
        let mut row = case_json(&case.test_case);
        row["resource"] = json!(case.resource);
        unlisted.push(row);
    }
    let result_info = Map::from_iter([
        ("assets".to_string(), Value::Array(assets)),
        ("excluded_assets".to_string(), Value::Array(excluded)),
        (
            "test_cases_without_asset".to_string(),
            Value::Array(unlisted),
        ),
    ]);
    let mut built = report(run, CommandKind::ReadOnly, Vec::new(), Some(result_info));
    built.text = text;
    built
}

/// test_case の行をタブ 1 つ、その下の test_condition と risk の行を 1 つずつ深く字下げして続ける。
fn push_cases(text: &mut String, cases: &[MatrixCase]) {
    for case in cases {
        let _ = writeln!(text, "\t{}\t{}", case.document.id, case.document.name);
        push_conditions(text, 2, &case.test_conditions);
    }
}

fn push_conditions(text: &mut String, depth: usize, conditions: &[MatrixCondition]) {
    let indent = "\t".repeat(depth);
    for condition in conditions {
        let document = &condition.document;
        let _ = writeln!(text, "{indent}{}\t{}", document.id, document.name);
        for risk in &condition.risks {
            let _ = writeln!(text, "{indent}\t{}\t{}", risk.id, risk.name);
        }
    }
}

fn cases_json(cases: &[MatrixCase]) -> Vec<Value> {
    cases.iter().map(case_json).collect()
}

fn case_json(case: &MatrixCase) -> Value {
    let conditions = case.test_conditions.iter().map(|condition| {
        let risks: Vec<_> = condition.risks.iter().map(document_json).collect();
        let mut row = document_json(&condition.document);
        row["risks"] = Value::Array(risks);
        row
    });
    let conditions = conditions.collect();
    let mut row = document_json(&case.document);
    row["test_conditions"] = Value::Array(conditions);
    row
}

fn document_json(document: &ListedDocument) -> Value {
    json!({"id": document.id, "name": document.name, "file": path_string(&document.file)})
}

/// `check` の、item にしない情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckInfo {
    /// 読み飛ばしか検証の前段の違反があるので働かせなかった契約の名前。
    pub contracts_not_run: Vec<&'static str>,
    /// 基準のリビジョンを渡さなかったので、更新漏れを検査しなかったか。
    pub generated_update_check_skipped: bool,
}

/// `check` の結果を組み立てる。働かせなかった契約と、更新漏れの検査を飛ばしたことを `results[].result.info` に置き、
/// text では item の後ろに 1 行ずつ続ける。記録するものが無ければ、キーも行も出さない。
pub fn check_report(run: &Run, items: Vec<ResultItem>, info: &CheckInfo) -> Report {
    let mut result_info = Map::new();
    let mut text = String::new();
    if !info.contracts_not_run.is_empty() {
        result_info.insert("contracts_not_run".into(), json!(info.contracts_not_run));
        let names = info.contracts_not_run.join(", ");
        let _ = writeln!(text, "contracts_not_run: {names}");
    }
    if info.generated_update_check_skipped {
        result_info.insert("generated_update_check_skipped".into(), Value::Bool(true));
        text.push_str("generated_update_check_skipped: true\n");
    }
    let result_info = (!result_info.is_empty()).then_some(result_info);
    let mut built = report(run, CommandKind::ReadOnly, items, result_info);
    if built.exit_code != 2 {
        built.text.push_str(&text);
    }
    built
}

/// `fresh` の、item にしない情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreshInfo {
    /// 基準のリビジョンを渡さなかったので、更新漏れを検査しなかったか。
    pub generated_update_check_skipped: bool,
}

/// `fresh` の結果を組み立てる。更新漏れを検査しなかった実行だけ、そのことを `results[].result.info` に置き、
/// text では item の後ろに 1 行で続ける。
pub fn fresh_report(run: &Run, items: Vec<ResultItem>, info: &FreshInfo) -> Report {
    if !info.generated_update_check_skipped {
        return report(run, CommandKind::ReadOnly, items, None);
    }
    let key = "generated_update_check_skipped";
    let result_info = Map::from_iter([(key.to_string(), Value::Bool(true))]);
    let mut built = report(run, CommandKind::ReadOnly, items, Some(result_info));
    if built.exit_code != 2 {
        let _ = writeln!(built.text, "{key}: true");
    }
    built
}

/// 入力や環境の誤りで終わる実行のエンベロープを組み立てる。`results[]` は空で、exit code は 2 になる。
/// `dryRun` は、サブコマンドの種類が決まっていればその値、決まる前は真にする。
pub fn error_report(run: &Run, kind: Option<CommandKind>, errors: Vec<RunError>) -> Report {
    let envelope = outturn::Envelope {
        spec_version: 1,
        tool: tool(),
        command: run.command.clone(),
        status: outturn::Status::Error,
        dry_run: kind.is_none_or(CommandKind::dry_run),
        started_at: run.started_at.clone(),
        finished_at: run.finished_at.clone(),
        working_directory: path_string(&run.working_directory),
        errors: errors
            .into_iter()
            .map(|e| outturn::Error {
                code: e.code.as_str().to_string(),
                message: e.message,
                detail: (!e.detail.is_empty()).then(|| {
                    e.detail
                        .into_iter()
                        .map(|(k, v)| (k, Value::String(v)))
                        .collect()
                }),
            })
            .collect(),
        warnings: Vec::new(),
        info: run_info(&run.info),
        results: Vec::new(),
    };
    Report {
        envelope,
        text: String::new(),
        exit_code: 2,
    }
}

/// 人の割り込みで中断した実行のエンベロープを組み立てる。`results[]` は空で、exit code は 130 になる。
pub fn interrupted_report(run: &Run, message: &str) -> Report {
    let mut report = error_report(run, Some(CommandKind::Writes), Vec::new());
    report.envelope.errors.push(outturn::Error {
        code: code_of("interrupted", Strength::Failure),
        message: message.to_string(),
        detail: None,
    });
    report.exit_code = 130;
    report
}

/// exit code 2 で終わるときに標準エラーへ出す診断の文。誤り 1 つを `error: <message>` の 1 行にする。
pub fn diagnostic_text(errors: &[RunError]) -> String {
    errors
        .iter()
        .map(|e| format!("error: {}\n", e.message))
        .collect()
}

fn tool() -> outturn::Tool {
    outturn::Tool {
        name: env!("CARGO_PKG_NAME").to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// 値のあるキーだけを持つ `info` を作る。どのキーにも値が無ければ `info` を出さない。
fn run_info(info: &RunInfo) -> Option<Value> {
    let mut map = Map::new();
    if let Some(path) = &info.config_file {
        map.insert("configFile".into(), Value::String(path_string(path)));
    }
    if let Some(value) = &info.generated_by_env {
        map.insert("generatedByEnv".into(), Value::String(value.clone()));
    }
    if let Some(value) = &info.human_id {
        map.insert("humanId".into(), Value::String(value.clone()));
    }
    (!map.is_empty()).then_some(Value::Object(map))
}

/// 同じ `kind` と `key` の item を、最初に現れた位置に 1 つにまとめる。指摘は現れた順に並べる。
fn merge_same_items(items: Vec<ResultItem>) -> Vec<ResultItem> {
    let mut index: HashMap<(String, String), usize> = HashMap::new();
    let mut merged: Vec<ResultItem> = Vec::new();
    for item in items {
        let key = (item.kind.clone(), key_of(&item.target));
        match index.get(&key) {
            Some(&i) => {
                merged[i].findings.extend(item.findings);
                merged[i].change = merged[i].change.or(item.change);
                merged[i].upstreams.extend(item.upstreams);
            }
            None => {
                index.insert(key, merged.len());
                merged.push(item);
            }
        }
    }
    merged
}

/// パスを JSON の文字列にする。UTF-8 でない部分は置き換え文字になる。
fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn key_of(target: &Target) -> String {
    match target {
        Target::Document { id, .. } => id.clone(),
        Target::File { path } => path_string(path),
        Target::Value { value } => value.clone(),
    }
}

fn label_of(target: &Target) -> String {
    match target {
        Target::Document { name, .. } => name.clone(),
        Target::File { path } => path_string(path),
        Target::Value { value } => value.clone(),
    }
}

fn file_of(target: &Target) -> String {
    match target {
        Target::Document { file, .. } => path_string(file),
        Target::File { .. } | Target::Value { .. } => String::new(),
    }
}

/// 汎用の text 出力を作る。item を `kind` ごとにまとめ、`kind` が初めて現れた順に並べる。
/// 行はタブで区切った `key`・`label`・`file`・コード・メッセージで、指摘 1 つを 1 行にする。
/// 指摘の無い item は `file` までを書き、上流は item の行の下に字下げして並べる。`changes[]` を出す種類では `## changes` の節を加える。
fn text_of(items: &[ResultItem], kind: CommandKind) -> String {
    if items.is_empty() {
        return "No findings.\n".to_string();
    }
    let mut kinds: Vec<&str> = Vec::new();
    for item in items {
        if !kinds.contains(&item.kind.as_str()) {
            kinds.push(&item.kind);
        }
    }
    let mut out = String::new();
    for k in kinds {
        let _ = writeln!(out, "## {k}");
        for item in items.iter().filter(|i| i.kind == k) {
            let head = format!(
                "{}\t{}\t{}",
                key_of(&item.target),
                label_of(&item.target),
                file_of(&item.target)
            );
            let failures = item
                .findings
                .iter()
                .filter(|f| f.strength == Strength::Failure);
            let reports = item
                .findings
                .iter()
                .filter(|f| f.strength == Strength::Report);
            let mut findings = failures.chain(reports).peekable();
            if findings.peek().is_none() {
                let _ = writeln!(out, "{head}");
            }
            for f in findings {
                let _ = writeln!(
                    out,
                    "{head}\t{}\t{}",
                    code_of(&item.kind, f.strength),
                    f.message
                );
            }
            for u in &item.upstreams {
                let _ = writeln!(out, "\t{}\t{}\t{}", u.id, u.relation, u.at);
            }
        }
    }
    let changes: Vec<_> = items
        .iter()
        .filter(|_| kind != CommandKind::ReadOnly)
        .filter_map(|i| i.change.map(|c| (c, key_of(&i.target))))
        .collect();
    if !changes.is_empty() {
        out.push_str("## changes\n");
        for (change, path) in changes {
            let verb = match change {
                Change::Add => "add",
                Change::Modify => "modify",
            };
            let _ = writeln!(out, "{verb}\t{path}");
        }
    }
    out
}

/// 失敗の指摘が 1 つでもあれば `failed` にし、最初の失敗を `error` に置く。
/// 2 つめからの失敗のメッセージは `error.detail.additional` に並べ、報告の指摘は `warnings` に置く。
fn item_of(id: String, item: &ResultItem) -> outturn::Item {
    let contract = item.kind.as_str();
    let mut failures = item
        .findings
        .iter()
        .filter(|f| f.strength == Strength::Failure);
    let error = failures.next().map(|first| {
        let rest: Vec<Value> = failures.map(|f| Value::String(f.message.clone())).collect();
        outturn::Error {
            code: code_of(contract, Strength::Failure),
            message: first.message.clone(),
            detail: (!rest.is_empty())
                .then(|| Map::from_iter([("additional".to_string(), Value::Array(rest))])),
        }
    });
    let warnings = item
        .findings
        .iter()
        .filter(|f| f.strength == Strength::Report)
        .map(|f| outturn::Warning {
            code: code_of(contract, Strength::Report),
            message: f.message.clone(),
            detail: None,
        })
        .collect();
    let info = match &item.target {
        Target::Document { file, .. } => {
            let mut info = json!({"file": path_string(file)});
            if !item.upstreams.is_empty() {
                let upstream =
                    |u: &Upstream| json!({"id": u.id, "relation": u.relation, "at": u.at});
                info["upstreams"] = item.upstreams.iter().map(upstream).collect();
            }
            Some(info)
        }
        Target::File { .. } | Target::Value { .. } => None,
    };
    outturn::Item {
        id,
        kind: item.kind.clone(),
        label: Some(label_of(&item.target)),
        status: if error.is_some() {
            outturn::ItemStatus::Failed
        } else {
            outturn::ItemStatus::Success
        },
        error,
        warnings,
        info,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(id: &str) -> Target {
        Target::Document {
            id: id.to_string(),
            name: format!("{id} の名前"),
            file: PathBuf::from(format!("docs/{id}.md")),
        }
    }

    fn finding(strength: Strength, message: &str) -> Finding {
        Finding {
            strength,
            message: message.to_string(),
        }
    }

    fn item_json(item: &ResultItem) -> Value {
        serde_json::to_value(item_of("id".to_string(), item)).unwrap()
    }

    #[test]
    fn created_report_puts_id_in_result_info_and_text_in_two_lines() {
        let report = created_report(
            &run("new"),
            "REQ-1",
            PathBuf::from("docs/requirements/a.md"),
        );

        let json: Value = serde_json::from_str(&report.to_json()).unwrap();
        let result = &json["results"][0]["result"];
        assert_eq!(report.exit_code(), 0);
        assert_eq!(
            report.to_text(),
            "id: REQ-1\nfile: docs/requirements/a.md\n"
        );
        assert_eq!(result["info"]["id"], "REQ-1");
        assert_eq!(result["items"][0]["kind"], "file");
        assert_eq!(result["items"][0]["label"], "docs/requirements/a.md");
        assert_eq!(result["changes"][0]["kind"], "add");
        assert_eq!(json["dryRun"], false);
    }

    fn listed(id: &str) -> ListedDocument {
        ListedDocument {
            id: id.to_string(),
            name: format!("{id} の名前"),
            file: PathBuf::from(format!("docs/{id}.md")),
        }
    }

    fn rate(type_id: &'static str, total: usize, reached: usize, ratio: f64) -> ReachRate {
        ReachRate {
            type_id,
            total,
            reached,
            ratio,
        }
    }

    fn gap_info() -> GapInfo {
        GapInfo {
            exempt: vec![listed("REQ-002"), listed("REQ-003")],
            exempt_quality: Vec::new(),
            human_judgement: vec![listed("TC-001")],
            reach: vec![
                rate("requirement", 3, 1, 1.0 / 3.0),
                rate("test_plan", 2, 2, 1.0),
                rate("quality", 0, 0, 1.0),
            ],
        }
    }

    const GAP_INFO_TEXT: &str = "## exempt\n\
         REQ-002\tREQ-002 の名前\tdocs/REQ-002.md\n\
         REQ-003\tREQ-003 の名前\tdocs/REQ-003.md\n\
         ## human_judgement\n\
         TC-001\tTC-001 の名前\tdocs/TC-001.md\n\
         ## reach\n\
         requirement\t1\t3\t0.3333333333333333\n\
         test_plan\t2\t2\t1.0\n\
         quality\t0\t0\t1.0\n";

    #[test]
    fn gap_report_puts_lists_and_reach_in_result_info() {
        let report = gap_report(&run("gap"), Vec::new(), &gap_info());

        let v = json(&report);
        assert_eq!(report.exit_code(), 0);
        assert_eq!(v["dryRun"], true);
        assert_eq!(
            v["results"][0]["result"]["info"],
            json!({
                "exempt": [
                    {"id": "REQ-002", "name": "REQ-002 の名前", "file": "docs/REQ-002.md"},
                    {"id": "REQ-003", "name": "REQ-003 の名前", "file": "docs/REQ-003.md"},
                ],
                "exempt_quality": [],
                "human_judgement": [
                    {"id": "TC-001", "name": "TC-001 の名前", "file": "docs/TC-001.md"},
                ],
                "reach": {
                    "requirement": {"total": 3, "reached": 1, "ratio": 1.0 / 3.0},
                    "test_plan": {"total": 2, "reached": 2, "ratio": 1.0},
                    "quality": {"total": 0, "reached": 0, "ratio": 1.0},
                },
            })
        );
    }

    #[test]
    fn gap_text_shows_lists_with_rows_and_reach_after_items() {
        let item = ResultItem::contract(
            "unmitigated_risk",
            doc("RISK-001"),
            vec![finding(Strength::Failure, "x")],
        )
        .unwrap();

        let without_items = gap_report(&run("gap"), Vec::new(), &gap_info());
        let with_item = gap_report(&run("gap"), vec![item], &gap_info());

        assert_eq!(
            without_items.to_text(),
            format!("No findings.\n{GAP_INFO_TEXT}")
        );
        assert_eq!(with_item.exit_code(), 1);
        assert_eq!(
            with_item.to_text(),
            format!(
                "## unmitigated_risk\n\
                 RISK-001\tRISK-001 の名前\tdocs/RISK-001.md\tE_MITODOKE_UNMITIGATED_RISK\tx\n\
                 {GAP_INFO_TEXT}"
            )
        );
    }

    fn matrix_case(id: &str, conditions: Vec<MatrixCondition>) -> MatrixCase {
        MatrixCase {
            document: listed(id),
            test_conditions: conditions,
        }
    }

    /// 資産 2 つのうち 1 つに test_case があり、除外と一覧に無い資産の test_case を 1 つずつ持つ対応表。
    fn matrix_info() -> MatrixInfo {
        let condition = |id, risks: &[&str]| MatrixCondition {
            document: listed(id),
            risks: risks.iter().map(|id| listed(id)).collect(),
        };
        let asset = |resource: &str, tests: &[&str], test_cases| MatrixAsset {
            resource: resource.to_string(),
            kind: "charter".to_string(),
            tests: tests.iter().map(ToString::to_string).collect(),
            test_cases,
        };
        let conditions = vec![
            condition("TC-1", &["RISK-1", "RISK-2"]),
            condition("TC-2", &[]),
        ];
        MatrixInfo {
            assets: vec![
                asset("a", &["y", "x"], vec![matrix_case("CASE-1", conditions)]),
                asset("b", &[""], Vec::new()),
            ],
            excluded_assets: vec![ExcludedAsset {
                resource: "c".to_string(),
                reason: "理由".to_string(),
                test_cases: vec![matrix_case("CASE-2", Vec::new())],
            }],
            test_cases_without_asset: vec![UnlistedCase {
                resource: "d".to_string(),
                test_case: matrix_case("CASE-3", vec![condition("TC-1", &["RISK-1"])]),
            }],
        }
    }

    #[test]
    fn matrix_report_puts_the_table_in_result_info_without_items() {
        let report = matrix_report(&run("matrix"), &matrix_info());

        let v = json(&report);
        assert_eq!(report.exit_code(), 0);
        assert_eq!(v["status"], "success");
        assert_eq!(v["dryRun"], true);
        assert_eq!(items_of(&v), &Vec::<Value>::new());
        let document = |id: &str, key: &str, children: Value| {
            let mut row =
                json!({"id": id, "name": format!("{id} の名前"), "file": format!("docs/{id}.md")});
            if !key.is_empty() {
                row[key] = children;
            }
            row
        };
        let risk = |id| document(id, "", Value::Null);
        let condition = |id, risks| document(id, "risks", risks);
        let case = |id, conditions| document(id, "test_conditions", conditions);
        let mut unlisted = case(
            "CASE-3",
            json!([condition("TC-1", json!([risk("RISK-1")]))]),
        );
        unlisted["resource"] = json!("d");
        let conditions = json!([
            condition("TC-1", json!([risk("RISK-1"), risk("RISK-2")])),
            condition("TC-2", json!([])),
        ]);
        assert_eq!(
            v["results"][0]["result"]["info"],
            json!({
                "assets": [
                    {"resource": "a", "kind": "charter", "tests": ["y", "x"], "test_cases": [case("CASE-1", conditions)]},
                    {"resource": "b", "kind": "charter", "tests": [""], "test_cases": []},
                ],
                "excluded_assets": [
                    {"resource": "c", "reason": "理由", "test_cases": [case("CASE-2", json!([]))]},
                ],
                "test_cases_without_asset": [unlisted],
            })
        );
    }

    #[test]
    fn matrix_text_indents_linked_documents_and_omits_empty_sections() {
        let empty = MatrixInfo {
            assets: Vec::new(),
            excluded_assets: Vec::new(),
            test_cases_without_asset: Vec::new(),
        };

        let report = matrix_report(&run("matrix"), &matrix_info());
        let without_rows = matrix_report(&run("matrix"), &empty);

        assert_eq!(
            report.to_text(),
            "## assets\n\
             a\tcharter\t2\n\
             \tCASE-1\tCASE-1 の名前\n\
             \t\tTC-1\tTC-1 の名前\n\
             \t\t\tRISK-1\tRISK-1 の名前\n\
             \t\t\tRISK-2\tRISK-2 の名前\n\
             \t\tTC-2\tTC-2 の名前\n\
             b\tcharter\t1\n\
             ## excluded_assets\n\
             c\t理由\n\
             \tCASE-2\tCASE-2 の名前\n\
             ## test_cases_without_asset\n\
             CASE-3\tCASE-3 の名前\td\n\
             \tTC-1\tTC-1 の名前\n\
             \t\tRISK-1\tRISK-1 の名前\n"
        );
        assert_eq!(without_rows.to_text(), "## assets\n");
        assert_eq!(
            json(&without_rows)["results"][0]["result"]["info"],
            json!({"assets": [], "excluded_assets": [], "test_cases_without_asset": []})
        );
    }

    #[test]
    fn kind_is_contract_name_and_code_prefix_follows_strength() {
        assert_eq!(kind_of("broken_reference"), "broken_reference");
        assert_eq!(
            code_of("broken_reference", Strength::Failure),
            "E_MITODOKE_BROKEN_REFERENCE"
        );
        assert_eq!(
            code_of("broken_reference", Strength::Report),
            "W_MITODOKE_BROKEN_REFERENCE"
        );
    }

    #[test]
    fn common_codes_are_outturn_codes_starting_with_e() {
        let codes: Vec<_> = [
            CommonCode::Input,
            CommonCode::NotFound,
            CommonCode::Io,
            CommonCode::Permission,
            CommonCode::Precondition,
            CommonCode::Internal,
        ]
        .into_iter()
        .map(CommonCode::as_str)
        .collect();

        assert_eq!(
            codes,
            [
                "E_INPUT",
                "E_NOTFOUND",
                "E_IO",
                "E_PERMISSION",
                "E_PRECONDITION",
                "E_INTERNAL"
            ]
        );
        assert!(codes.iter().all(|c| c.starts_with("E_")));
    }

    #[test]
    fn failure_finding_makes_failed_item_with_error() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "no upstream")],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["kind"], "orphan_item");
        assert_eq!(got["status"], "failed");
        assert_eq!(got["error"]["code"], "E_MITODOKE_ORPHAN_ITEM");
        assert_eq!(got["error"]["message"], "no upstream");
        assert!(got.get("warnings").is_none());
    }

    #[test]
    fn report_only_findings_make_success_item_with_warnings() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Report, "no upstream")],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["kind"], "orphan_item");
        assert_eq!(got["status"], "success");
        assert!(got.get("error").is_none());
        assert_eq!(got["warnings"][0]["code"], "W_MITODOKE_ORPHAN_ITEM");
        assert_eq!(got["warnings"][0]["message"], "no upstream");
    }

    #[test]
    fn failure_with_reports_keeps_both_placements() {
        let item = ResultItem::contract(
            "invalid_metadata",
            doc("REQ-001"),
            vec![
                finding(Strength::Report, "r"),
                finding(Strength::Failure, "f"),
            ],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["status"], "failed");
        assert_eq!(got["error"]["code"], "E_MITODOKE_INVALID_METADATA");
        assert_eq!(got["error"]["message"], "f");
        assert_eq!(got["warnings"][0]["code"], "W_MITODOKE_INVALID_METADATA");
        assert_eq!(got["warnings"][0]["message"], "r");
    }

    #[test]
    fn same_contract_keeps_kind_when_only_strength_changes() {
        let failure = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "x")],
        )
        .unwrap();
        let report = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Report, "x")],
        )
        .unwrap();

        let (failure, report) = (item_json(&failure), item_json(&report));

        assert_eq!(failure["kind"], report["kind"]);
        assert_eq!(failure["error"]["code"], "E_MITODOKE_ORPHAN_ITEM");
        assert_eq!(report["warnings"][0]["code"], "W_MITODOKE_ORPHAN_ITEM");
    }

    #[test]
    fn pair_without_findings_is_not_an_item() {
        assert!(ResultItem::contract("orphan_item", doc("REQ-001"), vec![]).is_none());
    }

    #[test]
    fn extra_failures_go_to_error_detail_additional() {
        let item = ResultItem::contract(
            "invalid_metadata",
            doc("REQ-001"),
            vec![
                finding(Strength::Failure, "f1"),
                finding(Strength::Failure, "f2"),
                finding(Strength::Failure, "f3"),
            ],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["error"]["message"], "f1");
        assert_eq!(
            got["error"]["detail"]["additional"],
            serde_json::json!(["f2", "f3"])
        );
    }

    #[test]
    fn single_failure_has_no_error_detail() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "x")],
        )
        .unwrap();

        assert!(item_json(&item)["error"].get("detail").is_none());
    }

    #[test]
    fn document_item_label_is_name_and_info_file_is_relative_path() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "x")],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["label"], "REQ-001 の名前");
        assert_eq!(got["info"]["file"], "docs/REQ-001.md");
    }

    #[test]
    fn file_item_has_file_kind_and_path_label_without_info() {
        let item = ResultItem::file(PathBuf::from("docs/req/a.md"), Change::Add);

        let got = item_json(&item);

        assert_eq!(got["kind"], "file");
        assert_eq!(got["label"], "docs/req/a.md");
        assert_eq!(got["status"], "success");
        assert!(got.get("info").is_none());
    }

    #[test]
    fn value_item_label_is_value() {
        let item = ResultItem::contract(
            "uncovered_characteristic",
            Target::Value {
                value: "security".to_string(),
            },
            vec![finding(Strength::Report, "x")],
        )
        .unwrap();

        let got = item_json(&item);

        assert_eq!(got["label"], "security");
        assert!(got.get("info").is_none());
    }

    fn run(command: &str) -> Run {
        Run {
            command: command.to_string(),
            started_at: "2026-12-14T13:00:00+09:00".to_string(),
            finished_at: "2026-12-14T13:00:01+09:00".to_string(),
            working_directory: PathBuf::from("/home/alice/project"),
            info: RunInfo {
                config_file: Some(PathBuf::from("/home/alice/project/mitodoke.yaml")),
                ..RunInfo::default()
            },
        }
    }

    fn json(report: &Report) -> Value {
        serde_json::from_str(&report.to_json()).unwrap()
    }

    fn items_of(v: &Value) -> &Vec<Value> {
        v["results"][0]["result"]["items"].as_array().unwrap()
    }

    fn input_error() -> RunError {
        RunError {
            code: CommonCode::Input,
            message: "unexpected argument '--nope' found".to_string(),
            detail: vec![("argument".to_string(), "--nope".to_string())],
        }
    }

    fn assert_single_documents_result(v: &Value) {
        let results = v["results"].as_array().unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0]["subject"]["name"], "documents");
        assert!(v.get("errors").is_none());
    }

    #[test]
    fn writes_rule_lists_written_files_as_changes() {
        let items = vec![
            ResultItem::file(PathBuf::from("docs/req/a.md"), Change::Add),
            ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify),
        ];

        let report = report(&run("new"), CommandKind::Writes, items, None);

        let v = json(&report);
        assert_single_documents_result(&v);
        assert_eq!(v["dryRun"], false);
        let result = &v["results"][0]["result"];
        assert_eq!(result["items"][0]["kind"], "file");
        assert_eq!(result["changes"][0]["kind"], "add");
        assert_eq!(result["changes"][0]["itemId"], result["items"][0]["id"]);
        assert_eq!(result["changes"][1]["kind"], "modify");
        assert_eq!(result["changes"][1]["itemId"], result["items"][1]["id"]);
        assert_eq!(report.exit_code(), 0);
    }

    #[test]
    fn writes_checked_rule_is_dry_run_with_changes_and_failed_items() {
        let mut item = ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify);
        item.findings
            .push(finding(Strength::Failure, "docs/index.md is out of date"));

        let report = report(&run("index"), CommandKind::WritesChecked, vec![item], None);

        let v = json(&report);
        assert_single_documents_result(&v);
        assert_eq!(v["dryRun"], true);
        assert_eq!(items_of(&v)[0]["status"], "failed");
        assert_eq!(v["results"][0]["result"]["changes"][0]["kind"], "modify");
        assert_eq!(report.exit_code(), 1);
    }

    #[test]
    fn read_only_rule_is_dry_run_without_changes() {
        let item = ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify);

        let report = report(&run("check"), CommandKind::ReadOnly, vec![item], None);

        let v = json(&report);
        assert_single_documents_result(&v);
        assert_eq!(v["dryRun"], true);
        assert!(v["results"][0]["result"].get("changes").is_none());
    }

    #[test]
    fn exit_code_2_rule_empties_results_and_puts_errors_at_top_level() {
        let report = error_report(
            &run("check"),
            Some(CommandKind::ReadOnly),
            vec![input_error()],
        );

        let v = json(&report);
        assert_eq!(report.exit_code(), 2);
        assert_eq!(v["status"], "error");
        assert_eq!(v["results"], serde_json::json!([]));
        assert_eq!(v["errors"][0]["code"], "E_INPUT");
        assert_eq!(
            v["errors"][0]["message"],
            "unexpected argument '--nope' found"
        );
        assert_eq!(v["errors"][0]["detail"]["argument"], "--nope");
        assert_eq!(v["info"]["configFile"], "/home/alice/project/mitodoke.yaml");
    }

    #[test]
    fn error_without_detail_has_no_detail() {
        let error = RunError {
            detail: Vec::new(),
            ..input_error()
        };

        let v = json(&error_report(&run("check"), None, vec![error]));

        assert!(v["errors"][0].get("detail").is_none());
    }

    #[test]
    fn exit_code_2_command_and_dry_run_follow_known_command_kind() {
        let cases = [
            (UNKNOWN_COMMAND, None, true),
            ("new", Some(CommandKind::Writes), false),
            ("index", Some(CommandKind::WritesChecked), true),
            ("check", Some(CommandKind::ReadOnly), true),
        ];

        for (command, kind, dry_run) in cases {
            let v = json(&error_report(&run(command), kind, vec![input_error()]));

            assert_eq!(v["command"], command);
            assert_eq!(v["dryRun"], dry_run, "{command}");
        }
    }

    #[test]
    fn envelope_carries_run_fields() {
        let v = json(&report(&run("check"), CommandKind::ReadOnly, vec![], None));

        assert_eq!(v["specVersion"], 1);
        assert_eq!(v["tool"]["name"], "mitodoke");
        assert_eq!(v["command"], "check");
        assert_eq!(v["startedAt"], "2026-12-14T13:00:00+09:00");
        assert_eq!(v["finishedAt"], "2026-12-14T13:00:01+09:00");
        assert_eq!(v["workingDirectory"], "/home/alice/project");
        assert_eq!(v["results"][0]["startedAt"], "2026-12-14T13:00:00+09:00");
    }

    #[test]
    fn result_info_is_passed_through() {
        let info = Map::from_iter([(
            "generated_update_check_skipped".to_string(),
            Value::Bool(true),
        )]);

        let v = json(&report(
            &run("check"),
            CommandKind::ReadOnly,
            vec![],
            Some(info),
        ));

        assert_eq!(
            v["results"][0]["result"]["info"]["generated_update_check_skipped"],
            true
        );
    }

    #[test]
    fn item_id_is_derived_from_kind_and_key() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "x")],
        );

        let v = json(&report(
            &run("check"),
            CommandKind::ReadOnly,
            item.into_iter().collect(),
            None,
        ));

        let id = derive_id(&Identity {
            kind: "orphan_item".to_string(),
            key: Key::String("REQ-001".to_string()),
        })
        .unwrap();
        assert_eq!(items_of(&v)[0]["id"], id.as_str());
    }

    #[test]
    fn failure_findings_make_exit_code_1_and_status_error() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Failure, "x")],
        );

        let report = report(
            &run("check"),
            CommandKind::ReadOnly,
            item.into_iter().collect(),
            None,
        );

        let v = json(&report);
        assert_eq!(report.exit_code(), 1);
        assert_eq!(v["status"], "error");
        assert_eq!(v["results"][0]["status"], "error");
        assert!(!report.to_json().contains("E_PRECONDITION"));
    }

    #[test]
    fn report_only_findings_make_exit_code_0_and_status_success() {
        let item = ResultItem::contract(
            "orphan_item",
            doc("REQ-001"),
            vec![finding(Strength::Report, "x")],
        );

        let report = report(
            &run("check"),
            CommandKind::ReadOnly,
            item.into_iter().collect(),
            None,
        );

        let v = json(&report);
        assert_eq!(report.exit_code(), 0);
        assert_eq!(v["status"], "success");
        assert_eq!(v["results"][0]["status"], "success");
    }

    #[test]
    fn no_items_make_exit_code_0() {
        let report = report(&run("check"), CommandKind::ReadOnly, vec![], None);

        assert_eq!(report.exit_code(), 0);
        assert_eq!(json(&report)["status"], "success");
    }

    #[test]
    fn same_kind_and_key_merge_into_one_item() {
        let items = vec![
            ResultItem::contract(
                "invalid_metadata",
                doc("REQ-001"),
                vec![finding(Strength::Report, "a")],
            )
            .unwrap(),
            ResultItem::contract(
                "invalid_metadata",
                doc("REQ-002"),
                vec![finding(Strength::Report, "b")],
            )
            .unwrap(),
            ResultItem::contract(
                "invalid_metadata",
                doc("REQ-001"),
                vec![
                    finding(Strength::Failure, "c"),
                    finding(Strength::Failure, "d"),
                ],
            )
            .unwrap(),
        ];

        let v = json(&report(&run("check"), CommandKind::ReadOnly, items, None));

        let got = items_of(&v);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0]["label"], "REQ-001 の名前");
        assert_eq!(got[0]["status"], "failed");
        assert_eq!(got[0]["error"]["message"], "c");
        assert_eq!(
            got[0]["error"]["detail"]["additional"],
            serde_json::json!(["d"])
        );
        assert_eq!(got[0]["warnings"][0]["message"], "a");
        assert_eq!(got[1]["label"], "REQ-002 の名前");
    }

    #[test]
    fn merged_item_keeps_change_of_later_item() {
        let unchanged = ResultItem {
            kind: FILE_KIND.to_string(),
            target: Target::File {
                path: PathBuf::from("docs/index.md"),
            },
            findings: vec![finding(Strength::Failure, "docs/index.md is out of date")],
            change: None,
            upstreams: Vec::new(),
        };
        let changed = ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify);

        let v = json(&report(
            &run("index"),
            CommandKind::WritesChecked,
            vec![unchanged, changed],
            None,
        ));

        let result = &v["results"][0]["result"];
        assert_eq!(items_of(&v).len(), 1);
        assert_eq!(result["changes"][0]["kind"], "modify");
        assert_eq!(result["changes"][0]["itemId"], result["items"][0]["id"]);
    }

    #[test]
    fn same_key_with_different_kinds_stay_separate() {
        let items = vec![
            ResultItem::contract(
                "orphan_item",
                doc("REQ-001"),
                vec![finding(Strength::Report, "a")],
            )
            .unwrap(),
            ResultItem::contract(
                "broken_reference",
                doc("REQ-001"),
                vec![finding(Strength::Report, "b")],
            )
            .unwrap(),
        ];

        let v = json(&report(&run("check"), CommandKind::ReadOnly, items, None));

        assert_eq!(items_of(&v).len(), 2);
    }

    #[test]
    fn items_keep_given_order() {
        let items = ["REQ-003", "REQ-001", "REQ-002"]
            .into_iter()
            .filter_map(|id| {
                ResultItem::contract("orphan_item", doc(id), vec![finding(Strength::Report, "x")])
            })
            .collect();

        let v = json(&report(&run("check"), CommandKind::ReadOnly, items, None));

        let labels: Vec<_> = items_of(&v).iter().map(|i| i["label"].clone()).collect();
        assert_eq!(
            labels,
            ["REQ-003 の名前", "REQ-001 の名前", "REQ-002 の名前"]
        );
    }

    #[test]
    fn top_level_info_has_only_valued_keys_in_camel_case() {
        let mut r = run("new");
        r.info.human_id = Some("human:alice".to_string());

        let v = json(&report(&r, CommandKind::Writes, vec![], None));

        let keys: Vec<_> = v["info"].as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["configFile", "humanId"]);
        assert_eq!(v["info"]["configFile"], "/home/alice/project/mitodoke.yaml");

        r.info.generated_by_env = Some("claude-code/x".to_string());
        let v = json(&report(&r, CommandKind::Writes, vec![], None));
        let keys: Vec<_> = v["info"].as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["configFile", "generatedByEnv", "humanId"]);
    }

    #[test]
    fn info_is_omitted_without_any_value() {
        let mut r = run("check");
        r.info = RunInfo::default();

        let v = json(&report(&r, CommandKind::ReadOnly, vec![], None));

        assert!(v.get("info").is_none());
    }

    #[test]
    fn interrupted_report_has_one_own_error_and_no_results() {
        let report = interrupted_report(&run("verify"), "x");

        let v = json(&report);
        assert_eq!(report.exit_code(), 130);
        assert_eq!(report.to_text(), "");
        assert_eq!(v["command"], "verify");
        assert_eq!(v["status"], "error");
        assert_eq!(v["dryRun"], false);
        assert_eq!(v["results"], json!([]));
        let error = json!({"code": "E_MITODOKE_INTERRUPTED", "message": "x"});
        assert_eq!(v["errors"], json!([error]));
    }

    #[test]
    fn error_report_without_read_config_file_has_no_config_file() {
        let mut r = run(UNKNOWN_COMMAND);
        r.info = RunInfo::default();

        let v = json(&error_report(&r, None, vec![input_error()]));

        assert!(v.get("info").is_none());
        assert!(!v.to_string().contains("configFile"));
    }
    #[test]
    fn text_groups_items_by_kind_in_first_appearance_order() {
        let items = vec![
            ResultItem::contract(
                "orphan_item",
                doc("REQ-001"),
                vec![finding(Strength::Report, "item has no upstream")],
            )
            .unwrap(),
            ResultItem::contract(
                "broken_reference",
                doc("REQ-002"),
                vec![finding(
                    Strength::Failure,
                    "relation target not found: REQ-999",
                )],
            )
            .unwrap(),
            ResultItem::contract(
                "orphan_item",
                doc("REQ-003"),
                vec![finding(Strength::Failure, "item has no upstream")],
            )
            .unwrap(),
        ];

        let text = report(&run("check"), CommandKind::ReadOnly, items, None).to_text();

        assert_eq!(
            text,
            "## orphan_item\n\
             REQ-001\tREQ-001 の名前\tdocs/REQ-001.md\tW_MITODOKE_ORPHAN_ITEM\titem has no upstream\n\
             REQ-003\tREQ-003 の名前\tdocs/REQ-003.md\tE_MITODOKE_ORPHAN_ITEM\titem has no upstream\n\
             ## broken_reference\n\
             REQ-002\tREQ-002 の名前\tdocs/REQ-002.md\tE_MITODOKE_BROKEN_REFERENCE\trelation target not found: REQ-999\n"
        );
    }

    #[test]
    fn text_writes_one_line_per_finding() {
        let item = ResultItem::contract(
            "invalid_metadata",
            doc("REQ-001"),
            vec![
                finding(Strength::Report, "r1"),
                finding(Strength::Failure, "f1"),
                finding(Strength::Report, "r2"),
                finding(Strength::Failure, "f2"),
            ],
        );

        let text = report(
            &run("check"),
            CommandKind::ReadOnly,
            item.into_iter().collect(),
            None,
        )
        .to_text();

        let head = "REQ-001\tREQ-001 の名前\tdocs/REQ-001.md";
        assert_eq!(
            text,
            format!(
                "## invalid_metadata\n\
                 {head}\tE_MITODOKE_INVALID_METADATA\tf1\n\
                 {head}\tE_MITODOKE_INVALID_METADATA\tf2\n\
                 {head}\tW_MITODOKE_INVALID_METADATA\tr1\n\
                 {head}\tW_MITODOKE_INVALID_METADATA\tr2\n"
            )
        );
    }

    #[test]
    fn text_lists_changes_after_items() {
        let items = vec![
            ResultItem::file(PathBuf::from("docs/req/a.md"), Change::Add),
            ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify),
        ];

        let text = report(&run("new"), CommandKind::Writes, items, None).to_text();

        assert_eq!(
            text,
            "## file\n\
             docs/req/a.md\tdocs/req/a.md\t\n\
             docs/index.md\tdocs/index.md\t\n\
             ## changes\n\
             add\tdocs/req/a.md\n\
             modify\tdocs/index.md\n"
        );
    }

    #[test]
    fn text_of_writes_checked_lists_changes() {
        let mut item = ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify);
        item.findings
            .push(finding(Strength::Failure, "docs/index.md is out of date"));

        let text = report(&run("index"), CommandKind::WritesChecked, vec![item], None).to_text();

        assert_eq!(
            text,
            "## file\n\
             docs/index.md\tdocs/index.md\t\tE_MITODOKE_FILE\tdocs/index.md is out of date\n\
             ## changes\n\
             modify\tdocs/index.md\n"
        );
    }

    #[test]
    fn text_of_read_only_has_no_changes() {
        let item = ResultItem::file(PathBuf::from("docs/index.md"), Change::Modify);

        let text = report(&run("check"), CommandKind::ReadOnly, vec![item], None).to_text();

        assert_eq!(text, "## file\ndocs/index.md\tdocs/index.md\t\n");
    }

    #[test]
    fn text_without_items_or_changes_is_no_findings() {
        let info = Map::from_iter([("skipped".to_string(), Value::Bool(true))]);

        let text = report(&run("check"), CommandKind::ReadOnly, vec![], Some(info)).to_text();

        assert_eq!(text, "No findings.\n");
    }

    #[test]
    fn text_of_error_report_is_empty() {
        let report = error_report(&run("check"), None, vec![input_error()]);

        assert_eq!(report.to_text(), "");
    }

    #[test]
    fn diagnostic_text_writes_one_line_per_error() {
        let errors = vec![
            input_error(),
            RunError {
                code: CommonCode::NotFound,
                message: "config file not found: /home/alice/project/mitodoke.yaml".to_string(),
                detail: Vec::new(),
            },
        ];

        assert_eq!(
            diagnostic_text(&errors),
            "error: unexpected argument '--nope' found\n\
             error: config file not found: /home/alice/project/mitodoke.yaml\n"
        );
    }

    #[test]
    fn check_report_appends_info_and_reports_do_not_fail() {
        let items = vec![ResultItem::leftover_file(
            PathBuf::from("docs/index.md"),
            Strength::Report,
        )];
        let info = CheckInfo {
            contracts_not_run: vec!["broken_reference", "orphan_item"],
            generated_update_check_skipped: true,
        };

        let report = check_report(&run("check"), items, &info);

        assert_eq!(report.exit_code(), 0);
        assert_eq!(
            json(&report)["results"][0]["result"]["info"],
            json!({
                "contracts_not_run": ["broken_reference", "orphan_item"],
                "generated_update_check_skipped": true,
            })
        );
        assert!(report.to_text().ends_with(
            "\ncontracts_not_run: broken_reference, orphan_item\ngenerated_update_check_skipped: true\n"
        ));
    }

    #[test]
    fn check_report_omits_contracts_not_run_when_every_contract_ran() {
        let info = CheckInfo {
            contracts_not_run: Vec::new(),
            generated_update_check_skipped: true,
        };

        let report = check_report(&run("check"), Vec::new(), &info);

        assert_eq!(
            json(&report)["results"][0]["result"]["info"],
            json!({"generated_update_check_skipped": true})
        );
        assert_eq!(
            report.to_text(),
            "No findings.\ngenerated_update_check_skipped: true\n"
        );
    }

    #[test]
    fn check_report_omits_skipped_check_when_the_base_was_given() {
        for contracts_not_run in [vec![], vec!["stale_item", "generated_not_updated"]] {
            let info = CheckInfo {
                contracts_not_run,
                generated_update_check_skipped: false,
            };

            let report = check_report(&run("check"), Vec::new(), &info);

            let result = &json(&report)["results"][0]["result"];
            let (expected, line) = if info.contracts_not_run.is_empty() {
                (None, "")
            } else {
                let names = json!({"contracts_not_run": info.contracts_not_run});
                let line = "contracts_not_run: stale_item, generated_not_updated\n";
                (Some(names), line)
            };
            assert_eq!(result.get("info"), expected.as_ref());
            assert_eq!(report.to_text(), format!("No findings.\n{line}"));
        }
    }

    fn upstream(id: &str) -> Upstream {
        Upstream {
            id: id.to_string(),
            relation: "derives_from".to_string(),
            at: "2026-12-30T10:00:00Z".to_string(),
        }
    }

    /// 上流を 2 つ持つ item と、上流の無い item。
    fn stale_items(strength: Strength) -> Vec<ResultItem> {
        let item = |id, upstreams| {
            let findings = vec![finding(strength, "a")];
            let item = ResultItem::contract("stale_item", doc(id), findings).unwrap();
            ResultItem { upstreams, ..item }
        };
        vec![
            item("REQ-001", vec![upstream("UC-001"), upstream("UC-002")]),
            item("REQ-002", Vec::new()),
        ]
    }

    #[test]
    fn upstreams_are_in_item_info_with_either_strength() {
        for strength in [Strength::Failure, Strength::Report] {
            let items: Vec<_> = stale_items(strength).iter().map(item_json).collect();

            let row =
                |id| json!({"id": id, "relation": "derives_from", "at": "2026-12-30T10:00:00Z"});
            let upstreams = json!([row("UC-001"), row("UC-002")]);
            assert_eq!(items[0]["info"]["upstreams"], upstreams, "{strength:?}");
            assert!(items[0]["info"]["file"].is_string(), "{strength:?}");
            assert!(items[1]["info"].get("upstreams").is_none(), "{strength:?}");
        }
    }

    #[test]
    fn fresh_report_appends_skipped_check_after_items_and_their_upstreams() {
        let info = FreshInfo {
            generated_update_check_skipped: true,
        };

        let stale = fresh_report(&run("fresh"), stale_items(Strength::Failure), &info);
        let empty = fresh_report(&run("fresh"), Vec::new(), &info);

        assert_eq!((stale.exit_code(), empty.exit_code()), (1, 0));
        let v = json(&stale);
        assert_eq!(v["dryRun"], true);
        let result = &v["results"][0]["result"];
        assert_eq!(
            result["info"],
            json!({"generated_update_check_skipped": true})
        );
        assert!(result.get("changes").is_none(), "{v}");
        let text = stale.to_text();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 6, "{text}");
        assert_eq!(lines[0], "## stale_item");
        assert!(lines[1].starts_with("REQ-001\t"), "{text}");
        assert_eq!(lines[2], "\tUC-001\tderives_from\t2026-12-30T10:00:00Z");
        assert_eq!(lines[3], "\tUC-002\tderives_from\t2026-12-30T10:00:00Z");
        assert!(lines[4].starts_with("REQ-002\t"), "{text}");
        assert_eq!(lines[5], "generated_update_check_skipped: true");
        assert_eq!(
            empty.to_text(),
            "No findings.\ngenerated_update_check_skipped: true\n"
        );
    }

    #[test]
    fn fresh_report_omits_info_when_the_update_check_ran() {
        let info = FreshInfo {
            generated_update_check_skipped: false,
        };

        let report = fresh_report(&run("fresh"), Vec::new(), &info);

        let result = &json(&report)["results"][0]["result"];
        assert!(result.get("info").is_none(), "{result}");
        assert_eq!(report.to_text(), "No findings.\n");
    }

    #[test]
    fn leftover_file_is_failed_item_without_change() {
        let items = vec![
            ResultItem::outdated_file(
                PathBuf::from("docs/a/index.md"),
                Change::Modify,
                Strength::Failure,
            ),
            ResultItem::leftover_file(PathBuf::from("docs/b/index.md"), Strength::Failure),
        ];

        let report = report(&run("index"), CommandKind::WritesChecked, items, None);
        let v = json(&report);

        assert_eq!(report.exit_code(), 1);
        let items = items_of(&v);
        assert_eq!(items[1]["kind"], "outdated_file");
        assert_eq!(items[1]["label"], "docs/b/index.md");
        assert_eq!(items[1]["status"], "failed");
        assert_eq!(items[1]["error"]["code"], "E_MITODOKE_OUTDATED_FILE");
        assert_eq!(items[1]["error"]["message"], "is not a generated file");
        let changes = v["results"][0]["result"]["changes"].as_array().unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0]["itemId"], items[0]["id"]);
    }

    #[test]
    fn reported_file_differences_are_warnings_of_successful_items() {
        let items = vec![
            ResultItem::outdated_file(
                PathBuf::from("docs/a/index.md"),
                Change::Modify,
                Strength::Report,
            ),
            ResultItem::leftover_file(PathBuf::from("docs/b/index.md"), Strength::Report),
        ];

        let report = report(&run("check"), CommandKind::ReadOnly, items, None);
        let v = json(&report);

        assert_eq!(report.exit_code(), 0);
        let messages = [
            "differs from the generated content",
            "is not a generated file",
        ];
        assert_eq!(items_of(&v).len(), messages.len());
        for (item, message) in items_of(&v).iter().zip(messages) {
            assert_eq!(item["kind"], "outdated_file");
            assert_eq!(item["status"], "success");
            assert_eq!(item["warnings"][0]["code"], "W_MITODOKE_OUTDATED_FILE");
            assert_eq!(item["warnings"][0]["message"], message);
        }
    }

    #[test]
    fn outdated_file_is_failed_item_with_planned_change() {
        let items = vec![
            ResultItem::outdated_file(
                PathBuf::from("model.yaml"),
                Change::Modify,
                Strength::Failure,
            ),
            ResultItem::outdated_file(PathBuf::from("sara.toml"), Change::Add, Strength::Failure),
        ];

        let report = report(&run("model"), CommandKind::WritesChecked, items, None);
        let v = json(&report);

        assert_eq!(report.exit_code(), 1);
        let items = items_of(&v);
        assert_eq!(items[0]["kind"], "outdated_file");
        assert_eq!(items[0]["status"], "failed");
        assert_eq!(items[0]["error"]["code"], "E_MITODOKE_OUTDATED_FILE");
        assert_eq!(
            items[0]["error"]["message"],
            "differs from the generated content"
        );
        assert_eq!(items[1]["error"]["message"], "does not exist");
        assert_eq!(v["dryRun"], true);
        assert_eq!(v["results"][0]["result"]["changes"][1]["kind"], "add");
    }
}
