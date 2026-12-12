//! frontmatter の層。frontmatter を YAML として読み、OKF のキーとすべてのキーの名前を返す。

use std::fmt;

use serde_yaml::Value;

/// frontmatter を開き、閉じる行。行の前後の空白は区切りの判定に含めない。
const DELIMITER: &str = "---";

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
    /// 開きの `---` のあとに閉じの `---` が無い。
    Unclosed,
    /// 区切りの中が、キーを持つ YAML の mapping として読めない。
    Yaml { message: String },
}

impl fmt::Display for FrontmatterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unclosed => f.write_str("frontmatter に閉じの `---` が無い"),
            Self::Yaml { message } => write!(f, "frontmatter を YAML として読めない: {message}"),
        }
    }
}

impl std::error::Error for FrontmatterError {}

/// 文書の文字列から frontmatter の YAML の部分を返す。1 行目が `---` でなければ `None` を返す。
pub fn split(content: &str) -> Result<Option<&str>, FrontmatterError> {
    let mut lines = content.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Ok(None);
    };
    if first.trim() != DELIMITER {
        return Ok(None);
    }
    let start = first.len();
    let mut offset = start;
    for line in lines {
        if line.trim() == DELIMITER {
            return Ok(Some(&content[start..offset]));
        }
        offset += line.len();
    }
    Err(FrontmatterError::Unclosed)
}

/// 文書の frontmatter を読む。frontmatter の無い文書は、キーを 1 つも持たない結果を返す。
pub fn read(content: &str) -> Result<Frontmatter, FrontmatterError> {
    let Some(yaml) = split(content)? else {
        return Ok(Frontmatter::default());
    };
    let value: Value = serde_yaml::from_str(yaml).map_err(|e| FrontmatterError::Yaml {
        message: e.to_string(),
    })?;
    let mapping = match value {
        Value::Null => return Ok(Frontmatter::default()),
        Value::Mapping(mapping) => mapping,
        _ => {
            return Err(FrontmatterError::Yaml {
                message: "トップレベルが mapping でない".to_string(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sara;

    const WITH: &str = "---\nid: \"REQ-001\"\n---\n# 本文\n";
    const WITHOUT: &str = "# 本文\n";
    const UNCLOSED: &str = "---\nid: \"REQ-001\"\n# 本文\n";
    const SPACED: &str = "  ---\t\nid: \"REQ-001\"\n --- \n# 本文\n";

    #[test]
    fn split_agrees_with_has_frontmatter() {
        for content in [WITH, WITHOUT, UNCLOSED, SPACED] {
            let has = !matches!(split(content), Ok(None));

            assert_eq!(has, sara::has_frontmatter(content), "{content:?}");
        }
    }

    #[test]
    fn split_returns_yaml_between_delimiters() {
        assert_eq!(split(WITH), Ok(Some("id: \"REQ-001\"\n")));
        assert_eq!(split(SPACED), Ok(Some("id: \"REQ-001\"\n")));
        assert_eq!(split("---\r\nid: x\r\n---\r\n"), Ok(Some("id: x\r\n")));
        assert_eq!(split("---\n---"), Ok(Some("")));
        assert_eq!(split(WITHOUT), Ok(None));
        assert_eq!(split(UNCLOSED), Err(FrontmatterError::Unclosed));
    }

    #[test]
    fn read_returns_okf_keys_and_all_key_names() {
        let content = "---\nid: \"REQ-001\"\ngenerated:\n  by: \"a\"\n  at: \"2026-12-01T09:00:00+09:00\"\nverified: []\nstale_after: \"2027-01-01T00:00:00+09:00\"\nsources:\n  - \"https://example.com\"\nundeclared: 1\n---\n";

        let fm = read(content).unwrap();

        assert_eq!(
            fm.keys,
            [
                "id",
                "generated",
                "verified",
                "stale_after",
                "sources",
                "undeclared"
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
}
