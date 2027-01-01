//! サブコマンド `index`。設定の表と item の frontmatter から、型ごと・区分ごと・テストの置き場所の index.md を生成する。
//! `--check` では書かずに、生成した内容と違うファイル・無いファイル・生成の対象に無いのに残っているファイルを報告する。

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use crate::builtin;
use crate::config::{Config, ConfigFile};
use crate::generate::{self, GenerateError, Prepared};
use crate::load::{self, LoadError, LoadedDoc, UnreadableError};
use crate::outturn::{Change, ResultItem, Strength};

/// 生成する index.md の名前。
pub const INDEX_FILE: &str = "index.md";

/// テストの置き場所の index.md の題。
const TEST_TITLE: &str = "Test conditions and test cases";
/// 区分の index.md の 2 つの節の見出し。
const CONDITIONS_HEADING: &str = "## Test conditions (`test_condition`)";
const CASES_HEADING: &str = "## Test cases (`test_case`)";
/// deprecated の item を並べる末尾の節の見出し。
const INACTIVE_HEADING: &str = "## Inactive items (`deprecated`)";

/// 生成できないか、item を読めないか、index.md を読み書きできない。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// 生成した index.md 1 つ。`path` は絶対パスである。
struct GeneratedIndex {
    path: PathBuf,
    content: String,
}

/// 書くはずの変更 1 つ。
struct Planned {
    generated: GeneratedIndex,
    change: Change,
}

/// 生成し、`check` が偽なら違うファイルだけを書く。書いたファイルか差分のあるファイルを item にして返す。
pub fn run(file: &ConfigFile, check: bool) -> Result<Vec<ResultItem>, IndexError> {
    let (config, docs) = read_docs(file, generate::prepare(file)?)?;
    if check {
        differences(file, &config, &docs, Strength::Failure)
    } else {
        write(file, plan(render_all(file, &config, &docs))?)
    }
}

/// 読み込み済みの item から生成した内容と違うファイル・無いファイル・生成の対象に無いのに残っているファイルを、
/// 渡された強さの item にして返す。ファイルは書かない。
pub fn differences(
    file: &ConfigFile,
    config: &Config,
    docs: &[LoadedDoc],
    strength: Strength,
) -> Result<Vec<ResultItem>, IndexError> {
    let generated = render_all(file, config, docs);
    let targets: BTreeSet<PathBuf> = generated.iter().map(|g| g.path.clone()).collect();
    let outdated = plan(generated)?
        .into_iter()
        .map(|p| ResultItem::outdated_file(relative(file, &p.generated.path), p.change, strength));
    let leftovers = leftovers(file, config, &targets)?.into_iter();
    let leftovers = leftovers.map(|path| ResultItem::leftover_file(path, strength));
    Ok(outdated.chain(leftovers).collect())
}

/// 組み立てたモデルで item を読み、読み飛ばしがあれば止める。
fn read_docs(
    file: &ConfigFile,
    prepared: Prepared,
) -> Result<(Config, Vec<LoadedDoc>), IndexError> {
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let loaded = load::readable(loaded)?;
    Ok((prepared.config, loaded.docs))
}

/// 生成するすべての index.md を、型ごと・区分ごと・テストの置き場所の順に作る。
fn render_all(file: &ConfigFile, config: &Config, docs: &[LoadedDoc]) -> Vec<GeneratedIndex> {
    let mut generated: Vec<GeneratedIndex> = config
        .locations
        .iter()
        .map(|(type_id, location)| {
            let dir = file.dir.join(&location.path);
            let placed = placed(docs, &dir, &[type_id.as_str()]);
            let body = with_inactive(type_body(type_id, config, &placed), &placed, config);
            GeneratedIndex {
                path: dir.join(INDEX_FILE),
                content: page(&location.title, &body),
            }
        })
        .collect();
    let test_root = file.dir.join(builtin::TEST_ROOT);
    for category in &config.test_categories {
        let dir = test_root.join(category);
        let placed = placed(docs, &dir, &builtin::FIXED_LOCATION_TYPES);
        let body = with_inactive(category_body(&placed, config), &placed, config);
        generated.push(GeneratedIndex {
            path: dir.join(INDEX_FILE),
            content: page(category, &body),
        });
    }
    let links: Vec<String> = config
        .test_categories
        .iter()
        .map(|c| format!("* [{c}](./{c}/{INDEX_FILE})"))
        .collect();
    generated.push(GeneratedIndex {
        path: test_root.join(INDEX_FILE),
        content: page(TEST_TITLE, &links.join("\n")),
    });
    generated
}

/// ディレクトリの直下にある、型が `types` のどれかの item をファイル名のバイト順に返す。
fn placed<'a>(docs: &'a [LoadedDoc], dir: &Path, types: &[&str]) -> Vec<&'a LoadedDoc> {
    let mut placed: Vec<_> = docs
        .iter()
        .filter(|d| types.contains(&d.doc.type_id.as_str()))
        .filter(|d| d.doc.root.join(&d.doc.path).parent() == Some(dir))
        .collect();
    placed.sort_by_key(|d| file_name(d).as_encoded_bytes());
    placed
}

fn file_name(doc: &LoadedDoc) -> &OsStr {
    doc.doc.path.file_name().unwrap_or_default()
}

/// 型の index.md の主題の並び。section の値と見出しを持つ型は節に分け、item の無い節は出さない。
fn type_body(type_id: &str, config: &Config, placed: &[&LoadedDoc]) -> String {
    let active: Vec<_> = placed.iter().filter(|d| d.is_active()).collect();
    let sections: Option<Vec<(&str, &str)>> = if type_id == builtin::RISK {
        Some(
            config
                .test_categories
                .iter()
                .map(|c| (c.as_str(), c.as_str()))
                .collect(),
        )
    } else {
        config.sections.get(type_id).map(|sections| {
            sections
                .iter()
                .map(|s| (s.value.as_str(), s.heading.as_str()))
                .collect()
        })
    };
    let Some(sections) = sections else {
        return lines(active.iter().map(|d| line(d, config)));
    };
    sections
        .into_iter()
        .filter_map(|(value, heading)| {
            let entries: Vec<_> = active
                .iter()
                .filter(|d| d.doc.fields.get(builtin::SECTION).map(String::as_str) == Some(value))
                .map(|d| line(d, config))
                .collect();
            (!entries.is_empty()).then(|| format!("## {heading}\n\n{}", entries.join("\n")))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// 区分の index.md の主題の並び。2 つの節の見出しは item が無くても出す。
fn category_body(placed: &[&LoadedDoc], config: &Config) -> String {
    [
        (builtin::TEST_CONDITION, CONDITIONS_HEADING),
        (builtin::TEST_CASE, CASES_HEADING),
    ]
    .map(|(type_id, heading)| {
        let entries = lines(
            placed
                .iter()
                .filter(|d| d.is_active() && d.doc.type_id == type_id)
                .map(|d| line(d, config)),
        );
        if entries.is_empty() {
            heading.to_string()
        } else {
            format!("{heading}\n\n{entries}")
        }
    })
    .join("\n\n")
}

/// 主題の並びの後ろに、deprecated の item を 1 つの並びにした末尾の節を足す。無ければ足さない。
fn with_inactive(body: String, placed: &[&LoadedDoc], config: &Config) -> String {
    let inactive: Vec<_> = placed.iter().filter(|d| !d.is_active()).collect();
    if inactive.is_empty() {
        return body;
    }
    let mut out = body;
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(INACTIVE_HEADING);
    out.push_str("\n\n");
    out.push_str(&lines(inactive.iter().map(|d| line(d, config))));
    out
}

fn lines(lines: impl Iterator<Item = String>) -> String {
    lines.collect::<Vec<_>>().join("\n")
}

/// 題と本文から index.md を作る。本文が空なら題だけにする。末尾は改行 1 つにする。
fn page(title: &str, body: &str) -> String {
    if body.is_empty() {
        format!("# {title}\n")
    } else {
        format!("# {title}\n\n{body}\n")
    }
}

/// item 1 つの行。リンク文字列・説明・adr の status を並べる。
fn line(doc: &LoadedDoc, config: &Config) -> String {
    let mut line = format!(
        "* [{}](./{})",
        escape_brackets(&label(doc, config)),
        file_name(doc).display()
    );
    let description = doc
        .doc
        .description
        .as_deref()
        .filter(|d| !d.trim().is_empty())
        .map(join_newlines)
        .or_else(|| doc.body.as_deref().map(first_paragraph))
        .unwrap_or_default();
    if !description.is_empty() {
        line.push_str(" - ");
        line.push_str(&description);
    }
    if doc.doc.type_id == builtin::ADR
        && let Some(status) = &doc.doc.status
    {
        line.push_str(&format!(" ({status})"));
    }
    line
}

/// リンク文字列。用語は、設定に書いた言語の順に、値を持つ別言語の名前を全角の括弧の中に「、」で区切って添える。
fn label(doc: &LoadedDoc, config: &Config) -> String {
    if doc.doc.type_id != builtin::UBIQUITOUS_TERM {
        return doc.doc.name.clone();
    }
    let names: Vec<&str> = config
        .term_languages
        .iter()
        .filter_map(|language| {
            doc.doc
                .fields
                .get(&format!("{}{language}", builtin::TERM_NAME_PREFIX))
                .map(String::as_str)
                .filter(|name| !name.is_empty())
        })
        .collect();
    if names.is_empty() {
        doc.doc.name.clone()
    } else {
        format!("{}（{}）", doc.doc.name, names.join("、"))
    }
}

fn escape_brackets(text: &str) -> String {
    text.replace('[', "\\[").replace(']', "\\]")
}

/// 改行を含む空白の連なりを、空白 1 つに畳む。改行を含まない空白はそのまま残す。
fn join_newlines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    for c in text.chars() {
        if c.is_whitespace() {
            run.push(c);
            continue;
        }
        out.push_str(folded(&run));
        run.clear();
        out.push(c);
    }
    out.push_str(folded(&run));
    out
}

/// 空白の連なりを、改行を含めば空白 1 つにし、含まなければそのまま返す。
fn folded(run: &str) -> &str {
    if run.contains('\n') { " " } else { run }
}

/// H1 の後にある最初の散文の塊を、行の前後の空白を除いてつなぐ。改行の両側が ASCII の文字のときだけ空白 1 つを入れる。
/// 段落の前の見出し・箇条書き・表・引用・HTML・字下げの行とフェンスの中身は飛ばし、段落の途中の見出し・箇条書き・表・引用で終える。
fn first_paragraph(body: &str) -> String {
    let mut seen_h1 = false;
    let mut fenced = false;
    let mut paragraph = String::new();
    for raw in body.lines() {
        if !seen_h1 {
            seen_h1 = raw.starts_with("# ");
            continue;
        }
        let trimmed_start = raw.trim_start();
        if trimmed_start.starts_with("```") || trimmed_start.starts_with("~~~") {
            if !paragraph.is_empty() {
                break;
            }
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if raw.trim().is_empty() {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        let block = raw.starts_with('#') || is_list_item(raw) || raw.starts_with(['|', '>']);
        if paragraph.is_empty() {
            if block || raw.starts_with('<') || raw.starts_with(char::is_whitespace) {
                continue;
            }
        } else if block {
            break;
        }
        let text = raw.trim();
        let ascii = |c: Option<char>| c.is_some_and(|c| (' '..='~').contains(&c));
        if !paragraph.is_empty() && ascii(paragraph.chars().last()) && ascii(text.chars().next()) {
            paragraph.push(' ');
        }
        paragraph.push_str(text);
    }
    paragraph
}

/// 箇条書きの行か。`-`・`*`・`+` か数字と `.` の後に空白が続く行を数える。
fn is_list_item(line: &str) -> bool {
    let rest = if let Some(rest) = line.strip_prefix(['-', '*', '+']) {
        rest
    } else {
        let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        match line[digits..].strip_prefix('.') {
            Some(rest) if digits > 0 => rest,
            _ => return false,
        }
    };
    rest.starts_with(char::is_whitespace)
}

/// 生成した index.md を今のファイルと比べ、違うものと無いものだけを書くはずの変更にする。
fn plan(generated: Vec<GeneratedIndex>) -> Result<Vec<Planned>, IndexError> {
    let mut planned = Vec::new();
    for generated in generated {
        let change = match std::fs::read(&generated.path) {
            Ok(current) if current == generated.content.as_bytes() => continue,
            Ok(_) => Change::Modify,
            Err(source) if source.kind() == io::ErrorKind::NotFound => Change::Add,
            Err(source) => {
                return Err(IndexError::Read {
                    path: generated.path,
                    source,
                });
            }
        };
        planned.push(Planned { generated, change });
    }
    planned.sort_by(|a, b| a.generated.path.cmp(&b.generated.path));
    Ok(planned)
}

/// 親のディレクトリを作って書き、書いたファイルの item にする。
fn write(file: &ConfigFile, planned: Vec<Planned>) -> Result<Vec<ResultItem>, IndexError> {
    planned
        .into_iter()
        .map(|p| {
            let name = relative(file, &p.generated.path);
            let path = p.generated.path;
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&path, &p.generated.content))
                .map(|()| ResultItem::file(name, p.change))
                .map_err(|source| IndexError::Write { path, source })
        })
        .collect()
}

/// 型ごとの置き場所とテストの置き場所の下（すべての深さ）で、生成の対象に無い index.md を、パスの順に返す。
fn leftovers(
    file: &ConfigFile,
    config: &Config,
    targets: &BTreeSet<PathBuf>,
) -> Result<Vec<PathBuf>, IndexError> {
    let mut tops: BTreeSet<PathBuf> = config
        .locations
        .values()
        .map(|l| file.dir.join(&l.path))
        .collect();
    tops.insert(file.dir.join(builtin::TEST_ROOT));
    let mut found = BTreeSet::new();
    for top in &tops {
        found.extend(index_files_under(top)?);
    }
    Ok(found
        .into_iter()
        .filter(|path| !targets.contains(path))
        .map(|path| relative(file, &path))
        .collect())
}

/// ディレクトリの下のすべての深さの index.md を返す。シンボリックリンクは降りず、ディレクトリが無ければ空にする。
fn index_files_under(dir: &Path) -> Result<BTreeSet<PathBuf>, IndexError> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(source) => {
            return Err(IndexError::Read {
                path: dir.to_path_buf(),
                source,
            });
        }
    };
    let mut found = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| IndexError::Read {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|source| IndexError::Read {
            path: path.clone(),
            source,
        })?;
        if kind.is_dir() {
            found.extend(index_files_under(&path)?);
        } else if entry.file_name() == INDEX_FILE {
            found.insert(path);
        }
    }
    Ok(found)
}

fn relative(file: &ConfigFile, path: &Path) -> PathBuf {
    file.relative(path).unwrap_or_else(|| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::config::{Custom, Location, Section};
    use crate::sara::Doc;

    fn config() -> Config {
        Config {
            locations: BTreeMap::from([(
                "requirement".to_string(),
                Location {
                    path: PathBuf::from("docs/requirements"),
                    title: "Requirements".to_string(),
                },
            )]),
            test_categories: vec!["general".to_string(), "cli".to_string()],
            sections: BTreeMap::from([(
                "requirement".to_string(),
                vec![
                    Section {
                        value: "scope".to_string(),
                        heading: "Scope".to_string(),
                    },
                    Section {
                        value: "commands".to_string(),
                        heading: "Commands".to_string(),
                    },
                ],
            )]),
            term_languages: vec!["ja".to_string(), "fr".to_string()],
            stale_after_days: BTreeMap::new(),
            risk_matrix: None,
            propagating_relations: Vec::new(),
            custom: Custom::default(),
            human_id_command: Vec::new(),
            viewer_command: None,
            editor_command: None,
            quality_characteristic_exclusions: Vec::new(),
            inspection_strengths: BTreeMap::new(),
            test_asset_commands: Vec::new(),
            test_asset_files: Vec::new(),
            test_asset_exclusions: Vec::new(),
            generated_update_excluded_prefixes: Vec::new(),
        }
    }

    fn doc(type_id: &str, file: &str, fields: &[(&str, &str)]) -> LoadedDoc {
        let fields: BTreeMap<String, String> = fields
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        LoadedDoc {
            doc: Doc {
                id: format!("ID-{file}"),
                type_id: type_id.to_string(),
                name: format!("name {file}"),
                description: None,
                root: PathBuf::from("/p/docs"),
                path: PathBuf::from(file),
                status: fields.get("status").cloned(),
                fields,
                relations: Vec::new(),
            },
            frontmatter: None,
            body: None,
        }
    }

    fn with_description(mut d: LoadedDoc, description: &str) -> LoadedDoc {
        d.doc.description = Some(description.to_string());
        d
    }

    fn with_body(mut d: LoadedDoc, body: &str) -> LoadedDoc {
        d.body = Some(body.to_string());
        d
    }

    #[test]
    fn paragraph_skips_blocks_before_it_and_joins_lines() {
        let body = "intro before h1\n# Title\n\n## Heading\n- item\n1. item\n| a |\n> quote\n<div>\n    indented\n```\nfenced\n```\n~~~\ntilde\n~~~\nfirst  \n  second\n日本語\nの文\n\nnext";

        assert_eq!(first_paragraph(body), "first second日本語の文");
    }

    #[test]
    fn paragraph_ends_at_block_but_not_at_html_or_indented_line() {
        assert_eq!(first_paragraph("# T\nfirst\n- list\nafter"), "first");
        assert_eq!(first_paragraph("# T\nfirst\n## h\n"), "first");
        assert_eq!(first_paragraph("# T\nfirst\n  \nnext"), "first");
        assert_eq!(first_paragraph("# T\nfirst\n| t |\n"), "first");
        assert_eq!(first_paragraph("# T\nfirst\n> q\n"), "first");
        assert_eq!(
            first_paragraph("# T\nfirst\n<br>\n  more\n"),
            "first <br> more"
        );
        assert_eq!(first_paragraph("# T\nfirst\n```\ncode\n"), "first");
    }

    #[test]
    fn paragraph_is_empty_without_h1_or_prose() {
        assert_eq!(first_paragraph("no heading\n\ntext"), "");
        assert_eq!(first_paragraph("# T\n\n## only headings\n- x\n"), "");
        assert_eq!(first_paragraph(""), "");
    }

    #[test]
    fn list_items_need_marker_and_space() {
        assert!(is_list_item("- a"));
        assert!(is_list_item("* a"));
        assert!(is_list_item("+\ta"));
        assert!(is_list_item("12. a"));
        assert!(!is_list_item("-a"));
        assert!(!is_list_item("1.a"));
        assert!(!is_list_item(". a"));
        assert!(!is_list_item("a. b"));
    }

    #[test]
    fn newlines_in_description_fold_to_one_space() {
        assert_eq!(join_newlines("a \n\n  b\nc"), "a b c");
        assert_eq!(join_newlines("a  b\tc"), "a  b\tc");
        assert_eq!(join_newlines("a\r\nb"), "a b");
    }

    #[test]
    fn line_uses_description_then_paragraph_then_link_only() {
        let config = config();
        let described = with_body(
            with_description(doc("requirement", "a.md", &[]), "要約\n続き"),
            "# T\n段落",
        );
        let blank = with_body(
            with_description(doc("requirement", "b.md", &[]), "  "),
            "# T\n段落",
        );
        let bare = doc("requirement", "c.md", &[]);

        assert_eq!(
            line(&described, &config),
            "* [name a.md](./a.md) - 要約 続き"
        );
        assert_eq!(line(&blank, &config), "* [name b.md](./b.md) - 段落");
        assert_eq!(line(&bare, &config), "* [name c.md](./c.md)");
    }

    #[test]
    fn adr_line_keeps_status_even_without_description() {
        let config = config();
        let adr = doc("adr", "a.md", &[("status", "stable")]);
        let described = with_description(doc("adr", "b.md", &[("status", "draft")]), "d");
        let requirement = doc("requirement", "d.md", &[("status", "stable")]);

        assert_eq!(line(&adr, &config), "* [name a.md](./a.md) (stable)");
        assert_eq!(
            line(&described, &config),
            "* [name b.md](./b.md) - d (draft)"
        );
        assert_eq!(line(&requirement, &config), "* [name d.md](./d.md)");
    }

    #[test]
    fn term_label_adds_configured_language_names_in_order_and_escapes_brackets() {
        let config = config();
        let both = doc(
            "ubiquitous_term",
            "a.md",
            &[("name_fr", "[fr]"), ("name_ja", "日本")],
        );
        let one = doc(
            "ubiquitous_term",
            "b.md",
            &[("name_ja", ""), ("name_fr", "fr")],
        );
        let none = doc("ubiquitous_term", "c.md", &[("name_de", "de")]);
        let mut bracketed = doc("requirement", "d.md", &[("name_ja", "x")]);
        bracketed.doc.name = "a [b]".to_string();

        assert_eq!(
            line(&both, &config),
            "* [name a.md（日本、\\[fr\\]）](./a.md)"
        );
        assert_eq!(line(&one, &config), "* [name b.md（fr）](./b.md)");
        assert_eq!(line(&none, &config), "* [name c.md](./c.md)");
        assert_eq!(line(&bracketed, &config), "* [a \\[b\\]](./d.md)");
    }

    #[test]
    fn sectioned_type_follows_configured_order_and_omits_empty_sections() {
        let config = config();
        let docs = [
            doc("requirement", "b.md", &[("section", "scope")]),
            doc("requirement", "a.md", &[("section", "scope")]),
            doc(
                "requirement",
                "c.md",
                &[("section", "scope"), ("status", "deprecated")],
            ),
        ];
        let placed: Vec<_> = placed(&docs, Path::new("/p/docs"), &["requirement"]);

        let body = with_inactive(type_body("requirement", &config, &placed), &placed, &config);

        assert_eq!(
            page("Requirements", &body),
            "# Requirements\n\n## Scope\n\n* [name a.md](./a.md)\n* [name b.md](./b.md)\n\n## Inactive items (`deprecated`)\n\n* [name c.md](./c.md)\n"
        );
    }

    #[test]
    fn risk_is_sectioned_by_categories_and_unsectioned_type_lists_by_file_name() {
        let config = config();
        let risks = [
            doc("risk", "r1.md", &[("section", "cli")]),
            doc("risk", "r2.md", &[("section", "general")]),
        ];
        let risks: Vec<_> = placed(&risks, Path::new("/p/docs"), &["risk"]);
        let designs = [
            doc("design", "b.md", &[]),
            doc("design", "B.md", &[]),
            doc("design", "a.md", &[]),
        ];
        let designs: Vec<_> = placed(&designs, Path::new("/p/docs"), &["design"]);

        assert_eq!(
            type_body("risk", &config, &risks),
            "## general\n\n* [name r2.md](./r2.md)\n\n## cli\n\n* [name r1.md](./r1.md)"
        );
        assert_eq!(
            type_body("design", &config, &designs),
            "* [name B.md](./B.md)\n* [name a.md](./a.md)\n* [name b.md](./b.md)"
        );
    }

    #[test]
    fn category_shows_both_headings_and_merges_inactive_items() {
        let config = config();
        let docs = [
            doc("test_case", "B.md", &[("status", "deprecated")]),
            doc("test_condition", "b.md", &[("status", "deprecated")]),
            doc("test_condition", "a.md", &[]),
        ];
        let placed: Vec<_> = placed(&docs, Path::new("/p/docs"), &builtin::FIXED_LOCATION_TYPES);

        let body = with_inactive(category_body(&placed, &config), &placed, &config);

        assert_eq!(
            body,
            "## Test conditions (`test_condition`)\n\n* [name a.md](./a.md)\n\n## Test cases (`test_case`)\n\n## Inactive items (`deprecated`)\n\n* [name B.md](./B.md)\n* [name b.md](./b.md)"
        );
    }

    #[test]
    fn inactive_section_follows_title_when_nothing_is_active() {
        let config = config();
        let docs = [doc("design", "a.md", &[("status", "deprecated")])];
        let placed: Vec<_> = placed(&docs, Path::new("/p/docs"), &["design"]);

        let body = with_inactive(type_body("design", &config, &placed), &placed, &config);

        assert_eq!(
            page("Designs", &body),
            "# Designs\n\n## Inactive items (`deprecated`)\n\n* [name a.md](./a.md)\n"
        );
        assert_eq!(page("Empty", ""), "# Empty\n");
    }

    #[test]
    fn placed_keeps_only_direct_children_of_the_type() {
        let docs = [
            doc("design", "a.md", &[]),
            doc("design", "sub/b.md", &[]),
            doc("requirement", "c.md", &[]),
        ];

        let found: Vec<_> = placed(&docs, Path::new("/p/docs"), &["design"])
            .iter()
            .map(|d| d.doc.id.clone())
            .collect();

        assert_eq!(found, ["ID-a.md"]);
    }
}
