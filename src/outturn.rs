//! outturn のエンベロープを組み立て、mitodoke のコードと exit code を決める。
//! outturn の crate の型はこのモジュールの外へ出さない。

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// 書いたファイルを表す item の `kind`。
pub const FILE_KIND: &str = "file";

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

/// 結果の item 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultItem {
    pub kind: String,
    pub target: Target,
    pub findings: Vec<Finding>,
    pub change: Option<Change>,
}

impl ResultItem {
    /// 契約と対象の組の item を作る。指摘が 1 つも無ければ item にしないので `None` を返す。
    pub fn contract(contract: &str, target: Target, findings: Vec<Finding>) -> Option<Self> {
        (!findings.is_empty()).then(|| Self {
            kind: kind_of(contract),
            target,
            findings,
            change: None,
        })
    }

    /// 書いたファイル、または書くはずだったファイルの item を作る。パスは設定ファイルのあるディレクトリからの相対パス。
    pub fn file(path: PathBuf, change: Change) -> Self {
        Self {
            kind: FILE_KIND.to_string(),
            target: Target::File { path },
            findings: Vec::new(),
            change: Some(change),
        }
    }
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
        Target::Document { file, .. } => Some(Value::Object(Map::from_iter([(
            "file".to_string(),
            Value::String(path_string(file)),
        )]))),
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
}
