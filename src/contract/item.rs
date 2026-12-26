//! ID の置き場所、risk の level の導出、型と置き場所の一致の 3 つの契約。
//! item 1 つを、設定とモデルの型の定義だけで判定する。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_yaml::Value;

use super::{Violation, file_of, readable_document_violations};
use crate::builtin::{LEVEL, RISK};
use crate::config::{Config, ConfigFile};
use crate::frontmatter::Frontmatter;
use crate::load::LoadedDoc;
use crate::placement;
use crate::sara::{FieldKind, ModelSchema, UuidId};

/// 3 つの契約の違反を、契約ごとに渡された文書の順で返す。
pub fn violations<'a>(
    file: &ConfigFile,
    config: &Config,
    model: &ModelSchema,
    docs: &'a [LoadedDoc],
) -> Vec<Violation<'a>> {
    [
        misplaced_id(model, docs),
        mismatched_risk_level(config, docs),
        misplaced_item(file, config, docs),
    ]
    .concat()
}

/// UUID の文字数。
const UUID_LEN: usize = 36;
/// 省略形の 16 進の文字数。
const SHORT_LEN: usize = 8;

fn misplaced_id<'a>(model: &ModelSchema, docs: &'a [LoadedDoc]) -> Vec<Violation<'a>> {
    let forms = model.types.iter().filter_map(|t| t.uuid_id.as_ref());
    let forms: Vec<&UuidId> = forms.collect();
    readable_document_violations("misplaced_id", docs, |doc, fm| {
        let texts = [fm.raw.as_str(), doc.body.as_deref().unwrap_or_default()];
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for id in texts.iter().flat_map(|text| full_ids(text, &forms)) {
            *counts.entry(id).or_default() += 1;
        }
        for text in id_values(model, doc, fm) {
            for id in full_ids(text, &forms) {
                counts.entry(id).and_modify(|n| *n = n.saturating_sub(1));
            }
        }
        let full = counts.into_iter().filter(|(_, n)| *n > 0).map(|(id, _)| {
            format!("has the full ID {id} outside id, the relations and the item_ref fields")
        });
        let short = texts.iter().flat_map(|text| short_ids(text, &forms));
        let short: BTreeSet<&str> = short.collect();
        let short = short.iter().map(|id| format!("has the short ID {id}"));
        full.chain(short).collect()
    })
}

/// フル ID を書いてよいキーの値の文字列。`id`、モデルのすべての relation、`item_ref` のフィールドの値になる。
fn id_values<'f>(model: &ModelSchema, doc: &LoadedDoc, fm: &'f Frontmatter) -> Vec<&'f str> {
    let fields = model.of(&doc.doc.type_id).map(|t| t.fields.as_slice());
    let fields = fields.unwrap_or_default();
    let holds_ids = |key: &str| {
        key == "id"
            || model.relations.contains(key)
            || fields.iter().any(|f| f.name == key && is_item_ref(&f.kind))
    };
    let values = fm.entries.iter().filter(|(key, _)| holds_ids(key));
    values
        .flat_map(|(_, value)| {
            let many = value.as_sequence().into_iter().flatten();
            value
                .as_str()
                .into_iter()
                .chain(many.filter_map(Value::as_str))
        })
        .collect()
}

/// `item_ref` かそのリストか。
fn is_item_ref(kind: &FieldKind) -> bool {
    match kind {
        FieldKind::ItemRef => true,
        FieldKind::List(inner) => is_item_ref(inner),
        FieldKind::Text | FieldKind::Date | FieldKind::Enum(_) => false,
    }
}

/// 文字列にあるフル ID。前後の文字は見ない。終わりの位置が同じものは、最も長いものだけにする。
fn full_ids<'t>(text: &'t str, forms: &[&UuidId]) -> Vec<&'t str> {
    let mut starts: BTreeMap<usize, usize> = BTreeMap::new();
    for form in forms {
        for (start, head) in text.match_indices(&form.head) {
            let uuid = start + head.len();
            let end = uuid + UUID_LEN;
            if text
                .get(uuid..end)
                .is_some_and(|s| is_uuid(s, form.version))
            {
                let longest = starts.entry(end).or_insert(start);
                *longest = start.min(*longest);
            }
        }
    }
    let ranges = starts.into_iter();
    ranges.map(|(end, start)| &text[start..end]).collect()
}

/// UUID の長さの文字列が、小文字の 16 進で書いた、その version の UUID か。
fn is_uuid(text: &str, version: char) -> bool {
    text.char_indices().all(|(i, c)| match i {
        8 | 13 | 18 | 23 => c == '-',
        14 => c == version,
        19 => matches!(c, '8' | '9' | 'a' | 'b'),
        _ => is_lower_hex(c),
    })
}

fn is_lower_hex(c: char) -> bool {
    matches!(c, '0'..='9' | 'a'..='f')
}

/// 文字列にある 8 文字の省略形。英数字か `-` に続くものと、あとに 16 進の文字か `-` が続くものは拾わない。
fn short_ids<'t>(text: &'t str, forms: &[&UuidId]) -> Vec<&'t str> {
    let mut found = Vec::new();
    for form in forms {
        for (start, head) in text.match_indices(&form.head) {
            let hex = start + head.len();
            let end = hex + SHORT_LEN;
            if text
                .get(hex..end)
                .is_some_and(|s| s.chars().all(is_lower_hex))
                && !text[..start].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-')
                && !text[end..].starts_with(|c: char| c.is_ascii_hexdigit() || c == '-')
            {
                found.push(&text[start..end]);
            }
        }
    }
    found
}

fn mismatched_risk_level<'a>(config: &Config, docs: &'a [LoadedDoc]) -> Vec<Violation<'a>> {
    let matrix = config.risk_matrix_or_default();
    readable_document_violations("mismatched_risk_level", docs, |doc, _| {
        if doc.doc.type_id != RISK {
            return Vec::new();
        }
        let value = |name: &str| doc.doc.fields.get(name).map(String::as_str);
        let (mut scores, mut missing) = (Vec::new(), Vec::new());
        for axis in &matrix.axes {
            match value(axis) {
                Some(score) => scores.push((axis, score)),
                None => missing.push(format!("has no {axis}, an axis of the risk matrix")),
            }
        }
        if !missing.is_empty() {
            return missing;
        }
        let row = matrix
            .rows
            .iter()
            .find(|row| row.iter().zip(&scores).all(|(v, (_, score))| v == score));
        let derived = row.and_then(|row| row.last()).map(String::as_str);
        match (value(LEVEL), derived) {
            (Some(level), Some(derived)) if level != derived => {
                let scores = scores.iter().map(|(axis, score)| format!("{axis} {score}"));
                let scores = scores.collect::<Vec<_>>().join(" and ");
                vec![format!(
                    "has level {level}, but the risk matrix gives {derived} for {scores}"
                )]
            }
            _ => Vec::new(),
        }
    })
}

fn misplaced_item<'a>(
    file: &ConfigFile,
    config: &Config,
    docs: &'a [LoadedDoc],
) -> Vec<Violation<'a>> {
    readable_document_violations("misplaced_item", docs, |doc, _| {
        let path = file_of(doc, file);
        let dir = path.parent().unwrap_or(Path::new(""));
        // 読み込んだ item はどれも走査の範囲の中にあるので、範囲を限らない。
        let placed = placement::check_placement(config, Path::new(""), &doc.doc.type_id, dir);
        placed.err().iter().map(ToString::to_string).collect()
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::config::RiskMatrix;
    use crate::contract::Subject;
    use crate::sara::{self, FieldSchema, ModelType};
    use crate::testutil::{loaded, prepared};

    fn id(prefix: &str, n: u32) -> String {
        format!("{prefix}-00000000-0000-4000-8000-{n:012}")
    }

    fn id7(prefix: &str) -> String {
        id(prefix, 1).replace("-4000-", "-7000-")
    }

    fn short(prefix: &str) -> String {
        format!("{prefix}-abcdef01")
    }

    fn full_message(id: &str) -> String {
        format!("has the full ID {id} outside id, the relations and the item_ref fields")
    }

    fn short_message(id: &str) -> String {
        format!("has the short ID {id}")
    }

    /// 初期の設定のモデルに、独自の型を足したもの。`note` は `item_ref` のフィールドを持ち、
    /// `e` の接頭辞は test_case の接頭辞の末尾と同じで、`memo` の ID は UUID を持たない。
    fn model() -> ModelSchema {
        let mut model = sara::model_schema_from(&prepared().model_yaml);
        let field = |name: &str, kind| FieldSchema {
            name: name.to_string(),
            required: false,
            kind,
            placeholder: None,
        };
        let fields = [
            field("about", FieldKind::ItemRef),
            field("refs", FieldKind::List(Box::new(FieldKind::ItemRef))),
            field("text", FieldKind::Text),
            field("texts", FieldKind::List(Box::new(FieldKind::Text))),
        ];
        for (type_id, form) in [
            ("note", Some(("NOTE-", '4'))),
            ("e", Some(("E-", '4'))),
            ("event", Some(("EVT-", '7'))),
            ("dotted", Some(("DOT_x.", '4'))),
            ("memo", None),
        ] {
            model.types.push(ModelType {
                id: type_id.to_string(),
                fields: fields.to_vec(),
                accepted_relations: Default::default(),
                uuid_id: form.map(|(head, version)| UuidId {
                    head: head.to_string(),
                    version,
                }),
            });
        }
        model
    }

    /// ID の置き場所の契約の指摘の文。
    fn id_messages(model: &ModelSchema, type_id: &str, lines: &str, body: &str) -> Vec<String> {
        let content = format!("---\n{lines}\n---\n{body}\n");
        let docs = [loaded(type_id, "a.md", &content)];
        let found = misplaced_id(model, &docs);
        found.into_iter().map(|v| v.message).collect()
    }

    #[test]
    fn full_ids_outside_the_allowed_values_are_misplaced() {
        let model = model();
        let uc = id("UC", 2);
        for (lines, body) in [
            (String::new(), format!("# 題 {uc}")),
            (String::new(), format!("本文の{uc}を見る")),
            (String::new(), format!("`{uc}`")),
            (String::new(), format!("```\n{uc}\n```")),
            (String::new(), format!("[{uc}](a.md)")),
            (String::new(), format!("[a](x-{uc}.md)")),
            // 前後に英数字が続いても拾う。
            (String::new(), format!("x{uc}0")),
            (format!("name: {uc}"), String::new()),
            (format!("text: {uc}"), String::new()),
            (format!("texts: [{uc}]"), String::new()),
            (format!("foo: {uc}"), String::new()),
            (format!("{uc}: x"), String::new()),
            (format!("generated: {{by: {uc}}}"), String::new()),
            (format!("# {uc}"), String::new()),
            // 許す値にも書いた ID は、許す値の分だけを引く。
            (format!("derives_from: {uc} # {uc}"), String::new()),
            (format!("id: {uc}"), uc.clone()),
        ] {
            assert_eq!(
                id_messages(&model, "note", &lines, &body),
                [full_message(&uc)],
                "{lines} {body}"
            );
        }
        // item_ref は、宣言した型でだけ許す。
        assert_eq!(
            id_messages(&model, "requirement", &format!("about: {uc}"), ""),
            [full_message(&uc)]
        );
    }

    #[test]
    fn id_relations_and_item_ref_fields_may_hold_full_ids() {
        let model = model();
        let (uc, req) = (id("UC", 2), id("REQ", 1));
        for lines in [
            format!("id: \"{req}\""),
            format!("\"id\": {req}"),
            format!("derives_from: {uc}"),
            format!("derives_from:\n  - \"{uc}\"\n  - {req}"),
            format!("is_satisfied_by: [{uc}]"),
            // 型が受け付けない relation でも、モデルにあれば許す。
            format!("covers: [{uc}]\nsuperseded_by: {req}"),
            format!("about: {uc}\nrefs: [{uc}, {req}]"),
        ] {
            assert_eq!(
                id_messages(&model, "note", &lines, "# 題"),
                [""; 0],
                "{lines}"
            );
        }
    }

    #[test]
    fn ids_follow_the_format_of_each_type() {
        let model = model();
        let dotted = |rest: &str| format!("DOT_x.{rest}");
        let uuid = id("", 1)[1..].to_string();
        for found in [
            id("NOTE", 1),
            // 接頭辞の末尾が重なる型があっても、最も長い ID を 1 つだけ拾う。
            id("CASE", 1),
            id("E", 1),
            id7("EVT"),
            dotted(&uuid),
        ] {
            assert_eq!(
                id_messages(&model, "requirement", "", &found),
                [full_message(&found)]
            );
        }
        for found in [
            short("NOTE"),
            short("CASE"),
            short("EVT"),
            dotted("abcdef01"),
        ] {
            assert_eq!(
                id_messages(&model, "requirement", "", &found),
                [short_message(&found)]
            );
        }
        for ignored in [
            // version か variant の桁が、型の ID の形と違う。
            id7("REQ"),
            id("EVT", 1),
            id("REQ", 1).replace("-8000-", "-7000-"),
            id("REQ", 1).replace("-8000-", "-c000-"),
            // 大文字の 16 進と、桁の足りない UUID。
            id("REQ", 1).replace("-8000-", "-A000-"),
            id("REQ", 1)[..39].to_string(),
            // モデルに無い接頭辞と、UUID を持たない ID の形の型の接頭辞。
            id("NOSUCH", 1),
            short("NOSUCH"),
            id("MEMO", 1),
            short("MEMO"),
        ] {
            let lines = format!("text: {ignored}");
            assert_eq!(
                id_messages(&model, "requirement", &lines, &ignored),
                [""; 0],
                "{ignored}"
            );
        }
        let sequential = format!("id: MEMO-{:08}", 1);
        assert_eq!(id_messages(&model, "memo", &sequential, ""), [""; 0]);
    }

    #[test]
    fn short_ids_are_misplaced_anywhere_unless_joined_to_other_characters() {
        let model = model();
        let req = short("REQ");
        for (lines, body) in [
            // UUID の長さで切った終わりが、文字の途中になる文が続く。
            (String::new(), format!("本文の{req}を見て、続きの文を読む")),
            (String::new(), format!("[{req}_x](a.md)")),
            (String::new(), format!("{req}g")),
            (format!("id: {req}"), String::new()),
            (format!("derives_from: [{req}]"), String::new()),
            (format!("about: {req}"), String::new()),
            (format!("foo: x # {req}"), String::new()),
        ] {
            assert_eq!(
                id_messages(&model, "note", &lines, &body),
                [short_message(&req)],
                "{lines} {body}"
            );
        }
        for joined in [
            format!("X{req}"),
            format!("0{req}"),
            format!("x-{req}"),
            format!("{req}2"),
            format!("{req}F"),
            format!("{req}-foo"),
            req.replace("abc", "ABC"),
            req.replace("01", "0"),
        ] {
            assert_eq!(
                id_messages(&model, "note", "", &joined),
                [""; 0],
                "{joined}"
            );
        }
    }

    #[test]
    fn each_id_is_reported_once_with_full_ids_before_short_ids() {
        let (first, second) = (id("REQ", 1), id("UC", 1));
        let (a, b) = (short("DSG"), short("QA"));
        let lines = format!("name: {b} {second}\ntext: {second}");

        let found = id_messages(
            &model(),
            "note",
            &lines,
            &format!("{b} {a} {second} {first} {a}"),
        );

        assert_eq!(
            found,
            [
                full_message(&first),
                full_message(&second),
                short_message(&a),
                short_message(&b),
            ]
        );
    }

    /// level の導出の契約の指摘の文。
    fn level_messages(config: &Config, type_id: &str, lines: &str) -> Vec<String> {
        let content = format!("---\n{lines}\n---\n");
        let docs = [loaded(type_id, "a.md", &content)];
        let found = mismatched_risk_level(config, &docs);
        found.into_iter().map(|v| v.message).collect()
    }

    #[test]
    fn level_must_be_the_one_the_default_matrix_gives() {
        let config = prepared().config;
        for [likelihood, impact, derived] in crate::builtin::DEFAULT_RISK_MATRIX {
            for level in crate::builtin::SCORE_VALUES {
                let lines = format!("likelihood: {likelihood}\nimpact: {impact}\nlevel: {level}");
                let expected = format!(
                    "has level {level}, but the risk matrix gives {derived} for likelihood {likelihood} and impact {impact}"
                );
                let expected = (level != derived).then_some(expected);
                assert_eq!(
                    level_messages(&config, "risk", &lines),
                    Vec::from_iter(expected),
                    "{lines}"
                );
            }
        }
        // 組み込みの risk だけを調べる。
        let lines = "likelihood: high\nimpact: high\nlevel: low";
        assert_eq!(level_messages(&config, "note", lines), [""; 0]);
    }

    #[test]
    fn level_follows_the_configured_axes_and_needs_every_axis_value() {
        let texts = |values: &[&str]| values.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        let mut config = prepared().config;
        config.risk_matrix = Some(RiskMatrix {
            axes: texts(&["severity", "impact", "likelihood"]),
            rows: vec![
                texts(&["high", "low", "medium", "high"]),
                texts(&["low", "low", "medium", "low"]),
            ],
        });
        let base = "likelihood: medium\nimpact: low\nlevel: low\n";

        assert_eq!(
            level_messages(&config, "risk", &format!("{base}severity: high")),
            [
                "has level low, but the risk matrix gives high for severity high and impact low and likelihood medium"
            ]
        );
        assert_eq!(
            level_messages(&config, "risk", &format!("{base}severity: low")),
            [""; 0]
        );
        let missing = "has no severity, an axis of the risk matrix";
        for lines in [base.to_string(), format!("{base}severity: ~")] {
            assert_eq!(level_messages(&config, "risk", &lines), [missing]);
        }
    }

    fn file() -> ConfigFile {
        ConfigFile {
            path: PathBuf::from("/p/mitodoke.yaml"),
            dir: PathBuf::from("/p"),
        }
    }

    #[test]
    fn items_must_be_directly_under_a_directory_of_their_type() {
        let config = prepared().config;
        let category = config.test_categories[0].as_str();
        let requirement = "is not directly under docs/requirements, the location of its type";
        let test = "is not directly under docs/test/<category> with a category of the config file";
        let in_category = format!("test/{category}/a.md");
        let below_category = format!("test/{category}/sub/a.md");
        for (type_id, path, expected) in [
            ("requirement", "requirements/a.md", None),
            ("requirement", "requirements/sub/a.md", Some(requirement)),
            ("requirement", "design/a.md", Some(requirement)),
            ("requirement", "a.md", Some(requirement)),
            ("test_case", &in_category, None),
            ("test_condition", &in_category, None),
            ("test_case", &below_category, Some(test)),
            ("test_case", "test/a.md", Some(test)),
            ("test_condition", "test/nosuch/a.md", Some(test)),
            ("test_case", "requirements/a.md", Some(test)),
            // 置き場所を設定に持たない独自の型。
            ("note", "a.md", None),
            ("note", "notes/sub/a.md", None),
            (
                "note",
                "requirements/a.md",
                Some("is under the location of requirement"),
            ),
            (
                "note",
                "requirements/sub/a.md",
                Some("is under the location of requirement"),
            ),
            (
                "note",
                "test/a.md",
                Some("is under docs/test, which holds only test items"),
            ),
            (
                "note",
                &in_category,
                Some("is under docs/test, which holds only test items"),
            ),
        ] {
            let docs = [loaded(type_id, path, "---\nid: x\n---\n")];
            let found = misplaced_item(&file(), &config, &docs);
            let found: Vec<_> = found.iter().map(|v| v.message.as_str()).collect();
            assert_eq!(found, Vec::from_iter(expected), "{type_id} {path}");
        }
    }

    #[test]
    fn violations_follow_the_contracts_then_the_documents() {
        let lines = "status: deprecated\nlikelihood: high\nimpact: high\nlevel: low";
        let content = format!("---\n{lines}\n---\n{}\n", short("REQ"));
        let risk = |path: &str| loaded("risk", path, &content);
        let mut unread = risk("b.md");
        unread.frontmatter = None;
        let docs = [risk("c.md"), unread, risk("a.md")];

        let found = violations(&file(), &prepared().config, &model(), &docs);

        let found: Vec<_> = found.iter().map(|v| (v.contract, &v.subject)).collect();
        let (first, last) = (Subject::Document(&docs[0]), Subject::Document(&docs[2]));
        assert_eq!(
            found,
            [
                ("misplaced_id", &first),
                ("misplaced_id", &last),
                ("mismatched_risk_level", &first),
                ("mismatched_risk_level", &last),
                ("misplaced_item", &first),
                ("misplaced_item", &last),
            ]
        );
    }
}
