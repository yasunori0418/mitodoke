//! 見直しの義務の契約のうち、generated の更新漏れ。基準の側と作業ツリーで、本文が変わったのに
//! `generated.at` が時刻として同じ item を違反にする。

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::freshness::{self, StampError};
use super::{Subject, Violation};
use crate::builtin::TEST_CONDITION;
use crate::config::{Config, ConfigFile};
use crate::frontmatter::{self, Frontmatter, FrontmatterError};
use crate::git::Base;
use crate::load::LoadedDoc;
use crate::sara;
use crate::test_design;

/// 基準の側から読むファイルの名前の接尾辞。
pub const BASE_SUFFIXES: [&str; 3] = [".md", ".markdown", test_design::SUFFIX];

/// 更新漏れを調べた結果。
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedUpdate<'a> {
    /// 文書の ID の順に並ぶ。
    pub violations: Vec<Violation<'a>>,
    /// 作業ツリーの側を読めないので判定しなかった対の JSON。test_condition の ID の順に並ぶ。
    pub unreadable: Vec<UnreadableDesign>,
}

impl<'a> GeneratedUpdate<'a> {
    /// 読めない対の JSON が無ければ違反を返し、あればそのすべてを誤りにする。
    pub fn readable(self) -> Result<Vec<Violation<'a>>, UnreadableDesignsError> {
        if self.unreadable.is_empty() {
            Ok(self.violations)
        } else {
            Err(UnreadableDesignsError {
                designs: self.unreadable,
            })
        }
    }
}

/// 作業ツリーの側の対の JSON を読めない。`designs` は 1 つ以上である。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {} paired files as JSON", designs.len())]
pub struct UnreadableDesignsError {
    pub designs: Vec<UnreadableDesign>,
}

/// JSON として読めない対の JSON 1 つ。`path` は絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{} is not JSON: {message}", path.display())]
pub struct UnreadableDesign {
    pub path: PathBuf,
    pub message: String,
}

/// 比べるのに要るものを読めない。`Read` のほかは基準の側の誤りで、パスは設定ファイルのあるディレクトリからの相対パスである。
#[derive(Debug, thiserror::Error)]
pub enum GeneratedUpdateError {
    /// 旧パスを探す ID が 2 つ以上のファイルにある。
    #[error("{id} is in more than one file at the merge base: {}", joined(paths))]
    DuplicateId { id: String, paths: Vec<PathBuf> },
    #[error("{} at the merge base is not JSON: {message}", path.display())]
    Design { path: PathBuf, message: String },
    #[error("cannot read {} at the merge base: not UTF-8 text", path.display())]
    NotUtf8 { path: PathBuf },
    #[error("cannot read {} at the merge base: {source}", path.display())]
    Document {
        path: PathBuf,
        source: FrontmatterError,
    },
    #[error("{} at the merge base {source}", path.display())]
    GeneratedAt { path: PathBuf, source: StampError },
    /// 作業ツリーの側の対の JSON の入出力の失敗。パスは絶対パスである。
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

fn joined(paths: &[PathBuf]) -> String {
    let paths: Vec<_> = paths.iter().map(|p| p.display().to_string()).collect();
    paths.join(", ")
}

/// 時刻を読める有効な item の更新漏れを、基準の側の内容と比べて調べる。新しく足した item は比べない。
/// 基準の側の、比べるのに要るものを読めなければ、最初に見つけた 1 つを誤りにする。
pub fn violations<'a>(
    file: &ConfigFile,
    config: &Config,
    docs: &'a [LoadedDoc],
    base: &Base,
) -> Result<GeneratedUpdate<'a>, GeneratedUpdateError> {
    let active = docs.iter().filter(|d| d.is_active());
    let mut read: Vec<_> = active
        .filter_map(|d| Some((d, freshness::stamps(d).ok()?.generated_at)))
        .collect();
    read.sort_by_key(|(doc, _)| &doc.doc.id);
    let base = BaseSide {
        base,
        ids: OnceCell::new(),
    };
    let mut update = GeneratedUpdate {
        violations: Vec::new(),
        unreadable: Vec::new(),
    };
    for (doc, generated_at) in read {
        let Some(path) = file.relative(&doc.doc.root.join(&doc.doc.path)) else {
            continue;
        };
        let Some(old) = base.old_path(&path, &doc.doc.id)? else {
            continue;
        };
        let design = if doc.doc.type_id == TEST_CONDITION {
            base.compare_design(old, &path, &file.dir)?
        } else {
            Design::Same
        };
        let touched = old != path || base.base.changed.contains(&path);
        let differs = design != Design::Same
            || (touched
                && base.body_differs(old, doc, &config.generated_update_excluded_prefixes)?);
        if !differs {
            continue;
        }
        let (frontmatter, _) = base.document(old)?;
        let old_generated_at = freshness::generated_at(&frontmatter).map_err(|source| {
            GeneratedUpdateError::GeneratedAt {
                path: old.to_path_buf(),
                source,
            }
        })?;
        if let Design::Unreadable(design) = design {
            update.unreadable.push(design);
        } else if old_generated_at == generated_at {
            update.violations.push(Violation {
                contract: "generated_not_updated",
                subject: Subject::Document(doc),
                message: "has a changed body but the same generated.at as the base revision"
                    .to_string(),
                upstreams: Vec::new(),
            });
        }
    }
    Ok(update)
}

/// 対の JSON を基準の側と比べた結果。
#[derive(Debug, PartialEq)]
enum Design {
    Same,
    Different,
    /// 作業ツリーの側を読めない。
    Unreadable(UnreadableDesign),
}

/// 基準の側の内容と、旧パスを ID で探すときにだけ作る索引。
struct BaseSide<'b> {
    base: &'b Base,
    ids: OnceCell<Ids<'b>>,
}

/// 基準の側の Markdown の ID と、frontmatter を読めない Markdown。
struct Ids<'b> {
    paths: BTreeMap<String, Vec<&'b Path>>,
    unreadable: Vec<(&'b Path, &'b [u8])>,
}

impl<'b> BaseSide<'b> {
    /// item の基準の側のパス。同じパスのファイルが無ければ、同じ ID のファイルを探す。新しく足した item は `None` になる。
    fn old_path(&self, path: &Path, id: &str) -> Result<Option<&'b Path>, GeneratedUpdateError> {
        if let Some((same, _)) = self.base.files.get_key_value(path) {
            return Ok(Some(same));
        }
        let ids = self.ids.get_or_init(|| self.read_ids());
        match ids.paths.get(id).map(Vec::as_slice) {
            Some([path]) => return Ok(Some(path)),
            Some(paths) => {
                return Err(GeneratedUpdateError::DuplicateId {
                    id: id.to_string(),
                    paths: paths.iter().map(|p| p.to_path_buf()).collect(),
                });
            }
            None => {}
        }
        // 読めないファイルが ID を含めば、旧パスかを決められないので、読めないことを誤りにする。
        let holds_id = |content: &[u8]| content.windows(id.len()).any(|w| w == id.as_bytes());
        match ids.unreadable.iter().find(|(_, content)| holds_id(content)) {
            Some((path, _)) => Err(self
                .document(path)
                .expect_err("a document that could not be read stays unreadable")),
            None => Ok(None),
        }
    }

    fn read_ids(&self) -> Ids<'b> {
        let mut ids = Ids {
            paths: BTreeMap::new(),
            unreadable: Vec::new(),
        };
        for (path, content) in &self.base.files {
            if path.to_string_lossy().ends_with(test_design::SUFFIX) {
                continue;
            }
            let Ok((frontmatter, _)) = self.document(path) else {
                ids.unreadable.push((path, content));
                continue;
            };
            let id = frontmatter.entries.iter().find(|(key, _)| key == "id");
            if let Some(id) = id.and_then(|(_, value)| value.as_str()) {
                let paths = ids.paths.entry(id.to_string()).or_default();
                paths.push(path);
            }
        }
        ids
    }

    /// 基準の側の文書の frontmatter と本文を読む。`path` は基準の側にあるファイルである。
    fn document(&self, path: &Path) -> Result<(Frontmatter, String), GeneratedUpdateError> {
        let content = std::str::from_utf8(&self.base.files[path]).map_err(|_| {
            GeneratedUpdateError::NotUtf8 {
                path: path.to_path_buf(),
            }
        })?;
        let frontmatter =
            frontmatter::read(content).map_err(|source| GeneratedUpdateError::Document {
                path: path.to_path_buf(),
                source,
            })?;
        Ok((frontmatter, sara::body(content)))
    }

    fn body_differs(
        &self,
        old: &Path,
        doc: &LoadedDoc,
        prefixes: &[String],
    ) -> Result<bool, GeneratedUpdateError> {
        let (_, old_body) = self.document(old)?;
        let body = doc.body.as_deref().unwrap_or_default();
        Ok(compared_lines(&old_body, prefixes) != compared_lines(body, prefixes))
    }

    /// test_condition の対の JSON を比べる。変わりえない JSON は読まない。片方にだけあれば違うとする。
    fn compare_design(
        &self,
        old: &Path,
        path: &Path,
        dir: &Path,
    ) -> Result<Design, GeneratedUpdateError> {
        let (old_path, path) = (paired_path(old), paired_path(path));
        let old = self.base.files.get(&old_path);
        if old_path == path && old.is_some() && !self.base.changed.contains(&path) {
            return Ok(Design::Same);
        }
        let old = old.map(|content| json(content)).transpose();
        let old = old.map_err(|message| GeneratedUpdateError::Design {
            path: old_path,
            message,
        })?;
        let path = dir.join(path);
        let new = match std::fs::read(&path) {
            Ok(content) => Some(content),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(source) => return Err(GeneratedUpdateError::Read { path, source }),
        };
        Ok(match new.map(|content| json(&content)).transpose() {
            Ok(new) if new == old => Design::Same,
            Ok(_) => Design::Different,
            Err(message) => Design::Unreadable(UnreadableDesign { path, message }),
        })
    }
}

/// Markdown のパスの拡張子を、対の JSON の接尾辞に替えたパス。
fn paired_path(path: &Path) -> PathBuf {
    path.with_extension(test_design::SUFFIX.trim_start_matches('.'))
}

fn json(content: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(content).map_err(|e| e.to_string())
}

/// 本文のうち比べる行。除く行の先頭の文字列で始まる行と、コードフェンスの外の H1 を除き、
/// 残った行から空白を除いて、空になった行を除く。
fn compared_lines(body: &str, prefixes: &[String]) -> Vec<String> {
    let mut open: Option<Fence> = None;
    let mut compared = Vec::new();
    for line in body.lines() {
        let heading = open.is_none() && line.starts_with("# ");
        open = match open {
            Some(fence) if fence.is_closed_by(line) => None,
            Some(fence) => Some(fence),
            None => Fence::opened_by(line),
        };
        if heading || prefixes.iter().any(|p| line.starts_with(p.as_str())) {
            continue;
        }
        let text: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        if !text.is_empty() {
            compared.push(text);
        }
    }
    compared
}

/// 開いているコードフェンスの、文字とその数。
struct Fence {
    mark: char,
    length: usize,
}

impl Fence {
    fn opened_by(line: &str) -> Option<Self> {
        let (fence, rest) = Self::split(line)?;
        (fence.mark != '`' || !rest.contains('`')).then_some(fence)
    }

    fn is_closed_by(&self, line: &str) -> bool {
        Self::split(line).is_some_and(|(fence, rest)| {
            fence.mark == self.mark && fence.length >= self.length && rest.trim().is_empty()
        })
    }

    /// 3 つまでの空白に続く、3 つ以上の同じフェンスの文字と、その後ろを分ける。
    fn split(line: &str) -> Option<(Self, &str)> {
        let text = line.trim_start_matches(' ');
        let mark = text.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let rest = text.trim_start_matches(mark);
        let length = text.len() - rest.len();
        (line.len() - text.len() <= 3 && length >= 3).then_some((Self { mark, length }, rest))
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::frontmatter::FrontmatterError;
    use crate::testutil::{loaded, prepared};

    const AT: &str = "2026-01-01T09:00:00+09:00";
    const LATER: &str = "2026-01-02T09:00:00+09:00";

    fn content(id: &str, at: &str, body: &str) -> String {
        format!("---\nid: {id}\ngenerated: {{at: \"{at}\"}}\n---\n{body}\n")
    }

    /// 設定ファイルのあるディレクトリと、その下の item と、基準の側。
    struct Tree {
        dir: TempDir,
        docs: Vec<LoadedDoc>,
        base: Base,
    }

    impl Tree {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
                docs: Vec::new(),
                base: Base::default(),
            }
        }

        /// 作業ツリーの item を加える。パスは `docs` からの相対パスで、差分に出たものとする。
        fn doc(mut self, type_id: &str, path: &str, content: &str) -> Self {
            let mut doc = loaded(type_id, path, content);
            doc.doc.root = self.dir.path().join("docs");
            self.docs.push(doc);
            self.base.changed.insert(Path::new("docs").join(path));
            self
        }

        fn base(mut self, path: &str, content: impl AsRef<[u8]>) -> Self {
            let content = content.as_ref().to_vec();
            self.base.files.insert(PathBuf::from(path), content);
            self
        }

        /// 作業ツリーの対の JSON を書く。差分には出さない。
        fn json(self, path: &str, content: &str) -> Self {
            let path = self.dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
            self
        }

        fn unchanged(mut self, path: &str) -> Self {
            self.base.changed.remove(Path::new(path));
            self
        }

        fn changed(mut self, path: &str) -> Self {
            self.base.changed.insert(PathBuf::from(path));
            self
        }

        fn update(&self) -> Result<GeneratedUpdate<'_>, GeneratedUpdateError> {
            let file = ConfigFile {
                path: self.dir.path().join("mitodoke.yaml"),
                dir: self.dir.path().to_path_buf(),
            };
            violations(&file, &prepared().config, &self.docs, &self.base)
        }

        /// 違反の item の ID。
        fn found(&self) -> Vec<String> {
            let update = self.update().unwrap();
            assert_eq!(update.unreadable, []);
            let id = |v: &Violation| match v.subject {
                Subject::Document(doc) => doc.doc.id.clone(),
                _ => panic!("not a document: {v:?}"),
            };
            update.violations.iter().map(id).collect()
        }

        fn error(&self) -> String {
            self.update().unwrap_err().to_string()
        }
    }

    fn lines(body: &str, prefixes: &[&str]) -> Vec<String> {
        let prefixes: Vec<_> = prefixes.iter().map(ToString::to_string).collect();
        compared_lines(body, &prefixes)
    }

    #[test]
    fn headings_outside_fences_blank_lines_and_spaces_are_left_out() {
        let body = "# 題\n\n 本 文\u{3000}a\tb \n## 節\n#\n#tag\n  # 字下げ\n# 後ろ\r\n末尾\r\n";

        assert_eq!(
            lines(body, &[]),
            ["本文ab", "##節", "#", "#tag", "#字下げ", "末尾"]
        );
    }

    #[test]
    fn configured_prefixes_are_matched_from_the_line_start_even_in_fences() {
        let body = "- S: a\n  - S: b\n- s: c\n~~~\n- S: d\n~~~\n  x\n";

        assert_eq!(
            lines(body, &["- S:", "  x"]),
            ["-S:b", "-s:c", "~~~", "~~~"]
        );
        assert_eq!(lines(body, &[]).len(), 7);
        // フェンスの行を除く設定でも、フェンスの内と外は変わらない。
        assert_eq!(lines("~~~\n# a\n~~~\n# b\n", &["~~~"]), ["#a"]);
    }

    #[test]
    fn heading_is_kept_only_inside_an_open_fence() {
        for (before, kept) in [
            ("```", true),
            ("   ~~~~ sh", true),
            ("```sh", true),
            ("~~~ a`b", true),
            ("~~~\n```", true),
            ("~~~~\n~~~", true),
            ("~~~\n~~~ x", true),
            ("~~~\n    ~~~", true),
            ("``", false),
            ("    ```", false),
            ("``` a`b", false),
            ("~~~\n~~~", false),
            ("~~~\n  ~~~~~ \t", false),
            ("```\n~~~\n```", false),
            ("- ~~~", false),
        ] {
            let found = lines(&format!("{before}\n# x"), &[]);

            assert_eq!(found.contains(&"#x".to_string()), kept, "{before:?}");
        }
    }

    #[test]
    fn violations_are_items_with_the_same_instant_in_id_order() {
        let tree = Tree::new()
            .doc("design", "b.md", &content("DSG-2", AT, "変えた"))
            .doc(
                "design",
                "a.md",
                &content("DSG-3", "2026-01-01T00:00:00Z", "変えた"),
            )
            .doc("design", "c.md", &content("DSG-1", LATER, "変えた"))
            .doc("design", "d.md", &content("DSG-4", AT, "# 題\n本文"))
            .doc("design", "new.md", &content("DSG-5", AT, "本文"))
            .doc("design", "e.md", "---\nid: DSG-6\n---\n変えた\n")
            .doc(
                "design",
                "f.md",
                &content("DSG-7", AT, "変えた").replace("id:", "status: deprecated\nid:"),
            )
            .base("docs/a.md", content("DSG-3", AT, "本文"))
            .base("docs/b.md", content("DSG-2", AT, "本文"))
            .base("docs/c.md", content("DSG-1", AT, "本文"))
            .base("docs/d.md", content("DSG-4", AT, "本文"))
            .base("docs/e.md", content("DSG-6", AT, "本文"))
            .base("docs/f.md", content("DSG-7", AT, "本文"))
            .base("docs/removed.md", content("DSG-8", AT, "本文"));

        assert_eq!(tree.found(), ["DSG-2", "DSG-3"]);
        let update = tree.update().unwrap();
        assert_eq!(update.violations[0].contract, "generated_not_updated");
        assert_eq!(
            update.violations[0].message,
            "has a changed body but the same generated.at as the base revision"
        );
        assert_eq!(update.clone().readable().unwrap(), update.violations);
    }

    #[test]
    fn file_that_is_not_in_the_difference_is_not_compared() {
        // 比べれば、本文の違いか、基準の側を読めない誤りになる。
        for base in [
            content("DSG-1", AT, "本文"),
            "---\nid: [\n---\n".to_string(),
        ] {
            let tree = Tree::new()
                .doc("design", "a.md", &content("DSG-1", AT, "変えた"))
                .base("docs/a.md", base)
                .unchanged("docs/a.md");

            assert_eq!(tree.found(), [""; 0]);
        }
    }

    #[test]
    fn old_path_is_found_by_id_anywhere_at_the_base() {
        let renamed = |body: &str| {
            Tree::new()
                .doc("design", "new.md", &content("DSG-1", AT, body))
                .unchanged("docs/new.md")
                .base("notes/old.markdown", content("DSG-1", AT, "本文"))
                .base("notes/other.md", "---\nid: [\n---\nDSG-9\n")
                .base("notes/plain.md", "DSG-1 を指す文\n")
        };

        assert_eq!(renamed("本文").found(), [""; 0]);
        assert_eq!(renamed("変えた").found(), ["DSG-1"]);
        let twice = renamed("本文").base("a.md", content("DSG-1", AT, "本文"));
        assert_eq!(
            twice.error(),
            "DSG-1 is in more than one file at the merge base: a.md, notes/old.markdown"
        );
        // 同じパスが基準の側にあれば、ID では探さない。
        let same_path = renamed("変えた").base("docs/new.md", content("DSG-1", AT, "変えた"));
        assert_eq!(same_path.found(), [""; 0]);
    }

    #[test]
    fn unreadable_file_that_holds_the_id_stops_the_search() {
        let tree = || Tree::new().doc("design", "new.md", &content("DSG-1", AT, "本文"));
        let broken = "---\nid: DSG-1\nname: [\n---\n";
        let error = tree().base("a.md", broken).update().unwrap_err();
        assert!(
            matches!(
                &error,
                GeneratedUpdateError::Document { path, source: FrontmatterError::Yaml { .. } }
                    if path == Path::new("a.md")
            ),
            "{error:?}"
        );

        let not_utf8 = tree().base("a.md", b"---\nid: DSG-1\n---\n\xff");
        assert_eq!(
            not_utf8.error(),
            "cannot read a.md at the merge base: not UTF-8 text"
        );

        // 読めたファイルに同じ ID があれば、読めないファイルは止めない。
        let found = tree()
            .base("a.md", broken)
            .base("b.md", content("DSG-1", AT, "前の本文"));
        assert_eq!(found.found(), ["DSG-1"]);
    }

    #[test]
    fn unreadable_base_document_is_an_error_only_when_it_is_needed() {
        let tree = |body: &str, base: &str| {
            Tree::new()
                .doc("design", "a.md", &content("DSG-1", AT, body))
                .base("docs/a.md", base)
        };
        let no_time = "---\nid: DSG-1\n---\n本文\n";
        let bad_time = content("DSG-1", "yesterday", "本文");

        assert_eq!(tree("本文", no_time).found(), [""; 0]);
        assert_eq!(
            tree("変えた", no_time).error(),
            "docs/a.md at the merge base has no generated"
        );
        assert!(
            tree("変えた", &bad_time).error().starts_with(
                "docs/a.md at the merge base has a generated.at that is not a timestamp"
            )
        );
        assert_eq!(
            tree("本文", "---\n- x\n---\n本文\n").error(),
            "cannot read docs/a.md at the merge base: cannot read the frontmatter as YAML: the top level is not a mapping"
        );
    }

    /// 本文の同じ test_condition。対の JSON のパスは `docs/t.test-design.json` になる。
    fn condition() -> Tree {
        Tree::new()
            .doc("test_condition", "t.md", &content("TC-1", AT, "本文"))
            .unchanged("docs/t.md")
            .base("docs/t.md", content("TC-1", AT, "本文"))
    }

    const JSON: &str = "docs/t.test-design.json";

    #[test]
    fn paired_json_is_compared_by_value() {
        let changed =
            |base: &str, now: &str| condition().base(JSON, base).json(JSON, now).changed(JSON);
        for (base, now, differs) in [
            (r#"{"a":1,"b":[1,2]}"#, r#"{ "b": [1, 2], "a": 1 }"#, false),
            (r#"{"a":1,"b":[1,2]}"#, r#"{"a":1,"b":[2,1]}"#, true),
            (r#"{"a":1}"#, r#"{"a":2}"#, true),
        ] {
            assert_eq!(!changed(base, now).found().is_empty(), differs, "{now}");
        }
        assert_eq!(condition().found(), [""; 0]);
        assert_eq!(condition().json(JSON, "1").found(), ["TC-1"]);
        assert_eq!(condition().base(JSON, "1").changed(JSON).found(), ["TC-1"]);
        // 差分に出ていない JSON は読まない。
        assert_eq!(condition().base(JSON, "{").json(JSON, "[").found(), [""; 0]);
        // test_condition でない item の隣の JSON は比べない。
        let mut design = condition().json(JSON, "1");
        design.docs[0].doc.type_id = "design".to_string();
        assert_eq!(design.found(), [""; 0]);
    }

    #[test]
    fn paired_json_of_a_renamed_condition_is_compared_with_the_old_one() {
        let renamed = |now: &str| {
            Tree::new()
                .doc("test_condition", "new.md", &content("TC-1", AT, "本文"))
                .base("docs/t.md", content("TC-1", AT, "本文"))
                .base(JSON, "[1]")
                .json("docs/new.test-design.json", now)
        };

        assert_eq!(renamed("[ 1 ]").found(), [""; 0]);
        assert_eq!(renamed("[2]").found(), ["TC-1"]);
    }

    #[test]
    fn unreadable_working_tree_json_is_returned_after_the_base_side_is_read() {
        let broken = condition().json(JSON, "{");
        let path = broken.dir.path().join(JSON);
        let update = broken.update().unwrap();
        assert_eq!(update.violations, []);
        let error = update.readable().unwrap_err();
        assert_eq!(error.designs.len(), 1);
        assert_eq!(error.designs[0].path, path);
        let message = error.designs[0].to_string();
        let expected = format!("{} is not JSON: EOF", path.display());
        assert!(message.starts_with(&expected), "{message}");

        // generated.at が変わっていても、読めないことは変わらない。
        let mut later = condition().json(JSON, "{");
        let updated = content("TC-1", LATER, "本文");
        later.docs.clear();
        let later = later.doc("test_condition", "t.md", &updated);
        assert_eq!(later.update().unwrap().unreadable.len(), 1);

        let both = condition().base(JSON, "[").json(JSON, "{").changed(JSON);
        assert!(
            both.error()
                .starts_with("docs/t.test-design.json at the merge base is not JSON: EOF")
        );
        let no_time = condition().json(JSON, "{").base("docs/t.md", "本文\n");
        assert_eq!(
            no_time.error(),
            "docs/t.md at the merge base has no generated"
        );
        let unlisted = condition().json(&format!("{JSON}/x"), "");
        let error = unlisted.update().unwrap_err();
        assert!(
            matches!(&error, GeneratedUpdateError::Read { path, .. } if path.ends_with(JSON)),
            "{error:?}"
        );
    }
}
