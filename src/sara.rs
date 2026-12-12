//! sara-core を呼ぶ唯一のモジュール。sara-core の型をこのモジュールの外へ出さず、mitodoke の型へ写して渡す。

use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use sara_core::error::SaraError;
use sara_core::graph::{
    KnowledgeGraph, KnowledgeGraphBuilder, TraversalOptions, TraversalResult, traverse_downstream,
    traverse_upstream,
};
use sara_core::model::{Item, ItemId};
use sara_core::repository::parse_repositories;
use sara_core::schema::{self, Schema};
use sara_core::service::check_items;

/// モデルの install の誤り。
#[derive(Debug)]
pub enum ModelError {
    /// モデルのファイルを読めない、またはモデルとして解釈できない。
    Unreadable { message: String },
    /// install に失敗した。同じプロセスでの 2 度目の install を含む。
    InstallFailed { message: String },
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { message } | Self::InstallFailed { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for ModelError {}

/// sara-core が item として返したファイル 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    pub id: String,
    pub type_id: String,
    pub name: String,
    pub description: Option<String>,
    /// 走査の根。
    pub root: PathBuf,
    /// 走査の根からの相対パス。
    pub path: PathBuf,
    pub status: Option<String>,
    /// relation の id と先の ID の組。
    pub relations: Vec<(String, String)>,
}

/// 読み飛ばしたファイル 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: String,
}

/// 走査の結果。検証に渡す sara-core の item はこのモジュールの中だけで持つ。
#[derive(Debug)]
pub struct Scan {
    pub docs: Vec<Doc>,
    pub skipped: Vec<Skipped>,
    items: Vec<Item>,
}

/// モデルを読んで install する。1 つのプロセスで 1 度だけ、走査より前に呼ぶ。
pub fn install_model(path: &Path) -> Result<(), ModelError> {
    let model = Schema::from_path(path).map_err(|e| ModelError::Unreadable {
        message: e.to_string(),
    })?;
    schema::install(model).map_err(|_| ModelError::InstallFailed {
        message: format!("{}: the model is already installed", path.display()),
    })
}

/// 走査の根の列を走査する。存在しない根と読めないファイルは読み飛ばしとして返す。
pub fn scan(roots: &[PathBuf]) -> Scan {
    let result = parse_repositories(roots);
    Scan {
        docs: result.items.iter().map(doc_of).collect(),
        skipped: result
            .warnings
            .into_iter()
            .map(|w| Skipped {
                path: w.path,
                reason: w.reason,
            })
            .collect(),
        items: result.items,
    }
}

fn doc_of(item: &Item) -> Doc {
    let status = item
        .attributes
        .get("status")
        .and_then(|v| v.as_enum().or_else(|| v.as_text()))
        .cloned();
    Doc {
        id: item.id.as_str().to_string(),
        type_id: item.item_type.as_str().to_string(),
        name: item.name.clone(),
        description: item.description.clone(),
        root: item.source.repository.clone(),
        path: item.source.file_path.clone(),
        status,
        relations: item
            .relationships
            .iter()
            .map(|r| {
                (
                    r.relationship_type.as_str().to_string(),
                    r.to.as_str().to_string(),
                )
            })
            .collect(),
    }
}

/// 検証の指摘の種類。sara-core の検証の 8 つの種類と 1 対 1 に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaraKind {
    DuplicateIdentifier,
    InvalidMetadata,
    BrokenReference,
    CircularReference,
    InvalidRelationship,
    RedundantRelationship,
    OrphanItem,
    InvalidId,
}

impl SaraKind {
    /// 指摘の種類の契約名を返す。
    pub fn contract_name(self) -> &'static str {
        match self {
            Self::DuplicateIdentifier => "duplicate_identifier",
            Self::InvalidMetadata => "invalid_metadata",
            Self::BrokenReference => "broken_reference",
            Self::CircularReference => "circular_reference",
            Self::InvalidRelationship => "invalid_relationship",
            Self::RedundantRelationship => "redundant_relationship",
            Self::OrphanItem => "orphan_item",
            Self::InvalidId => "invalid_id",
        }
    }
}

/// 検証の指摘 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: SaraKind,
    pub message: String,
    /// 指摘に関わる item の ID。
    pub ids: Vec<String>,
    /// 指摘のファイル。分からないときは `None`。
    pub file: Option<PathBuf>,
}

/// ドキュメントグラフ。mitodoke の ID で受けて mitodoke の型で返す。
pub struct DocGraph {
    graph: KnowledgeGraph,
}

impl fmt::Debug for DocGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocGraph")
            .field("items", &self.graph.item_count())
            .finish()
    }
}

impl DocGraph {
    /// 起点から upstream へ届いた item の ID を返す。起点が無ければ `None`。
    pub fn upstream(&self, id: &str, max_depth: Option<usize>) -> Option<Vec<String>> {
        let start = ItemId::new_unchecked(id);
        reached(traverse_upstream(
            &self.graph,
            &start,
            &traversal_options(max_depth),
        ))
    }

    /// 起点から downstream へ届いた item の ID を返す。起点が無ければ `None`。
    pub fn downstream(&self, id: &str, max_depth: Option<usize>) -> Option<Vec<String>> {
        let start = ItemId::new_unchecked(id);
        reached(traverse_downstream(
            &self.graph,
            &start,
            &traversal_options(max_depth),
        ))
    }
}

fn traversal_options(max_depth: Option<usize>) -> TraversalOptions {
    match max_depth {
        Some(depth) => TraversalOptions::new().with_max_depth(depth),
        None => TraversalOptions::new(),
    }
}

/// 起点を除き、複数の経路で届いた ID を 1 度だけ返す。
fn reached(result: Option<TraversalResult>) -> Option<Vec<String>> {
    let mut seen = HashSet::new();
    let ids = result?
        .items
        .into_iter()
        .filter(|node| node.depth > 0)
        .map(|node| node.item_id.as_str().to_string())
        .filter(|id| seen.insert(id.clone()))
        .collect();
    Some(ids)
}

/// 検証の結果。検証の前段で止まったときはグラフを持たない。
#[derive(Debug)]
pub struct CheckReport {
    pub findings: Vec<Finding>,
    pub graph: Option<DocGraph>,
}

/// sara-core が返した誤り。誤りの種類の名前とメッセージを持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaraFailure {
    pub kind: String,
    pub message: String,
}

impl fmt::Display for SaraFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for SaraFailure {}

/// 走査の結果を、strict を無効にして検証する。
pub fn check(scan: &Scan) -> Result<CheckReport, SaraFailure> {
    let outcome = check_items(scan.items.clone(), false).map_err(|e| failure_of(&e))?;
    let findings = outcome
        .report
        .issues
        .iter()
        .map(|issue| finding_of(&issue.error, scan))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CheckReport {
        findings,
        graph: outcome.graph.map(|graph| DocGraph { graph }),
    })
}

/// 走査の結果から、検証せずにグラフを組み立てる。
pub fn build_graph(scan: &Scan) -> Result<DocGraph, SaraFailure> {
    KnowledgeGraphBuilder::new()
        .add_items(scan.items.clone())
        .build()
        .map(|graph| DocGraph { graph })
        .map_err(|e| failure_of(&e))
}

fn failure_of(error: &SaraError) -> SaraFailure {
    SaraFailure {
        kind: error.kind().to_string(),
        message: error.to_string(),
    }
}

/// 検証の 8 つの種類を指摘へ写し、ほかの種類は内部の誤りとして返す。
/// sara-core に種類が増えたらコンパイルの誤りで気づけるよう、wildcard の腕を書かない。
fn finding_of(error: &SaraError, scan: &Scan) -> Result<Finding, SaraFailure> {
    let pair = |a: &ItemId, b: &ItemId| vec![a.as_str().to_string(), b.as_str().to_string()];
    let (kind, ids) = match error {
        SaraError::DuplicateIdentifier { id } => {
            (SaraKind::DuplicateIdentifier, vec![id.to_string()])
        }
        SaraError::InvalidMetadata { file, .. } => {
            return Ok(metadata_finding(error, file, scan));
        }
        SaraError::BrokenReference { from, to } => (SaraKind::BrokenReference, pair(from, to)),
        SaraError::CircularReference { .. } => (SaraKind::CircularReference, Vec::new()),
        SaraError::InvalidRelationship { from_id, to_id, .. } => {
            (SaraKind::InvalidRelationship, pair(from_id, to_id))
        }
        SaraError::RedundantRelationship { from_id, to_id } => {
            (SaraKind::RedundantRelationship, pair(from_id, to_id))
        }
        SaraError::OrphanItem { id, .. } => (SaraKind::OrphanItem, vec![id.to_string()]),
        SaraError::InvalidId { id, .. } => (SaraKind::InvalidId, vec![id.clone()]),
        SaraError::InvalidFrontmatter { .. }
        | SaraError::MissingFrontmatter { .. }
        | SaraError::InvalidYaml { .. }
        | SaraError::MissingField { .. }
        | SaraError::ConfigRead { .. }
        | SaraError::InvalidConfig { .. }
        | SaraError::ItemNotFound { .. }
        | SaraError::Git(_)
        | SaraError::NonInteractiveTerminal
        | SaraError::EditFailed(_)
        | SaraError::Io(_)
        | SaraError::Gix(_) => return Err(failure_of(error)),
    };
    let file = ids.first().and_then(|id| file_of_id(scan, id));
    Ok(Finding {
        kind,
        message: error.to_string(),
        ids,
        file,
    })
}

/// `InvalidMetadata` は走査の根からの相対パスを持つので、1 つの文書に絞れたときだけ ID とファイルを添える。
fn metadata_finding(error: &SaraError, file: &str, scan: &Scan) -> Finding {
    let (ids, path) = match unique_doc(scan.docs.iter().filter(|d| d.path == Path::new(file))) {
        Some(doc) => (vec![doc.id.clone()], doc.root.join(&doc.path)),
        None => (Vec::new(), PathBuf::from(file)),
    };
    Finding {
        kind: SaraKind::InvalidMetadata,
        message: error.to_string(),
        ids,
        file: Some(path),
    }
}

/// 文書がちょうど 1 つのときだけ、その文書を返す。
fn unique_doc<'a>(mut docs: impl Iterator<Item = &'a Doc>) -> Option<&'a Doc> {
    let first = docs.next()?;
    docs.next().is_none().then_some(first)
}

/// ID を持つ文書が 1 つだけのとき、そのファイルを返す。
fn file_of_id(scan: &Scan, id: &str) -> Option<PathBuf> {
    unique_doc(scan.docs.iter().filter(|d| d.id == id)).map(|doc| doc.root.join(&doc.path))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::testutil::install_test_model;

    const REQ_001: &str =
        "---\nid: \"REQ-001\"\ntype: requirement\nname: \"要件\"\nstatus: stable\n---\n# 要件\n";
    const DSG_001: &str = "---\nid: \"DSG-001\"\ntype: design\nname: \"設計\"\nsatisfies:\n  - \"REQ-001\"\n---\n# 設計\n";

    fn write_files(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in files {
            fs::write(dir.path().join(name), content).unwrap();
        }
        dir
    }

    fn scan_dir(dir: &tempfile::TempDir) -> Scan {
        install_test_model();
        scan(&[dir.path().to_path_buf()])
    }

    #[test]
    fn second_install_model_returns_error() {
        let path = install_test_model();

        let result = install_model(path);

        assert!(
            matches!(result, Err(ModelError::InstallFailed { .. })),
            "{result:?}"
        );
    }

    #[test]
    fn install_model_reports_unreadable_model() {
        let dir = tempfile::tempdir().unwrap();

        let result = install_model(&dir.path().join("missing.yaml"));

        assert!(
            matches!(result, Err(ModelError::Unreadable { .. })),
            "{result:?}"
        );
    }

    #[test]
    fn scan_maps_items_to_docs() {
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", DSG_001)]);

        let mut docs = scan_dir(&dir).docs;
        docs.sort_by(|a, b| a.id.cmp(&b.id));

        let ids: Vec<_> = docs.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["DSG-001", "REQ-001"]);
        let (dsg, req) = (&docs[0], &docs[1]);
        assert_eq!(req.type_id, "requirement");
        assert_eq!(req.name, "要件");
        assert_eq!(req.status.as_deref(), Some("stable"));
        assert_eq!(req.root, dir.path());
        assert_eq!(req.path, Path::new("req.md"));
        assert_eq!(
            dsg.relations,
            [("satisfies".to_string(), "REQ-001".to_string())]
        );
    }

    #[test]
    fn scan_reports_missing_root_as_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        install_test_model();

        let result = scan(std::slice::from_ref(&missing));

        assert!(result.docs.is_empty());
        let paths: Vec<_> = result.skipped.iter().map(|s| s.path.clone()).collect();
        assert_eq!(paths, [missing]);
    }

    #[test]
    fn scan_skips_unreadable_files_and_ignores_files_without_frontmatter() {
        let dir = write_files(&[
            ("req.md", REQ_001),
            (
                "unknown-type.md",
                "---\nid: \"REQ-002\"\ntype: nosuch\nname: \"型が不明\"\n---\n",
            ),
            (
                "bad-enum.md",
                "---\nid: \"REQ-003\"\ntype: requirement\nname: \"範囲外\"\nstatus: bogus\n---\n",
            ),
            ("no-frontmatter.md", "# frontmatter の無い文書\n"),
        ]);

        let result = scan_dir(&dir);

        let ids: Vec<_> = result.docs.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["REQ-001"]);
        let mut skipped: Vec<_> = result
            .skipped
            .iter()
            .map(|s| s.path.file_name().unwrap().to_str().unwrap())
            .collect();
        skipped.sort_unstable();
        assert_eq!(skipped, ["bad-enum.md", "unknown-type.md"]);
    }

    fn findings_of(report: &CheckReport, kind: SaraKind) -> Vec<&Finding> {
        report.findings.iter().filter(|f| f.kind == kind).collect()
    }

    #[test]
    fn check_reports_broken_reference() {
        let dsg = DSG_001.replace("REQ-001", "REQ-999");
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", &dsg)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let broken = findings_of(&report, SaraKind::BrokenReference);
        assert_eq!(broken.len(), 1, "{report:?}");
        assert_eq!(broken[0].ids, ["DSG-001", "REQ-999"]);
        assert_eq!(broken[0].file, Some(dir.path().join("dsg.md")));
        assert!(report.graph.is_some());
    }

    #[test]
    fn check_reports_orphan_item() {
        let dsg = "---\nid: \"DSG-001\"\ntype: design\nname: \"接続漏れ\"\n---\n";
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", dsg)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let orphans = findings_of(&report, SaraKind::OrphanItem);
        assert_eq!(orphans.len(), 1, "{report:?}");
        assert_eq!(orphans[0].ids, ["DSG-001"]);
        assert!(report.graph.is_some());
    }

    #[test]
    fn check_reports_duplicate_identifier_without_graph() {
        let dir = write_files(&[("a.md", REQ_001), ("b.md", REQ_001)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let duplicates = findings_of(&report, SaraKind::DuplicateIdentifier);
        assert_eq!(duplicates.len(), 1, "{report:?}");
        assert_eq!(duplicates[0].ids, ["REQ-001"]);
        assert!(report.graph.is_none());
    }

    #[test]
    fn sara_kind_returns_contract_names() {
        let names: Vec<_> = [
            SaraKind::DuplicateIdentifier,
            SaraKind::InvalidMetadata,
            SaraKind::BrokenReference,
            SaraKind::CircularReference,
            SaraKind::InvalidRelationship,
            SaraKind::RedundantRelationship,
            SaraKind::OrphanItem,
            SaraKind::InvalidId,
        ]
        .into_iter()
        .map(SaraKind::contract_name)
        .collect();

        assert_eq!(
            names,
            [
                "duplicate_identifier",
                "invalid_metadata",
                "broken_reference",
                "circular_reference",
                "invalid_relationship",
                "redundant_relationship",
                "orphan_item",
                "invalid_id",
            ]
        );
    }

    #[test]
    fn graph_traverses_upstream_and_downstream_without_origin() {
        let dsg_002 = DSG_001.replace("DSG-001", "DSG-002");
        let dir = write_files(&[("req.md", REQ_001), ("d1.md", DSG_001), ("d2.md", &dsg_002)]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        assert_eq!(graph.upstream("DSG-001", None).unwrap(), ["REQ-001"]);
        let mut down = graph.downstream("REQ-001", None).unwrap();
        down.sort_unstable();
        assert_eq!(down, ["DSG-001", "DSG-002"]);
        assert_eq!(
            graph.downstream("REQ-001", Some(0)).unwrap(),
            Vec::<String>::new()
        );
        assert!(graph.upstream("REQ-999", None).is_none());
    }
}
