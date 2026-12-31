//! frontmatter の層。frontmatter を YAML として読んで OKF のキーと、すべてのキーの名前と値を返し、
//! `generated` と `verified` の entry の文字列を作る。区切りの切り出しは sara-core を呼ぶモジュールに任せる。

use std::ops::Range;

use serde_yaml::{Mapping, Value};

use crate::sara::{self, BlockError};

/// 読んだ frontmatter。OKF のキーの値は型を問わず YAML の値のまま持つ。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frontmatter {
    pub generated: Option<Value>,
    pub verified: Option<Value>,
    pub stale_after: Option<Value>,
    pub sources: Option<Value>,
    /// frontmatter のすべてのキーの名前と値。書かれた順に並ぶ。
    pub entries: Vec<(String, Value)>,
    /// 区切りの間の文字列。YAML のコメントを含む。
    pub raw: String,
}

/// frontmatter を読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FrontmatterError {
    /// frontmatter の YAML の部分を切り出せない。
    #[error(transparent)]
    Block(#[from] BlockError),
    /// 区切りの中を YAML として解析できない。
    #[error("cannot read the frontmatter as YAML: {message}")]
    Yaml { message: String },
    /// YAML としては読めたが、トップレベルが mapping でない。
    #[error("cannot read the frontmatter as YAML: the top level is not a mapping")]
    NotMapping,
}

/// 文書の frontmatter を読む。frontmatter の無い文書は、キーを 1 つも持たない結果を返す。
pub fn read(content: &str) -> Result<Frontmatter, FrontmatterError> {
    let block = sara::frontmatter_block(content)?;
    let Some(yaml) = block else {
        return Ok(Frontmatter::default());
    };
    let value: Value = serde_yaml::from_str(&yaml).map_err(|e| FrontmatterError::Yaml {
        message: e.to_string(),
    })?;
    let mapping = match value {
        Value::Null => Mapping::new(),
        Value::Mapping(mapping) => mapping,
        _ => return Err(FrontmatterError::NotMapping),
    };
    let mut fm = Frontmatter {
        raw: yaml,
        ..Frontmatter::default()
    };
    for (key, value) in mapping {
        let name = key_name(&key);
        match name.as_str() {
            "generated" => fm.generated = Some(value.clone()),
            "verified" => fm.verified = Some(value.clone()),
            "stale_after" => fm.stale_after = Some(value.clone()),
            "sources" => fm.sources = Some(value.clone()),
            _ => {}
        }
        fm.entries.push((name, value));
    }
    Ok(fm)
}

/// キーの名前。文字列でないキーは YAML に書いた形の文字列にする。
fn key_name(key: &Value) -> String {
    match key {
        Value::String(s) => s.clone(),
        other => serde_yaml::to_string(other)
            .map(|s| s.trim_end().to_string())
            .unwrap_or_default(),
    }
}

/// `generated.by` に使えない値。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GeneratedByError {
    #[error("is empty")]
    Empty,
    #[error("has a double quote, a backslash or a line break")]
    Forbidden,
}

/// `generated.by` に使える値かを確かめる。空の値と、二重引用符・バックスラッシュ・改行を含む値だけを拒む。
pub fn check_generated_by(by: &str) -> Result<(), GeneratedByError> {
    if by.is_empty() {
        Err(GeneratedByError::Empty)
    } else if by.contains(['"', '\\', '\n', '\r']) {
        Err(GeneratedByError::Forbidden)
    } else {
        Ok(())
    }
}

/// `generated` の entry を、`key:` の行と値の行を改行で区切った文字列で返す。
pub fn generated_entry(by: &str, at: &str) -> String {
    format!("generated:\n  by: {}\n  at: {}", quote(by), quote(at))
}

/// `verified` の entry を、要素（`by` と `at` の組）の並びのとおりに返す。
pub fn verified_entry(entries: &[(&str, &str)]) -> String {
    if entries.is_empty() {
        return "verified: []".to_string();
    }
    let elements: String = entries
        .iter()
        .map(|(by, at)| format!("\n  - by: {}\n    at: {}", quote(by), quote(at)))
        .collect();
    format!("verified:{elements}")
}

/// `verified` の entry に人の確認を書けない形。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VerifiedFormError {
    /// 要素のあるインラインの形。
    #[error("has a verified written inline")]
    Inline,
    #[error("has a verified that is not a list")]
    NotList,
    /// ブロックのリストの中のインラインの要素。番号は 0 から数える。
    #[error("has a verified[{index}] written inline")]
    InlineElement { index: usize },
    /// 行の書き換えで扱えないほかの形。
    #[error("has a verified that cannot be updated line by line")]
    Unsupported,
}

/// いまの `verified` の entry に、`by` の確認を `at` の時刻で書いた entry を返す。
/// `by` が一致する最後の要素の `at` の値だけを替え、一致する要素が無ければ末尾に足す。ほかの行は変えない。
pub fn record_verification(
    entry: Option<&str>,
    by: &str,
    at: &str,
) -> Result<String, VerifiedFormError> {
    let Some(entry) = entry else {
        return Ok(verified_entry(&[(by, at)]));
    };
    let mut expected = verified_elements(entry)?;
    let lines: Vec<&str> = entry.split('\n').collect();
    let updated = if expected.is_empty() {
        first_verification(&lines, by, at)?
    } else {
        let (indent, starts) = element_starts(&lines, expected.len())?;
        let same_by = |e: &Value| e.get("by").and_then(Value::as_str) == Some(by);
        match expected.iter().rposition(same_by) {
            Some(n) => {
                let end = starts.get(n + 1).copied().unwrap_or(lines.len());
                let (index, line) = replaced_at(&lines, starts[n]..end, at)
                    .ok_or(VerifiedFormError::Unsupported)?;
                expected[n]["at"] = Value::from(at);
                let mut lines = lines;
                lines[index] = &line;
                lines.join("\n")
            }
            None => {
                let pad = " ".repeat(indent);
                expected.push(verification(by, at));
                format!(
                    "{entry}\n{pad}- by: {}\n{pad}  at: {}",
                    quote(by),
                    quote(at)
                )
            }
        }
    };
    if expected.is_empty() {
        expected.push(verification(by, at));
    }
    // 行の書き換えで扱えない形は、読み直した値が期待と違うことで見つける。
    if verified_elements(&updated) == Ok(expected) {
        Ok(updated)
    } else {
        Err(VerifiedFormError::Unsupported)
    }
}

fn verification(by: &str, at: &str) -> Value {
    let pairs = [("by", by), ("at", at)].map(|(k, v)| (Value::from(k), Value::from(v)));
    Value::Mapping(Mapping::from_iter(pairs))
}

/// `verified` の entry を YAML として読み、要素を返す。null は要素が無いものとする。
/// 末尾の複数行の値が、後ろに行を足しても同じ値になるように、改行を補って読む。
fn verified_elements(entry: &str) -> Result<Vec<Value>, VerifiedFormError> {
    let mapping: Mapping =
        serde_yaml::from_str(&format!("{entry}\n")).map_err(|_| VerifiedFormError::Unsupported)?;
    match mapping.get("verified") {
        Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Sequence(elements)) => Ok(elements.clone()),
        Some(_) => Err(VerifiedFormError::NotList),
        None => Err(VerifiedFormError::Unsupported),
    }
}

/// null か空のリストの entry を、要素 1 つのブロックの形にする。YAML のコメントは残す。
fn first_verification(lines: &[&str], by: &str, at: &str) -> Result<String, VerifiedFormError> {
    if lines[1..].iter().any(|line| has_content(line)) {
        return Err(VerifiedFormError::Unsupported);
    }
    let comment = lines[0].find('#').map_or("", |start| {
        let before = lines[0][..start].trim_end().len();
        &lines[0][before..]
    });
    let comments: String = lines[1..].iter().map(|line| format!("\n{line}")).collect();
    let written = verified_entry(&[(by, at)]);
    let elements = written.strip_prefix("verified:").unwrap_or(&written);
    Ok(format!("verified:{comment}{comments}{elements}"))
}

/// 空白とコメントのほかの文字を持つ行か。
fn has_content(line: &str) -> bool {
    let text = line.trim_start();
    !text.is_empty() && !text.starts_with('#')
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// ブロックの形のリストの、要素の `-` の字下げと、要素ごとの最初の行の番号を返す。
fn element_starts(lines: &[&str], count: usize) -> Result<(usize, Vec<usize>), VerifiedFormError> {
    let head = lines[0].split_once(':').map_or("", |(_, value)| value);
    let first = lines[1..].iter().find(|line| has_content(line));
    let value = if has_content(head) {
        Some(&head)
    } else {
        first
    };
    if value.is_some_and(|v| v.trim_start().starts_with('[')) {
        return Err(VerifiedFormError::Inline);
    }
    let Some(first) = first.filter(|_| !has_content(head)) else {
        return Err(VerifiedFormError::Unsupported);
    };
    let indent = indent_of(first);
    let is_start = |line: &str| {
        let text = line[indent_of(line)..].strip_prefix('-');
        indent_of(line) == indent && text.is_some_and(|t| t.is_empty() || t.starts_with(' '))
    };
    let starts: Vec<usize> = (1..lines.len()).filter(|i| is_start(lines[*i])).collect();
    if starts.len() != count {
        return Err(VerifiedFormError::Unsupported);
    }
    for (index, start) in starts.iter().enumerate() {
        let own = &lines[*start][indent + 1..];
        let mut texts = std::iter::once(&own).chain(&lines[start + 1..]);
        if texts
            .find(|text| has_content(text))
            .is_some_and(|text| text.trim_start().starts_with('{'))
        {
            return Err(VerifiedFormError::InlineElement { index });
        }
    }
    Ok((indent, starts))
}

/// 要素の行の範囲から `at` の行を探し、値だけを替えた行をその番号と一緒に返す。扱えない形なら `None` を返す。
fn replaced_at(lines: &[&str], element: Range<usize>, at: &str) -> Option<(usize, String)> {
    let start = element.start;
    let blank_dash = lines[start].replacen('-', " ", 1);
    let text = |i: usize| if i == start { &blank_dash } else { lines[i] };
    let column = element
        .clone()
        .map(text)
        .find(|line| has_content(line))
        .map(indent_of)?;
    let index = element.clone().find(|i| {
        let line = text(*i);
        indent_of(line) == column && line[column..].starts_with("at: ")
    })?;
    let line = lines[index];
    let value = line[column + 3..].trim_start();
    let tail = &value[scalar_len(value)?..];
    let comment = tail.trim_start();
    let ends = comment.is_empty() || (comment.starts_with('#') && comment.len() < tail.len());
    let kept = &line[..line.len() - value.len()];
    ends.then(|| (index, format!("{kept}{}{tail}", quote(at))))
}

/// 行の先頭にある、引用符で囲んだ値か数字で始まる素の値の長さ。1 行で終わらない値とほかの形では `None` を返す。
fn scalar_len(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    match chars.next()?.1 {
        '"' => loop {
            match chars.next()? {
                (_, '\\') => drop(chars.next()),
                (end, '"') => return Some(end + 1),
                _ => {}
            }
        },
        '\'' => text[1..].find('\'').map(|end| end + 2),
        '0'..='9' => {
            let end = text.find(" #").unwrap_or(text.len());
            Some(text[..end].trim_end().len())
        }
        _ => None,
    }
}

/// YAML の二重引用符の文字列にする。制御文字に加え、YAML が行区切りに読む文字と、
/// YAML が文書に置くことを許さない文字も escape する。
fn quote(s: &str) -> String {
    let mut quoted = String::with_capacity(s.len() + 2);
    quoted.push('"');
    for c in s.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '\r' => quoted.push_str("\\r"),
            c if c.is_control()
                || matches!(
                    c,
                    '\u{2028}' | '\u{2029}' | '\u{FEFF}' | '\u{FFFE}' | '\u{FFFF}'
                ) =>
            {
                quoted.push_str(&format!("\\u{:04X}", u32::from(c)))
            }
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sara;

    const WITHOUT: &str = "# 本文\n";
    const UNCLOSED: &str = "---\nid: \"REQ-001\"\n# 本文\n";
    const SPACED: &str = "  ---\t\nid: \"REQ-001\"\n --- \n# 本文\n";
    const LEADING_BLANK: &str = "\n---\nid: \"REQ-001\"\n---\n";

    fn keys(fm: &Frontmatter) -> Vec<&str> {
        fm.entries.iter().map(|(k, _)| k.as_str()).collect()
    }

    #[test]
    fn read_keeps_every_value_and_the_raw_block_with_comments() {
        let fm = read("---\nid: x # REQ-1\ncovers: [a]\n---\n").unwrap();

        assert_eq!(fm.raw, "id: x # REQ-1\ncovers: [a]");
        assert_eq!(fm.entries[1].1, Value::Sequence(vec![Value::from("a")]));
    }

    #[test]
    fn read_distinguishes_misplaced_opening_and_unclosed() {
        assert_eq!(read(UNCLOSED), Err(BlockError::Unclosed.into()));
        assert_eq!(
            read(LEADING_BLANK),
            Err(BlockError::MisplacedOpening.into())
        );
        assert_eq!(keys(&read(SPACED).unwrap()), ["id"]);
    }

    #[test]
    fn read_last_block_scalar_has_no_trailing_newline() {
        let fm = read("---\nid: x\nsources: |\n  a\n---\n# 本文\n").unwrap();

        assert_eq!(fm.sources, Some(Value::from("a")));
    }

    #[test]
    fn read_returns_okf_keys_and_all_key_names() {
        let content = "---\nid: \"REQ-001\"\ngenerated:\n  by: \"a\"\n  at: \"2026-12-01T09:00:00+09:00\"\nverified: []\nstale_after: \"2027-01-01T00:00:00+09:00\"\nsources:\n  - \"https://example.com\"\nundeclared: 1\n7: x\ntrue: y\n---\n";

        let fm = read(content).unwrap();

        assert_eq!(
            keys(&fm),
            [
                "id",
                "generated",
                "verified",
                "stale_after",
                "sources",
                "undeclared",
                "7",
                "true"
            ]
        );
        let generated: Value =
            serde_yaml::from_str("by: \"a\"\nat: \"2026-12-01T09:00:00+09:00\"").unwrap();
        assert_eq!(fm.generated, Some(generated));
        assert_eq!(fm.verified, Some(Value::Sequence(vec![])));
        assert_eq!(
            fm.stale_after,
            Some(Value::from("2027-01-01T00:00:00+09:00"))
        );
        assert_eq!(
            fm.sources,
            Some(Value::Sequence(vec![Value::from("https://example.com")]))
        );
    }

    #[test]
    fn read_keeps_okf_values_of_any_shape() {
        let fm = read("---\ngenerated: \"x\"\nverified: 3\n---\n").unwrap();

        assert_eq!(fm.generated, Some(Value::from("x")));
        assert_eq!(fm.verified, Some(Value::from(3)));
    }

    #[test]
    fn read_rejects_top_level_that_is_not_a_mapping() {
        assert_eq!(
            read("---\n- REQ-001\n---\n"),
            Err(FrontmatterError::NotMapping)
        );
        assert_eq!(
            FrontmatterError::NotMapping.to_string(),
            "cannot read the frontmatter as YAML: the top level is not a mapping"
        );
    }

    #[test]
    fn other_block_error_names_the_extraction() {
        let error = FrontmatterError::from(BlockError::Other {
            message: "reason".to_string(),
        });

        assert_eq!(error.to_string(), "cannot extract the frontmatter: reason");
    }

    #[test]
    fn read_rejects_unreadable_yaml() {
        for content in ["---\nid: [\n---\n", "---\nid: a\nid: b\n---\n"] {
            let result = read(content);

            assert!(
                matches!(result, Err(FrontmatterError::Yaml { .. })),
                "{content:?}: {result:?}"
            );
        }
        assert_eq!(read(UNCLOSED), Err(BlockError::Unclosed.into()));
    }

    #[test]
    fn read_without_frontmatter_has_no_keys() {
        assert_eq!(read(WITHOUT), Ok(Frontmatter::default()));
        assert_eq!(read("---\n---\n"), Ok(Frontmatter::default()));
    }

    #[test]
    fn check_generated_by_rejects_only_empty_quote_backslash_and_line_breaks() {
        assert_eq!(check_generated_by(""), Err(GeneratedByError::Empty));
        for by in ["a\"b", "a\\b", "a\nb", "a\rb"] {
            assert_eq!(
                check_generated_by(by),
                Err(GeneratedByError::Forbidden),
                "{by:?}"
            );
        }
        for by in ["claude-code/x", " ", "a\tb", "human:a # b", "a'b"] {
            assert_eq!(check_generated_by(by), Ok(()), "{by:?}");
        }
    }

    #[test]
    fn generated_entry_writes_by_and_at() {
        assert_eq!(
            generated_entry("claude-code/x", "2026-12-12T09:00:00+09:00"),
            "generated:\n  by: \"claude-code/x\"\n  at: \"2026-12-12T09:00:00+09:00\""
        );
    }

    #[test]
    fn verified_entry_writes_each_element() {
        assert_eq!(
            verified_entry(&[
                ("human:a", "2026-12-01T09:00:00+09:00"),
                ("human:b", "2026-12-12T09:00:00+09:00")
            ]),
            "verified:\n  - by: \"human:a\"\n    at: \"2026-12-01T09:00:00+09:00\"\n  - by: \"human:b\"\n    at: \"2026-12-12T09:00:00+09:00\""
        );
        assert_eq!(verified_entry(&[]), "verified: []");
    }

    #[test]
    fn entries_escape_quotes_and_control_characters() {
        let by = "a\"b\\c\nd\te\rf\u{7}g \u{2028} h \u{2029}--- i\u{FEFF}j\u{FFFE}k\u{FFFF}l\u{7F}m \u{85} n";
        let at = "\"2026\"";
        let content = format!(
            "---\n{}\n{}\n---\n",
            generated_entry(by, at),
            verified_entry(&[(by, at)])
        );

        let fm = read(&content).unwrap();

        let generated = fm.generated.unwrap();
        assert_eq!(generated["by"], Value::from(by));
        assert_eq!(generated["at"], Value::from(at));
        let verified = fm.verified.unwrap();
        assert_eq!(verified[0]["by"], Value::from(by));
        assert_eq!(verified[0]["at"], Value::from(at));
    }

    const COMMENTED: &str = "---\nid: \"REQ-001\"  # 行末のコメント\ntype: requirement\n# 列 0 のコメント\ngenerated:\n  by: \"old\"\n  at: \"2026-11-01T09:00:00+09:00\"\nstatus: draft\n---\n# 本文\n";

    #[test]
    fn entries_patched_by_sara_read_back() {
        let edits = [
            sara::Edit::Set {
                key: "generated".to_string(),
                entry: generated_entry("claude-code/x", "2026-12-12T09:00:00+09:00"),
            },
            sara::Edit::Set {
                key: "verified".to_string(),
                entry: verified_entry(&[("human:a", "2026-12-12T10:00:00+09:00")]),
            },
        ];

        let patched = sara::patch(COMMENTED, &edits, std::path::Path::new("req.md")).unwrap();
        let fm = read(&patched).unwrap();

        let generated: Value =
            serde_yaml::from_str("by: \"claude-code/x\"\nat: \"2026-12-12T09:00:00+09:00\"")
                .unwrap();
        let verified: Value =
            serde_yaml::from_str("- by: \"human:a\"\n  at: \"2026-12-12T10:00:00+09:00\"").unwrap();
        assert_eq!(fm.generated, Some(generated));
        assert_eq!(fm.verified, Some(verified));
        assert_eq!(keys(&fm), ["id", "type", "generated", "status", "verified"]);
        assert!(patched.contains("id: \"REQ-001\"  # 行末のコメント\n"));
        assert!(patched.contains("\n# 列 0 のコメント\n"));
        assert!(patched.ends_with("---\n# 本文\n"));
    }

    const NEW_AT: &str = "2027-01-01T09:00:00+09:00";

    fn record(entry: &str) -> Result<String, VerifiedFormError> {
        record_verification(Some(entry), "human:a", NEW_AT)
    }

    #[test]
    fn record_verification_starts_a_block_list_and_keeps_comments() {
        let element = format!("  - by: \"human:a\"\n    at: \"{NEW_AT}\"");

        let absent = record_verification(None, "human:a", NEW_AT).unwrap();

        assert_eq!(absent, format!("verified:\n{element}"));
        for (entry, kept) in [
            ("verified:", "verified:"),
            ("verified: null", "verified:"),
            ("verified: ~  # まだ", "verified:  # まだ"),
            ("verified: []", "verified:"),
            ("verified: [ ] # a\n  # b", "verified: # a\n  # b"),
        ] {
            assert_eq!(record(entry), Ok(format!("{kept}\n{element}")), "{entry}");
        }
    }

    #[test]
    fn record_verification_replaces_only_the_time_of_the_last_element_of_the_actor() {
        for entry in [
            "verified:\n  - by: \"human:a\"\n    at: \"{}\"",
            "verified: # c\n- by: human:a\n  at: '{}'  # 行末\n  note: x\n# d\n- by: human:ab\n  at: 'z'",
            "verified:\n  - by: \"human:a\"\n    at: \"1\"\n  - at: {}  # 行末\n    by: 'human:a'\n  - by: b\n    at: 2",
            "verified:\n    -   note:\n          at: \"1\"\n        at:   {}\n        by: \"human\\x3Aa\"",
            "verified:\n  -\n    # c\n    by: human:a\n    at: \"{}\"\n  # d",
        ] {
            let old = entry.replace("{}", "2026-01-01T09:00:00Z");
            let quoted = format!("\"{NEW_AT}\"");
            let new = ["\"{}\"", "'{}'", "{}"]
                .into_iter()
                .find(|value| entry.contains(value))
                .map(|value| entry.replace(value, &quoted));

            assert_eq!(record(&old).ok(), new, "{entry}");
        }
    }

    #[test]
    fn record_verification_appends_with_the_indent_of_the_elements() {
        for (entry, pad) in [
            ("verified:\n  - by: \"human:ab\"\n    at: \"1\"", "  "),
            ("verified:\n- by: a\n  at: 1\n  tags:\n  - x", ""),
            (
                "verified:\n    - by: a\n      note: |\n        - by: human:a\n          at: 1",
                "    ",
            ),
        ] {
            let expected = format!("{entry}\n{pad}- by: \"human:a\"\n{pad}  at: \"{NEW_AT}\"");

            assert_eq!(record(entry), Ok(expected), "{entry}");
        }
    }

    #[test]
    fn record_verification_rejects_forms_it_cannot_keep() {
        use VerifiedFormError::{Inline, InlineElement, NotList, Unsupported};
        for (entry, error, message) in [
            (
                "verified: [{by: human:a, at: 1}]",
                Inline,
                "has a verified written inline",
            ),
            (
                "verified: # c\n  [{by: human:a, at: 1}]",
                Inline,
                "has a verified written inline",
            ),
            (
                "verified: human:a",
                NotList,
                "has a verified that is not a list",
            ),
            (
                "verified:\n  by: human:a\n  at: 1",
                NotList,
                "has a verified that is not a list",
            ),
            (
                "verified:\n  - by: b\n    at: 1\n  - {by: human:a, at: 1}",
                InlineElement { index: 1 },
                "has a verified[1] written inline",
            ),
            (
                "verified:\n  -\n    {by: b, at: 1}",
                InlineElement { index: 0 },
                "has a verified[0] written inline",
            ),
        ] {
            assert_eq!(record(entry), Err(error.clone()), "{entry}");
            assert_eq!(error.to_string(), message);
        }
        for entry in [
            "verified: [\n  ]",
            "verified: &v\n  - by: b\n    at: 1",
            "verified:\n  - by: human:a\n    at: \"2026-01-01\n      x\"",
            "verified:\n  - by: human:a\n    at: &t \"1\"\n    old: *t",
            "verified:\n  - by: human:a\n    at: >-\n      1",
            "verified:\n  - by: human:a\n    \"at\": 1",
            "verified:\n  - by: human:a",
            "verified:\n  - by: b\n    at: *t",
        ] {
            assert_eq!(record(entry), Err(Unsupported), "{entry}");
        }
        assert_eq!(
            Unsupported.to_string(),
            "has a verified that cannot be updated line by line"
        );
    }
}
