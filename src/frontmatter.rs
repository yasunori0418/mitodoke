//! frontmatter の層。frontmatter を YAML として読んで OKF のキーとすべてのキーの名前を返し、
//! `generated` と `verified` の entry の文字列を作る。区切りの切り出しは sara-core を呼ぶモジュールに任せる。

use std::fmt;

use serde_yaml::Value;

use crate::sara::{self, BlockError};

/// 読んだ frontmatter。OKF のキーの値は型を問わず YAML の値のまま持つ。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frontmatter {
    pub generated: Option<Value>,
    pub verified: Option<Value>,
    pub stale_after: Option<Value>,
    pub sources: Option<Value>,
    /// frontmatter のすべてのキーの名前。書かれた順に並ぶ。
    pub keys: Vec<String>,
}

/// frontmatter を読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontmatterError {
    /// 先頭の空白を除いて `---` で始まるが、1 行目が前後の空白を除いて `---` だけの行でない。
    MisplacedOpening,
    /// 開きの `---` のあとに閉じの `---` が無い。
    Unclosed,
    /// 区切りの中を YAML として解析できない、またはトップレベルが mapping でない。
    Yaml { message: String },
    /// 区切りの切り出しで、sara-core が上の 2 つの区切りの誤りのほかの誤りを返した。
    Extract { message: String },
}

impl fmt::Display for FrontmatterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MisplacedOpening => {
                f.write_str("the opening `---` of the frontmatter is not alone on the first line")
            }
            Self::Unclosed => f.write_str("the closing `---` of the frontmatter is missing"),
            Self::Yaml { message } => write!(f, "cannot read the frontmatter as YAML: {message}"),
            Self::Extract { message } => write!(f, "cannot extract the frontmatter: {message}"),
        }
    }
}

impl std::error::Error for FrontmatterError {}

/// 文書の frontmatter を読む。frontmatter の無い文書は、キーを 1 つも持たない結果を返す。
pub fn read(content: &str) -> Result<Frontmatter, FrontmatterError> {
    let block = sara::frontmatter_block(content).map_err(|e| match e {
        BlockError::MisplacedOpening => FrontmatterError::MisplacedOpening,
        BlockError::Unclosed => FrontmatterError::Unclosed,
        BlockError::Other { message } => FrontmatterError::Extract { message },
    })?;
    let Some(yaml) = block else {
        return Ok(Frontmatter::default());
    };
    let value: Value = serde_yaml::from_str(&yaml).map_err(|e| FrontmatterError::Yaml {
        message: e.to_string(),
    })?;
    let mapping = match value {
        Value::Null => return Ok(Frontmatter::default()),
        Value::Mapping(mapping) => mapping,
        _ => {
            return Err(FrontmatterError::Yaml {
                message: "the top level is not a mapping".to_string(),
            });
        }
    };
    let mut fm = Frontmatter::default();
    for (key, value) in mapping {
        let name = key_name(&key);
        match name.as_str() {
            "generated" => fm.generated = Some(value),
            "verified" => fm.verified = Some(value),
            "stale_after" => fm.stale_after = Some(value),
            "sources" => fm.sources = Some(value),
            _ => {}
        }
        fm.keys.push(name);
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

    #[test]
    fn read_distinguishes_misplaced_opening_and_unclosed() {
        assert_eq!(read(UNCLOSED), Err(FrontmatterError::Unclosed));
        assert_eq!(read(LEADING_BLANK), Err(FrontmatterError::MisplacedOpening));
        assert_eq!(read(SPACED).unwrap().keys, ["id"]);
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
            fm.keys,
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
    fn read_rejects_unreadable_yaml() {
        for content in [
            "---\nid: [\n---\n",
            "---\n- REQ-001\n---\n",
            "---\nid: a\nid: b\n---\n",
        ] {
            let result = read(content);

            assert!(
                matches!(result, Err(FrontmatterError::Yaml { .. })),
                "{content:?}: {result:?}"
            );
        }
        assert_eq!(read(UNCLOSED), Err(FrontmatterError::Unclosed));
    }

    #[test]
    fn read_without_frontmatter_has_no_keys() {
        assert_eq!(read(WITHOUT), Ok(Frontmatter::default()));
        assert_eq!(read("---\n---\n"), Ok(Frontmatter::default()));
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
        assert_eq!(fm.keys, ["id", "type", "generated", "status", "verified"]);
        assert!(patched.contains("id: \"REQ-001\"  # 行末のコメント\n"));
        assert!(patched.contains("\n# 列 0 のコメント\n"));
        assert!(patched.ends_with("---\n# 本文\n"));
    }
}
