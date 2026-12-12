//! sara-core を呼ぶ唯一のモジュール。sara-core の型をこのモジュールの外へ出さず、mitodoke の型へ写して渡す。

use std::fmt;
use std::path::{Path, PathBuf};

use sara_core::model::Item;
use sara_core::repository::parse_repositories;
use sara_core::schema::{self, Schema};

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
}
