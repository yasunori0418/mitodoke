//! 読み込みを 1 つにまとめるモジュール。sara-core を呼ぶモジュールの走査と検証の結果に、
//! frontmatter の層が読んだ結果を合わせ、サブコマンドが使う 1 つの読み込みの結果を作る。

use std::path::{Path, PathBuf};

use crate::frontmatter::{self, Frontmatter};
use crate::sara::{self, Doc, DocGraph, Finding, GraphError, ModelError, Skipped};

/// 読み飛ばしたファイルがあるので、グラフを読むサブコマンドを始めない。`skipped` は読み飛ばしのすべてで、パスの順に並ぶ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {} files under the scan root", skipped.len())]
pub struct UnreadableError {
    pub skipped: Vec<Skipped>,
}

/// グラフが sara check の項目に違反しているので、グラフの全体を前提にするサブコマンドを始めない。
/// `findings` は検証が見つけた違反のすべてで、契約名・ID・文の順に並ぶ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the document graph has {} sara check violations", findings.len())]
pub struct ViolationError {
    pub findings: Vec<Finding>,
}

/// 読み飛ばしも sara check の項目の違反も無い読み込みの結果。
#[derive(Debug)]
pub struct Conforming {
    pub docs: Vec<LoadedDoc>,
    pub graph: DocGraph,
}

/// 1 つの読み込みの結果。
#[derive(Debug)]
pub struct Loaded {
    pub docs: Vec<LoadedDoc>,
    pub skipped: Vec<Skipped>,
    pub findings: Vec<Finding>,
    /// 検証の前段で止まったときは `None`。
    pub graph: Option<DocGraph>,
    scan: sara::Scan,
}

impl Loaded {
    /// 読めた item のすべてから、検証せずにグラフを組み立てる。検証の前段で止まる入力でも組み立てる。
    pub fn unchecked_graph(&self) -> Result<DocGraph, GraphError> {
        sara::build_graph(&self.scan)
    }
}

/// sara-core が item として返したファイルと、その frontmatter の組。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedDoc {
    pub doc: Doc,
    /// frontmatter を読めなかったときは `None` で、そのファイルは読み飛ばしにも入る。
    pub frontmatter: Option<Frontmatter>,
    /// frontmatter の後ろの本文。ファイルを読めなかったときは `None`。
    pub body: Option<String>,
}

impl LoadedDoc {
    /// 有効な item か。`status` が `deprecated` でなければ真を返す。
    pub fn is_active(&self) -> bool {
        self.doc.status.as_deref() != Some("deprecated")
    }
}

impl Skipped {
    /// 読み飛ばしの契約名を返す。
    pub fn contract_name(&self) -> &'static str {
        "unreadable_file"
    }
}

/// 読み込みの誤り。
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// モデルを解釈できない、または install に失敗した。
    #[error(transparent)]
    Model(#[from] ModelError),
    /// 検証が、指摘でない sara-core の誤りを返した。
    #[error(transparent)]
    Internal(#[from] GraphError),
}

/// 文字列のモデルを install してから、走査の根の列を読み込む。`source` は誤りの文で名指すパスである。
pub fn load(model_yaml: &str, source: &Path, roots: &[PathBuf]) -> Result<Loaded, LoadError> {
    sara::install_model_str(model_yaml, source)?;
    load_installed(roots)
}

/// 読み飛ばしが 1 つも無ければ読み込みの結果をそのまま返し、あれば読み飛ばしのすべてを誤りにする。
/// `check` のほかのグラフを読むサブコマンドは、読み込みの直後にこれを通す。
pub fn readable(loaded: Loaded) -> Result<Loaded, UnreadableError> {
    if loaded.skipped.is_empty() {
        return Ok(loaded);
    }
    let mut skipped = loaded.skipped;
    skipped.sort_by(|a, b| a.path.cmp(&b.path));
    Err(UnreadableError { skipped })
}

/// sara check の項目の違反が 1 つも無ければ item とグラフを返し、あれば違反のすべてを誤りにする。
/// `readable` のあとに通す。
pub fn conforming(loaded: Loaded) -> Result<Conforming, ViolationError> {
    let mut findings = loaded.findings;
    if findings.is_empty() {
        return Ok(Conforming {
            docs: loaded.docs,
            graph: loaded
                .graph
                .expect("validation yields no graph only when there are violations"),
        });
    }
    findings.sort_by_cached_key(|f| (f.kind.contract_name(), f.ids.clone(), f.message.clone()));
    Err(ViolationError { findings })
}

/// install 済みのモデルで、走査・frontmatter の読み取り・検証を順に行う。
fn load_installed(roots: &[PathBuf]) -> Result<Loaded, LoadError> {
    let scan = sara::scan(roots);
    let read_results: Vec<_> = scan
        .docs
        .iter()
        .map(|doc| {
            let path = doc.root.join(&doc.path);
            let content = std::fs::read_to_string(&path).map_err(|e| e.to_string());
            let body = content.as_deref().ok().map(sara::body);
            let result = content.and_then(|c| frontmatter::read(&c).map_err(|e| e.to_string()));
            (doc, path, result, body)
        })
        .collect();
    let unreadable_docs = read_results.iter().filter_map(|(_, path, result, _)| {
        let reason = result.as_ref().err()?;
        Some(Skipped {
            path: path.clone(),
            reason: reason.clone(),
        })
    });
    let skipped = scan
        .skipped
        .iter()
        .map(explain_skip)
        .chain(unreadable_docs)
        .collect();
    let docs = read_results
        .into_iter()
        .map(|(doc, _, result, body)| LoadedDoc {
            doc: doc.clone(),
            frontmatter: result.ok(),
            body,
        })
        .collect();
    let report = sara::check(&scan)?;
    Ok(Loaded {
        docs,
        skipped,
        findings: report.findings,
        graph: report.graph,
        scan,
    })
}

/// 読み飛ばしたファイルの frontmatter を読み、読めなかった理由を読み飛ばしの理由に添える。
/// ファイルとして読めないもの（存在しない走査の根など）は、sara-core の理由のままにする。
fn explain_skip(skip: &Skipped) -> Skipped {
    let reason = match std::fs::read_to_string(&skip.path).map(|c| frontmatter::read(&c)) {
        Ok(Err(e)) => format!("{} ({e})", skip.reason),
        _ => skip.reason.clone(),
    };
    Skipped {
        path: skip.path.clone(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::sara::{BlockError, SaraKind};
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

    fn load_dir(dir: &tempfile::TempDir) -> Loaded {
        install_test_model();
        load_installed(&[dir.path().to_path_buf()]).unwrap()
    }

    fn kinds(loaded: &Loaded) -> Vec<SaraKind> {
        loaded.findings.iter().map(|f| f.kind).collect()
    }

    #[test]
    fn load_pairs_docs_with_frontmatter() {
        let req = REQ_001.replace(
            "status: stable",
            "status: stable\ngenerated:\n  by: \"human:a\"\n  at: \"2026-12-12T00:00:00+09:00\"",
        );
        let dir = write_files(&[("req.md", &req), ("dsg.md", DSG_001)]);

        let loaded = load_dir(&dir);

        let mut ids: Vec<_> = loaded.docs.iter().map(|d| d.doc.id.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["DSG-001", "REQ-001"]);
        let req = loaded.docs.iter().find(|d| d.doc.id == "REQ-001").unwrap();
        let frontmatter = req.frontmatter.as_ref().unwrap();
        assert!(frontmatter.generated.is_some());
        assert!(frontmatter.entries.iter().any(|(k, _)| k == "status"));
        assert_eq!(req.body.as_deref(), Some("# 要件"));
        assert!(loaded.skipped.is_empty());
        assert!(loaded.findings.is_empty(), "{:?}", loaded.findings);
        assert!(loaded.graph.is_some());
    }

    #[test]
    fn unchecked_graph_is_built_even_when_validation_stops_early() {
        let req_007 = REQ_001.replace("REQ-001", "REQ-007");
        let dir = write_files(&[("a.md", &req_007), ("b.md", &req_007)]);

        let loaded = load_dir(&dir);

        assert!(loaded.graph.is_none());
        let graph = loaded.unchecked_graph().unwrap();
        let new = sara::NewItem {
            type_id: "requirement".to_string(),
            file: dir.path().join("c.md"),
            ..sara::NewItem::default()
        };
        let created = sara::init_item(&new, Some(&graph)).unwrap();
        assert_eq!(created.id, "REQ-008");
    }

    #[test]
    fn load_reports_skipped_files_as_unreadable_file() {
        let unknown = "---\nid: \"REQ-002\"\ntype: nosuch\nname: \"型が不明\"\n---\n";
        let dir = write_files(&[("req.md", REQ_001), ("unknown-type.md", unknown)]);

        let loaded = load_dir(&dir);

        let ids: Vec<_> = loaded.docs.iter().map(|d| d.doc.id.as_str()).collect();
        assert_eq!(ids, ["REQ-001"]);
        let names: Vec<_> = loaded
            .skipped
            .iter()
            .map(|s| s.path.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(names, ["unknown-type.md"]);
        assert_eq!(
            loaded.skipped,
            sara::scan(&[dir.path().to_path_buf()]).skipped
        );
        assert_eq!(loaded.skipped[0].contract_name(), "unreadable_file");
    }

    #[test]
    fn load_adds_frontmatter_error_to_skip_reason() {
        let unclosed = "---\nid: \"REQ-002\"\ntype: requirement\nname: \"閉じが無い\"\n";
        let dir = write_files(&[("req.md", REQ_001), ("unclosed.md", unclosed)]);

        let loaded = load_dir(&dir);

        assert_eq!(loaded.skipped.len(), 1, "{:?}", loaded.skipped);
        let sara_reason = &sara::scan(&[dir.path().to_path_buf()]).skipped[0].reason;
        assert_eq!(
            loaded.skipped[0].reason,
            format!("{sara_reason} ({})", BlockError::Unclosed)
        );
    }

    #[test]
    fn load_reports_missing_root_as_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        install_test_model();

        let loaded = load_installed(std::slice::from_ref(&missing)).unwrap();

        let expected = sara::scan(std::slice::from_ref(&missing)).skipped;
        assert_eq!(loaded.skipped, expected);
    }

    #[test]
    fn load_reports_broken_reference_as_finding() {
        let dsg = DSG_001.replace("REQ-001", "REQ-999");
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", &dsg)]);

        let loaded = load_dir(&dir);

        assert!(
            kinds(&loaded).contains(&SaraKind::BrokenReference),
            "{:?}",
            loaded.findings
        );
        assert!(loaded.skipped.is_empty());
    }

    #[test]
    fn load_reports_orphan_item_as_finding() {
        let dsg = "---\nid: \"DSG-001\"\ntype: design\nname: \"接続漏れ\"\n---\n";
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", dsg)]);

        let loaded = load_dir(&dir);

        assert!(
            kinds(&loaded).contains(&SaraKind::OrphanItem),
            "{:?}",
            loaded.findings
        );
        assert!(loaded.skipped.is_empty());
    }

    #[test]
    fn load_returns_no_graph_on_duplicate_identifier() {
        let dir = write_files(&[("a.md", REQ_001), ("b.md", REQ_001)]);

        let loaded = load_dir(&dir);

        assert!(kinds(&loaded).contains(&SaraKind::DuplicateIdentifier));
        assert!(loaded.graph.is_none());
    }

    #[test]
    fn deprecated_doc_is_not_active() {
        let deprecated = REQ_001
            .replace("REQ-001", "REQ-002")
            .replace("status: stable", "status: deprecated");
        let draft = REQ_001
            .replace("REQ-001", "REQ-003")
            .replace("status: stable", "status: draft");
        let dir = write_files(&[
            ("req-1.md", REQ_001),
            ("req-2.md", &deprecated),
            ("req-3.md", &draft),
            ("dsg.md", DSG_001),
        ]);

        let loaded = load_dir(&dir);

        let active = |id: &str| {
            loaded
                .docs
                .iter()
                .find(|d| d.doc.id == id)
                .unwrap()
                .is_active()
        };
        assert!(active("REQ-001"));
        assert!(!active("REQ-002"));
        assert!(active("REQ-003"));
        assert!(active("DSG-001"));
    }

    #[test]
    fn load_keeps_doc_and_reports_skip_when_frontmatter_is_unreadable() {
        let duplicate_key = REQ_001.replace("status: stable", "status: stable\nnote: 1\nnote: 2");
        let dir = write_files(&[("req.md", &duplicate_key)]);

        let loaded = load_dir(&dir);

        let docs: Vec<_> = loaded
            .docs
            .iter()
            .map(|d| (d.doc.id.as_str(), d.frontmatter.is_none()))
            .collect();
        assert_eq!(docs, [("REQ-001", true)]);
        let skipped: Vec<_> = loaded
            .skipped
            .iter()
            .map(|s| (s.path.clone(), s.reason.clone()))
            .collect();
        assert_eq!(
            skipped,
            [(
                dir.path().join("req.md"),
                frontmatter::read(&duplicate_key).unwrap_err().to_string()
            )]
        );
    }

    #[test]
    fn readable_passes_load_without_skips() {
        let dir = write_files(&[("a.md", REQ_001), ("b.md", REQ_001)]);
        let loaded = load_dir(&dir);
        assert!(!loaded.findings.is_empty());
        assert!(loaded.graph.is_none());

        let result = readable(loaded);

        let ids: Vec<_> = result
            .unwrap()
            .docs
            .iter()
            .map(|d| d.doc.id.clone())
            .collect();
        assert_eq!(ids, ["REQ-001", "REQ-001"]);
    }

    #[test]
    fn readable_reports_every_skipped_file_in_path_order() {
        let unknown = "---\nid: \"REQ-002\"\ntype: nosuch\nname: \"型が不明\"\n---\n";
        let unclosed = "---\nid: \"REQ-003\"\ntype: requirement\nname: \"閉じが無い\"\n";
        let dir = write_files(&[
            ("req.md", REQ_001),
            ("unknown-type.md", unknown),
            ("unclosed.md", unclosed),
        ]);
        let mut loaded = load_dir(&dir);
        loaded.skipped.sort_by(|a, b| b.path.cmp(&a.path));

        let error = readable(loaded).unwrap_err();

        let paths: Vec<_> = error.skipped.iter().map(|s| s.path.clone()).collect();
        let expected = ["unclosed.md", "unknown-type.md"].map(|name| dir.path().join(name));
        assert_eq!(paths, expected);
        assert_eq!(error.to_string(), "cannot read 2 files under the scan root");
    }

    #[test]
    fn conforming_passes_load_without_findings() {
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", DSG_001)]);
        let loaded = load_dir(&dir);
        let docs = loaded.docs.clone();

        let conforming = conforming(loaded).unwrap();

        assert_eq!(conforming.docs, docs);
        assert_eq!(
            conforming.graph.links("satisfies"),
            [("DSG-001".to_string(), "REQ-001".to_string())]
        );
    }

    #[test]
    fn conforming_reports_every_finding_in_order_of_contract_ids_and_message() {
        let dir = write_files(&[("req.md", REQ_001)]);
        let mut loaded = load_dir(&dir);
        let finding = |kind, id: &str, message: &str| Finding {
            kind,
            message: message.to_string(),
            ids: vec![id.to_string()],
            file: None,
        };
        let sorted = [
            finding(SaraKind::BrokenReference, "REQ-003", "a"),
            finding(SaraKind::OrphanItem, "REQ-001", "b"),
            finding(SaraKind::OrphanItem, "REQ-002", "a"),
            finding(SaraKind::OrphanItem, "REQ-002", "b"),
        ];
        loaded.findings = [2, 3, 1, 0].map(|i: usize| sorted[i].clone()).to_vec();

        let error = conforming(loaded).unwrap_err();

        assert_eq!(error.findings, sorted);
        assert_eq!(
            error.to_string(),
            "the document graph has 4 sara check violations"
        );
    }

    #[test]
    fn conforming_reports_findings_of_load_without_graph() {
        let dir = write_files(&[("a.md", REQ_001), ("b.md", REQ_001)]);
        let loaded = load_dir(&dir);
        assert!(loaded.graph.is_none());

        let error = conforming(loaded).unwrap_err();

        let kinds: Vec<_> = error.findings.iter().map(|f| f.kind).collect();
        assert_eq!(kinds, [SaraKind::DuplicateIdentifier]);
    }

    #[test]
    fn load_reports_invalid_model() {
        let path = Path::new("/work/mitodoke.yaml");

        let result = load("item_types: [\n", path, &[]);

        assert!(
            matches!(result, Err(LoadError::Model(ModelError::Invalid { .. }))),
            "{result:?}"
        );
    }

    #[test]
    fn load_reports_second_install_as_install_failure() {
        let path = install_test_model();

        let result = load("item_types: []\nrelations: []\n", path, &[]);

        assert!(
            matches!(
                result,
                Err(LoadError::Model(ModelError::InstallFailed { .. }))
            ),
            "{result:?}"
        );
    }
}
