//! frontmatter の形、宣言の無いキー、OKF のキーの形と値、OKF に重ねる制約の 4 つの契約。
//! item 1 つを、モデルの型の定義と現在時刻だけで判定する。値が null のキーをキーが無いのと同じに扱うのは、
//! 宣言のあるキーに限る。

use serde_yaml::{Mapping, Value};

use super::{Violation, readable_document_violations};
use crate::builtin::{OKF_KEYS, SARA_KEYS, STALE_AFTER};
use crate::frontmatter::{self, Frontmatter};
use crate::load::LoadedDoc;
use crate::sara::{FieldKind, ModelSchema, ModelType};
use crate::time::{self, Timestamp};

/// 4 つの契約の違反を、契約ごとに渡された文書の順で返す。
pub fn violations<'a>(
    model: &ModelSchema,
    now: &Timestamp,
    docs: &'a [LoadedDoc],
) -> Vec<Violation<'a>> {
    [
        malformed_frontmatter(model, docs),
        undeclared_frontmatter_key(model, docs),
        invalid_okf_key(model, now, docs),
        okf_constraint_violation(docs),
    ]
    .concat()
}

fn type_of<'a>(model: &'a ModelSchema, doc: &LoadedDoc) -> &'a ModelType {
    model
        .of(&doc.doc.type_id)
        .expect("type of a loaded item is in the model")
}

/// 値が null でなければ返す。
fn given(value: Option<&Value>) -> Option<&Value> {
    value.filter(|v| !v.is_null())
}

fn is_list_of_strings(value: &Value) -> bool {
    let values = value.as_sequence();
    values.is_some_and(|values| values.iter().all(Value::is_string))
}

/// `verified` の要素と、指摘の文で名指す位置。リストでなければ空になる。
fn verified_elements(fm: &Frontmatter) -> Vec<(String, &Value)> {
    let elements = fm.verified.as_ref().and_then(Value::as_sequence);
    let elements = elements.into_iter().flatten().enumerate();
    elements
        .map(|(n, element)| (format!("verified[{n}]"), element))
        .collect()
}

/// `generated` と `verified` の要素のうち mapping のものを、書かれた順に返す。
fn provenance(fm: &Frontmatter) -> Vec<(String, &Mapping)> {
    let values = fm
        .entries
        .iter()
        .flat_map(|(key, value)| match key.as_str() {
            "generated" => vec![(key.clone(), value)],
            "verified" => verified_elements(fm),
            _ => Vec::new(),
        });
    values
        .filter_map(|(place, value)| Some((place, value.as_mapping()?)))
        .collect()
}

fn malformed_frontmatter<'a>(model: &ModelSchema, docs: &'a [LoadedDoc]) -> Vec<Violation<'a>> {
    readable_document_violations("malformed_frontmatter", docs, |doc, fm| {
        let mut messages = Vec::new();
        if given(fm.generated.as_ref()).is_some_and(|v| !v.is_mapping()) {
            messages.push("has a generated that is not a mapping".to_string());
        }
        for (place, element) in verified_elements(fm) {
            if !element.is_mapping() {
                messages.push(format!("has a {place} that is not a mapping"));
            }
        }
        for (place, record) in provenance(fm) {
            for (key, value) in record {
                if let Some(key @ ("by" | "at")) = key.as_str()
                    && !value.is_null()
                    && !value.is_string()
                {
                    messages.push(format!("has a {place}.{key} that is not a string"));
                }
            }
        }
        messages.extend(mistyped_values(type_of(model, doc), fm));
        messages
    })
}

/// 宣言の型と合わない値の指摘を、値が 1 つのフィールド、リストのフィールド、relation の順に返す。
fn mistyped_values(item_type: &ModelType, fm: &Frontmatter) -> Vec<String> {
    let (mut single, mut lists, mut relations) = (Vec::new(), Vec::new(), Vec::new());
    let entries = fm.entries.iter().filter(|(_, value)| !value.is_null());
    for (key, value) in entries {
        // `stale_after` は invalid_okf_key が見る。
        let field = item_type.fields.iter().find(|f| f.name == *key);
        match field.filter(|f| f.name != STALE_AFTER).map(|f| &f.kind) {
            Some(FieldKind::List(_)) if !is_list_of_strings(value) => {
                lists.push(format!("has a {key} that is not a list of strings"));
            }
            Some(FieldKind::Text | FieldKind::Date | FieldKind::ItemRef | FieldKind::Enum(_))
                if !value.is_string() =>
            {
                single.push(format!("has a {key} that is not a string"));
            }
            _ => {}
        }
        if item_type.accepted_relations.contains(key)
            && !value.is_string()
            && !is_list_of_strings(value)
        {
            relations.push(format!(
                "has a {key} that is not an item ID or a list of item IDs"
            ));
        }
    }
    [single, lists, relations].concat()
}

fn undeclared_frontmatter_key<'a>(
    model: &ModelSchema,
    docs: &'a [LoadedDoc],
) -> Vec<Violation<'a>> {
    readable_document_violations("undeclared_frontmatter_key", docs, |doc, fm| {
        let item_type = type_of(model, doc);
        let declared = |key: &str| {
            SARA_KEYS.contains(&key)
                || OKF_KEYS.contains(&key)
                || item_type.fields.iter().any(|f| f.name == key)
                || item_type.accepted_relations.contains(key)
        };
        let undeclared = fm.entries.iter().filter(|(key, _)| !declared(key));
        undeclared
            .map(|(key, _)| format!("has the undeclared key {key}"))
            .collect()
    })
}

fn invalid_okf_key<'a>(
    model: &ModelSchema,
    now: &Timestamp,
    docs: &'a [LoadedDoc],
) -> Vec<Violation<'a>> {
    readable_document_violations("invalid_okf_key", docs, |doc, fm| {
        let (mut unread, mut later) = (Vec::new(), Vec::new());
        for (place, record) in provenance(fm) {
            match record.get("at").and_then(Value::as_str).map(time::parse) {
                Some(Err(reason)) => unread.push(format!("has a {place}.at that is {reason}")),
                Some(Ok(at)) if at.is_after(now) => {
                    later.push(format!("has a {place}.at later than the current time"));
                }
                _ => {}
            }
        }
        let mut messages = [unread, later].concat();
        for (place, element) in verified_elements(fm) {
            if element.get("by").and_then(Value::as_str) == Some("") {
                messages.push(format!("has an empty {place}.by"));
            }
        }
        messages.extend(invalid_stale_after(type_of(model, doc), fm));
        messages.extend(invalid_sources(fm));
        messages
    })
}

fn invalid_stale_after(item_type: &ModelType, fm: &Frontmatter) -> Option<String> {
    let value = given(fm.stale_after.as_ref())?;
    let Some(text) = value.as_str() else {
        return Some("has a stale_after that is not a string".to_string());
    };
    let mut fields = item_type.fields.iter();
    // 必須の値が空の文字列なら、invalid_metadata だけに数える。
    if text.is_empty() && fields.any(|f| f.name == STALE_AFTER && f.required) {
        return None;
    }
    let reason = time::parse(text).err()?;
    Some(format!("has a stale_after that is {reason}"))
}

fn invalid_sources(fm: &Frontmatter) -> Vec<String> {
    let Some(sources) = given(fm.sources.as_ref()) else {
        return Vec::new();
    };
    let Some(sources) = sources.as_sequence() else {
        return vec!["has a sources that is not a list".to_string()];
    };
    let (mut elements, mut resources) = (Vec::new(), Vec::new());
    let (mut not_strings, mut unread) = (Vec::new(), Vec::new());
    for (n, source) in sources.iter().enumerate() {
        let Some(source) = source.as_mapping() else {
            elements.push(format!("has a sources[{n}] that is not a mapping"));
            continue;
        };
        if !source.get("resource").is_some_and(Value::is_string) {
            resources.push(format!("has a sources[{n}] without a resource string"));
        }
        for (key, value) in source_times(source) {
            match value.as_str().map(time::parse) {
                None => not_strings.push(format!("has a sources[{n}].{key} that is not a string")),
                Some(Err(reason)) => {
                    unread.push(format!("has a sources[{n}].{key} that is {reason}"));
                }
                Some(Ok(_)) => {}
            }
        }
    }
    [elements, resources, not_strings, unread].concat()
}

/// `sources` の要素が持つ時刻を、キーの綴りと組にして書かれた順に返す。mapping でない `usage_window` は見ない。
fn source_times(source: &Mapping) -> Vec<(String, &Value)> {
    let mut times = Vec::new();
    for (key, value) in source {
        match key.as_str() {
            Some("last_modified") => times.push(("last_modified".to_string(), value)),
            Some("usage_window") => {
                for (key, value) in value.as_mapping().into_iter().flatten() {
                    if let Some(key @ ("from" | "to")) = key.as_str() {
                        times.push((format!("usage_window.{key}"), value));
                    }
                }
            }
            _ => {}
        }
    }
    times.retain(|(_, value)| !value.is_null());
    times
}

fn okf_constraint_violation(docs: &[LoadedDoc]) -> Vec<Violation<'_>> {
    readable_document_violations("okf_constraint_violation", docs, |_, fm| {
        let missing = |place: &str, record: &Value| {
            let keys = ["by", "at"].into_iter();
            keys.filter(|key| record.is_mapping() && given(record.get(key)).is_none())
                .map(|key| format!("has no {place}.{key}"))
                .collect::<Vec<_>>()
        };
        let generated = given(fm.generated.as_ref());
        let mut messages = match generated {
            Some(generated) => missing("generated", generated),
            None => vec!["has no generated".to_string()],
        };
        if given(fm.verified.as_ref()).is_some_and(|v| !v.is_sequence()) {
            messages.push("has a verified that is not a list".to_string());
        }
        for (place, element) in verified_elements(fm) {
            messages.extend(missing(&place, element));
        }
        let by = generated.and_then(|g| g.get("by")).and_then(Value::as_str);
        if let Some(Err(reason)) = by.map(frontmatter::check_generated_by) {
            messages.push(format!("has a generated.by that {reason}"));
        }
        messages
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::Subject;
    use crate::sara::{self, FieldSchema};
    use crate::testutil::{loaded, prepared};

    const NOW: &str = "2026-12-10T00:00:00Z";
    const GENERATED: &str = "generated: {by: a, at: \"2026-12-01T00:00:00Z\"}\n";
    const FORMAT: &str = "not a timestamp of the form YYYY-MM-DDTHH:MM:SS with an optional fraction and Z, +hh:mm or -hh:mm";
    const RANGE: &str = "not an existing date and time";

    /// 初期の設定のモデルに、値の種類ごとのフィールドを 1 つずつ持つ独自の型 `note` を足したもの。
    fn model() -> ModelSchema {
        let mut model = sara::model_schema_from(&prepared().model_yaml);
        let field = |name: &str, kind| FieldSchema {
            name: name.to_string(),
            required: false,
            kind,
            placeholder: None,
        };
        model.types.push(ModelType {
            id: "note".to_string(),
            fields: vec![
                field("text", FieldKind::Text),
                field("due", FieldKind::Date),
                field("about", FieldKind::ItemRef),
                field("level", FieldKind::Enum(vec!["high".to_string()])),
                field("refs", FieldKind::List(Box::new(FieldKind::ItemRef))),
            ],
            accepted_relations: Default::default(),
            uuid_id: None,
        });
        model
    }

    fn doc(type_id: &str, lines: &str) -> LoadedDoc {
        let content = format!("---\nid: x\ntype: {type_id}\nname: n\n{lines}---\n");
        loaded(type_id, "a.md", &content)
    }

    fn found(model: &ModelSchema, docs: &[LoadedDoc]) -> Vec<(&'static str, String)> {
        let found = violations(model, &time::parse(NOW).unwrap(), docs);
        found.into_iter().map(|v| (v.contract, v.message)).collect()
    }

    /// 型と frontmatter の行の組のそれぞれで、渡した契約の指摘 1 つだけが出ることを確かめる。
    fn assert_each(contract: &'static str, cases: &[(&str, &str, &str)]) {
        let model = model();
        for (type_id, lines, message) in cases {
            let found = found(&model, &[doc(type_id, lines)]);
            assert_eq!(found, [(contract, message.to_string())], "{lines}");
        }
    }

    /// 正しい `generated` の後ろに行を足した item で、`assert_each` と同じことを確かめる。
    fn assert_each_added(contract: &'static str, cases: &[(&str, &str, &str)]) {
        let lines = cases.iter().map(|c| format!("{GENERATED}{}\n", c.1));
        let lines: Vec<_> = lines.collect();
        let cases = cases.iter().zip(&lines);
        let cases: Vec<_> = cases.map(|(c, l)| (c.0, l.as_str(), c.2)).collect();
        assert_each(contract, &cases);
    }

    #[test]
    fn allowed_forms_are_not_violations() {
        let model = model();
        for (type_id, lines) in [
            ("requirement", "description: d"),
            // 宣言のあるキーの null は、必須でないキーなら無いのと同じになる。
            (
                "requirement",
                "verified: ~\nsources: ~\nstale_after: ~\nrisk_exempt: ~\nderives_from: ~",
            ),
            ("requirement", "verified: []\nsources: []\nderives_from: []"),
            // 宣言した relation と、張り先に宣言された relation の逆向きの名前。文字列 1 つでも列でもよい。
            ("requirement", "derives_from: y\nis_satisfied_by: [y, z]"),
            ("test_condition", "is_covered_by: y"),
            ("adr", "superseded_by: [y]"),
            // 型が宣言していない OKF のキー。
            (
                "ubiquitous_term",
                "avoid: [a]\nstale_after: \"2026-12-01T00:00:00.5+09:00\"",
            ),
            // 現在時刻と同じ時刻、generated.at より前の時刻、小数の秒、定義に無いキー、generated.by だけが拒む文字。
            (
                "requirement",
                "verified:\n  - {by: 'b\"\\', at: \"2026-12-10T09:00:00+09:00\", note: 1}\n  - {by: b, at: \"2026-11-01T00:00:00.25Z\"}",
            ),
            (
                "requirement",
                "sources:\n  - {resource: \"\", title: 5, last_modified: ~, usage_window: 5}\n  - {resource: r, last_modified: \"2027-01-01T00:00:00Z\", usage_window: {from: ~, to: \"2026-12-01T00:00:00Z\", x: 1}}",
            ),
            // 空の必須の値は invalid_metadata が数える。
            ("solution", "stale_after: \"\""),
            // 独自の date と item_ref は書式を見ない。
            (
                "note",
                "text: t\ndue: someday\nabout: nothing\nlevel: high\nrefs: [a]",
            ),
        ] {
            let lines = format!("{GENERATED}{lines}\n");
            assert_eq!(found(&model, &[doc(type_id, &lines)]), [], "{lines}");
        }
        let same = format!("generated: {{by: a, at: \"{NOW}\", from: 1}}\n");
        assert_eq!(found(&model, &[doc("requirement", &same)]), []);
    }

    #[test]
    fn malformed_provenance_is_reported() {
        assert_each(
            "malformed_frontmatter",
            &[
                (
                    "requirement",
                    "generated: 5\n",
                    "has a generated that is not a mapping",
                ),
                (
                    "requirement",
                    "generated: {by: 5, at: \"2026-12-01T00:00:00Z\"}\n",
                    "has a generated.by that is not a string",
                ),
                (
                    "requirement",
                    "generated: {by: a, at: 2026}\n",
                    "has a generated.at that is not a string",
                ),
            ],
        );
        let at = "at: \"2026-12-01T00:00:00Z\"";
        assert_each_added(
            "malformed_frontmatter",
            &[
                (
                    "requirement",
                    &format!("verified: [{{by: a, {at}}}, x]"),
                    "has a verified[1] that is not a mapping",
                ),
                (
                    "requirement",
                    "verified: [~]",
                    "has a verified[0] that is not a mapping",
                ),
                (
                    "requirement",
                    &format!("verified: [{{by: [a], {at}}}]"),
                    "has a verified[0].by that is not a string",
                ),
                (
                    "requirement",
                    "verified: [{by: a, at: 5}]",
                    "has a verified[0].at that is not a string",
                ),
            ],
        );
    }

    #[test]
    fn values_that_do_not_fit_the_declared_type_are_malformed() {
        let single = |key: &str| format!("has a {key} that is not a string");
        let relation =
            |key: &str| format!("has a {key} that is not an item ID or a list of item IDs");
        assert_each_added(
            "malformed_frontmatter",
            &[
                ("requirement", "risk_exempt: 5", &single("risk_exempt")),
                ("test_condition", "technique: [cfd]", &single("technique")),
                ("note", "text: {a: b}", &single("text")),
                ("note", "due: 2026", &single("due")),
                ("note", "about: true", &single("about")),
                ("note", "level: 1", &single("level")),
                (
                    "ubiquitous_term",
                    "avoid: a",
                    "has a avoid that is not a list of strings",
                ),
                (
                    "ubiquitous_term",
                    "avoid: [a, ~]",
                    "has a avoid that is not a list of strings",
                ),
                (
                    "note",
                    "refs: [1]",
                    "has a refs that is not a list of strings",
                ),
                ("requirement", "derives_from: 5", &relation("derives_from")),
                (
                    "requirement",
                    "derives_from: [y, ~]",
                    &relation("derives_from"),
                ),
                (
                    "requirement",
                    "is_satisfied_by: {a: b}",
                    &relation("is_satisfied_by"),
                ),
            ],
        );
    }

    #[test]
    fn keys_not_accepted_by_the_type_are_undeclared() {
        assert_each_added(
            "undeclared_frontmatter_key",
            &[
                ("requirement", "foo: x", "has the undeclared key foo"),
                ("requirement", "7: x", "has the undeclared key 7"),
                // 値が null のキー。値を書かないキーも null になる。
                ("requirement", "foo: ~", "has the undeclared key foo"),
                ("requirement", "foo:", "has the undeclared key foo"),
                // ほかの型だけで宣言されたフィールドと relation。
                (
                    "requirement",
                    "technique: 5",
                    "has the undeclared key technique",
                ),
                (
                    "requirement",
                    "covers: [y]",
                    "has the undeclared key covers",
                ),
                (
                    "requirement",
                    "supersedes: [y]",
                    "has the undeclared key supersedes",
                ),
                (
                    "test_case",
                    "is_covered_by: y",
                    "has the undeclared key is_covered_by",
                ),
            ],
        );
    }

    #[test]
    fn times_and_empty_verified_actor_are_invalid_okf_keys() {
        let verified = |at: &str| format!("{GENERATED}verified: [{{by: b, at: \"{at}\"}}]\n");
        let generated = |at: &str| format!("generated: {{by: a, at: \"{at}\"}}\n");
        let unread = |place: &str, reason: &str| format!("has a {place}.at that is {reason}");
        let later = |place: &str| format!("has a {place}.at later than the current time");
        let (day, second) = ("2026-02-30T00:00:00Z", "2026-12-10T00:00:01Z");
        for (lines, message) in [
            (generated(""), unread("generated", FORMAT)),
            (generated("2026-12-01"), unread("generated", FORMAT)),
            (generated(day), unread("generated", RANGE)),
            (generated(second), later("generated")),
            (
                verified("2026-12-01T00:00:00"),
                unread("verified[0]", FORMAT),
            ),
            (verified(day), unread("verified[0]", RANGE)),
            (verified(second), later("verified[0]")),
        ] {
            assert_each("invalid_okf_key", &[("requirement", &lines, &message)]);
        }
        assert_each_added(
            "invalid_okf_key",
            &[(
                "requirement",
                "verified: [{by: \"\", at: \"2026-12-01T00:00:00Z\"}]",
                "has an empty verified[0].by",
            )],
        );
    }

    #[test]
    fn stale_after_must_be_a_timestamp() {
        let unread = |reason: &str| format!("has a stale_after that is {reason}");
        assert_each_added(
            "invalid_okf_key",
            &[
                (
                    "requirement",
                    "stale_after: 2099",
                    "has a stale_after that is not a string",
                ),
                ("requirement", "stale_after: \"\"", &unread(FORMAT)),
                ("solution", "stale_after: \" \"", &unread(FORMAT)),
                ("solution", "stale_after: 2099-01-01", &unread(FORMAT)),
                ("adr", "stale_after: 2099-02-30T00:00:00Z", &unread(RANGE)),
            ],
        );
    }

    #[test]
    fn sources_need_a_resource_and_readable_times() {
        let unread = |key: &str, reason: &str| format!("has a sources[0].{key} that is {reason}");
        let no_resource = "has a sources[0] without a resource string";
        assert_each_added(
            "invalid_okf_key",
            &[
                (
                    "requirement",
                    "sources: {resource: r}",
                    "has a sources that is not a list",
                ),
                (
                    "requirement",
                    "sources: [{resource: r}, r]",
                    "has a sources[1] that is not a mapping",
                ),
                ("requirement", "sources: [{title: t}]", no_resource),
                ("requirement", "sources: [{resource: ~}]", no_resource),
                ("requirement", "sources: [{resource: 5}]", no_resource),
                (
                    "requirement",
                    "sources: [{resource: r, last_modified: 2026}]",
                    &unread("last_modified", "not a string"),
                ),
                (
                    "requirement",
                    "sources: [{resource: r, usage_window: {from: 5}}]",
                    &unread("usage_window.from", "not a string"),
                ),
                (
                    "requirement",
                    "sources: [{resource: r, usage_window: {to: [a]}}]",
                    &unread("usage_window.to", "not a string"),
                ),
                (
                    "requirement",
                    "sources: [{resource: r, last_modified: 2026-12-01}]",
                    &unread("last_modified", FORMAT),
                ),
                (
                    "requirement",
                    "sources: [{resource: r, usage_window: {from: \"\"}}]",
                    &unread("usage_window.from", FORMAT),
                ),
                (
                    "requirement",
                    "sources: [{resource: r, usage_window: {to: \"2026-02-30T00:00:00Z\"}}]",
                    &unread("usage_window.to", RANGE),
                ),
            ],
        );
    }

    #[test]
    fn missing_provenance_and_rejected_generated_by_violate_the_constraints() {
        let at = "at: \"2026-12-01T00:00:00Z\"";
        let by = |value: &str| format!("generated: {{by: {value}, {at}}}\n");
        let verified = |element: &str| format!("{GENERATED}verified: {element}\n");
        let forbidden = "has a generated.by that has a double quote, a backslash or a line break";
        for (lines, message) in [
            (String::new(), "has no generated"),
            ("generated: ~\n".to_string(), "has no generated"),
            (format!("generated: {{{at}}}\n"), "has no generated.by"),
            (by("~"), "has no generated.by"),
            ("generated: {by: a}\n".to_string(), "has no generated.at"),
            (
                "generated: {by: a, at: ~}\n".to_string(),
                "has no generated.at",
            ),
            (
                verified(&format!("{{by: a, {at}}}")),
                "has a verified that is not a list",
            ),
            (verified("a"), "has a verified that is not a list"),
            (verified(&format!("[{{{at}}}]")), "has no verified[0].by"),
            (
                verified(&format!("[{{by: ~, {at}}}]")),
                "has no verified[0].by",
            ),
            (verified("[{by: a}]"), "has no verified[0].at"),
            (verified("[{by: a, at: ~}]"), "has no verified[0].at"),
            (by("\"\""), "has a generated.by that is empty"),
            (by("'a\"b'"), forbidden),
            (by("'a\\b'"), forbidden),
            (by("\"a\\nb\""), forbidden),
            (by("\"a\\rb\""), forbidden),
        ] {
            assert_each(
                "okf_constraint_violation",
                &[("requirement", &lines, message)],
            );
        }
    }

    #[test]
    fn violations_of_one_document_follow_the_kinds_then_the_written_order() {
        let lines = "derives_from: 5
verified:
  - {at: 5, by: 5}
  - x
  - {at: \"2026-12-11T00:00:00Z\", by: \"\"}
  - {at: \"\", by: b}
  - {}
risk_exempt: 5
generated: {at: x, by: \"\"}
stale_after: 5
sources:
  - {usage_window: {to: x, from: 5}, last_modified: x}
  - x
b: 1
a: 1
";
        let expected = [
            (
                "malformed_frontmatter",
                vec![
                    "has a verified[1] that is not a mapping".to_string(),
                    "has a verified[0].at that is not a string".to_string(),
                    "has a verified[0].by that is not a string".to_string(),
                    "has a risk_exempt that is not a string".to_string(),
                    "has a derives_from that is not an item ID or a list of item IDs".to_string(),
                ],
            ),
            (
                "undeclared_frontmatter_key",
                vec![
                    "has the undeclared key b".to_string(),
                    "has the undeclared key a".to_string(),
                ],
            ),
            (
                "invalid_okf_key",
                vec![
                    format!("has a verified[3].at that is {FORMAT}"),
                    format!("has a generated.at that is {FORMAT}"),
                    "has a verified[2].at later than the current time".to_string(),
                    "has an empty verified[2].by".to_string(),
                    "has a stale_after that is not a string".to_string(),
                    "has a sources[1] that is not a mapping".to_string(),
                    "has a sources[0] without a resource string".to_string(),
                    "has a sources[0].usage_window.from that is not a string".to_string(),
                    format!("has a sources[0].usage_window.to that is {FORMAT}"),
                    format!("has a sources[0].last_modified that is {FORMAT}"),
                ],
            ),
            (
                "okf_constraint_violation",
                vec![
                    "has no verified[4].by".to_string(),
                    "has no verified[4].at".to_string(),
                    "has a generated.by that is empty".to_string(),
                ],
            ),
        ];
        let expected: Vec<_> = expected
            .into_iter()
            .flat_map(|(contract, messages)| messages.into_iter().map(move |m| (contract, m)))
            .collect();

        assert_eq!(found(&model(), &[doc("requirement", lines)]), expected);
    }

    #[test]
    fn deprecated_documents_are_checked_and_unread_ones_are_not() {
        let mut unread = doc("requirement", "foo: 1\n");
        unread.frontmatter = None;
        let docs = [
            doc("requirement", "status: deprecated\nfoo: 1\n"),
            unread,
            doc("note", "foo: 1\n"),
        ];

        let model = model();
        let found = violations(&model, &time::parse(NOW).unwrap(), &docs);

        let found: Vec<_> = found.iter().map(|v| (v.contract, &v.subject)).collect();
        let (first, last) = (Subject::Document(&docs[0]), Subject::Document(&docs[2]));
        assert_eq!(
            found,
            [
                ("undeclared_frontmatter_key", &first),
                ("undeclared_frontmatter_key", &last),
                ("okf_constraint_violation", &first),
                ("okf_constraint_violation", &last),
            ]
        );
    }
}
