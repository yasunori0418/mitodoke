//! テスト設計の対の JSON の契約。test_condition と、同じディレクトリの同じ slug の JSON を突き合わせる。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Subject, Violation, readable_document_violations};
use crate::builtin::{TECHNIQUE, TEST_CONDITION};
use crate::load::LoadedDoc;
use crate::test_design::{DesignFile, SUFFIX, TestDesignError};

const CONTRACT: &str = "inconsistent_test_design_json";

/// 違反を、test_condition は文書の順に、続けて対の無い JSON はパスの順に返す。
/// 同じ slug の test_condition があればその文書、無ければ JSON のファイルの違反にする。
pub fn violations<'a>(docs: &'a [LoadedDoc], designs: &[DesignFile]) -> Vec<Violation<'a>> {
    let designs = designs.iter().map(|d| (d.path.as_path(), d));
    let designs: BTreeMap<&Path, &DesignFile> = designs.collect();
    let mut found = readable_document_violations(CONTRACT, docs, |doc, _| {
        if doc.doc.type_id != TEST_CONDITION {
            return Vec::new();
        }
        let path = paired_path(doc);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let technique = doc.doc.fields.get(TECHNIQUE).map(String::as_str);
        match designs.get(path.as_path()) {
            Some(design) => paired_messages(technique, &name, design),
            None => Vec::from_iter(
                technique.map(|t| format!("has no paired {name} for its technique {t}")),
            ),
        }
    });
    let conditions = docs.iter().filter(|d| d.doc.type_id == TEST_CONDITION);
    let paired: BTreeSet<PathBuf> = conditions.map(paired_path).collect();
    let unpaired = designs.iter().filter(|(path, _)| !paired.contains(**path));
    found.extend(unpaired.flat_map(|(path, design)| {
        unpaired_messages(design)
            .into_iter()
            .map(|message| Violation {
                contract: CONTRACT,
                subject: Subject::File(path.to_path_buf()),
                message,
                upstreams: Vec::new(),
            })
    }));
    found
}

/// test_condition と同じディレクトリの、同じ slug の JSON のパス。
fn paired_path(doc: &LoadedDoc) -> PathBuf {
    let path = doc.doc.root.join(&doc.doc.path);
    let mut name = path.file_stem().unwrap_or_default().to_os_string();
    name.push(SUFFIX);
    path.with_file_name(name)
}

/// 同じ slug の test_condition がある JSON の違反の文。JSON として読めなければ、その違反だけにする。
fn paired_messages(technique: Option<&str>, name: &str, design: &DesignFile) -> Vec<String> {
    let (written, problem) = match &design.design {
        Ok(design) => (Some(design.technique()), None),
        Err(error @ TestDesignError::Shape { technique, .. }) => {
            (technique.as_deref(), Some(problem_of(error)))
        }
        Err(error @ TestDesignError::NotJson { .. }) => {
            return vec![format!("has a paired {name} that {}", problem_of(error))];
        }
    };
    let pairing = match (technique, written) {
        (None, _) => Some(format!("has a paired {name} but no technique")),
        (Some(technique), Some(written)) if technique != written => Some(format!(
            "has technique {technique}, but {name} has {written}"
        )),
        (Some(_), _) => None,
    };
    let problem = problem.map(|p| format!("has a paired {name} that {p}"));
    pairing.into_iter().chain(problem).collect()
}

/// 同じ slug の test_condition が無い JSON の違反の文。
fn unpaired_messages(design: &DesignFile) -> Vec<String> {
    let orphan = "has no test_condition of the same slug in its directory".to_string();
    match &design.design {
        Ok(_) => vec![orphan],
        Err(error @ TestDesignError::Shape { .. }) => vec![orphan, problem_of(error)],
        Err(error @ TestDesignError::NotJson { .. }) => vec![problem_of(error)],
    }
}

fn problem_of(error: &TestDesignError) -> String {
    match error {
        TestDesignError::NotJson { message } => format!("is not JSON: {message}"),
        TestDesignError::Shape { message, .. } => format!("does not match the schema: {message}"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use super::*;
    use crate::test_design;
    use crate::testutil::loaded;

    const TABLE: &str = r#"{"technique":"decision_table","conditions":["a"],"actions":["x"],"rules":[{"when":{"a":"Y"},"then":["x"]}]}"#;

    /// `docs/test/general/<slug>.md` の item。
    fn item(type_id: &str, slug: &str, technique: Option<&str>) -> LoadedDoc {
        let technique = technique.map(|t| format!("technique: {t}\n"));
        let lines = technique.unwrap_or_default();
        let content = format!("---\nid: {slug}\n{lines}---\n");
        loaded(type_id, &format!("test/general/{slug}.md"), &content)
    }

    fn design(slug: &str, content: Result<&str, TestDesignError>) -> DesignFile {
        DesignFile {
            path: PathBuf::from(format!("/p/docs/test/general/{slug}{SUFFIX}")),
            design: content.map(|text| test_design::parse(text.as_bytes()).unwrap()),
        }
    }

    fn not_json() -> Result<&'static str, TestDesignError> {
        let message = "broken".to_string();
        Err(TestDesignError::NotJson { message })
    }

    fn shape(technique: Option<&str>) -> Result<&'static str, TestDesignError> {
        Err(TestDesignError::Shape {
            technique: technique.map(str::to_string),
            message: "wrong".to_string(),
        })
    }

    /// 違反の、文書の ID か JSON のパスと、文の組。
    fn found(docs: &[LoadedDoc], designs: &[DesignFile]) -> Vec<(String, String)> {
        let row = |v: Violation| {
            assert_eq!(v.contract, "inconsistent_test_design_json");
            let subject = match v.subject {
                Subject::Document(doc) => doc.doc.id.clone(),
                Subject::File(path) => path.display().to_string(),
                Subject::Value(value) => panic!("{value}"),
                Subject::TestAsset(resource) => panic!("{resource}"),
            };
            (subject, v.message)
        };
        violations(docs, designs).into_iter().map(row).collect()
    }

    /// slug が `a` の test_condition と JSON の組の、違反の文。どれも文書の違反であることを確かめる。
    fn paired(technique: Option<&str>, content: Result<&str, TestDesignError>) -> Vec<String> {
        let docs = [item(TEST_CONDITION, "a", technique)];
        let rows = found(&docs, &[design("a", content)]).into_iter();
        rows.map(|(subject, message)| {
            assert_eq!(subject, "a");
            message
        })
        .collect()
    }

    #[test]
    fn matching_pair_and_condition_without_technique_are_not_violations() {
        assert_eq!(paired(Some("decision_table"), Ok(TABLE)), [""; 0]);
        assert_eq!(found(&[item(TEST_CONDITION, "a", None)], &[]), []);
    }

    #[test]
    fn file_names_that_are_not_utf8_are_paired() {
        let mut doc = item(TEST_CONDITION, "a", Some("decision_table"));
        doc.doc.path = PathBuf::from("test/general").join(OsStr::from_bytes(b"\xff.md"));
        let mut json = design("a", Ok(TABLE));
        let name = OsStr::from_bytes(b"\xff.test-design.json");
        json.path.set_file_name(name);

        assert_eq!(found(&[doc], &[json]), []);
    }

    #[test]
    fn technique_without_a_paired_json_is_a_violation() {
        let docs = [item(TEST_CONDITION, "a", Some("cfd"))];
        let message = "has no paired a.test-design.json for its technique cfd";
        assert_eq!(found(&docs, &[]), [("a".to_string(), message.to_string())]);
    }

    #[test]
    fn problems_of_a_pair_are_reported_on_the_document() {
        let table = Some("decision_table");
        let no_technique = "has a paired a.test-design.json but no technique";
        let mismatch = "has technique cfd, but a.test-design.json has decision_table";
        let schema = "has a paired a.test-design.json that does not match the schema: wrong";
        for (technique, content, expected) in [
            (None, Ok(TABLE), &[no_technique][..]),
            (Some("cfd"), Ok(TABLE), &[mismatch]),
            (table, shape(table), &[schema]),
            // JSON の technique が文字列でなければ、比べない。
            (table, shape(None), &[schema]),
            (Some("cfd"), shape(table), &[mismatch, schema]),
            (None, shape(None), &[no_technique, schema]),
        ] {
            assert_eq!(paired(technique, content), expected, "{technique:?}");
        }
    }

    #[test]
    fn json_that_cannot_be_read_is_the_only_violation() {
        for technique in [Some("cfd"), None] {
            assert_eq!(
                paired(technique, not_json()),
                ["has a paired a.test-design.json that is not JSON: broken"]
            );
        }
        let path = "/p/docs/test/general/a.test-design.json".to_string();
        let message = "is not JSON: broken".to_string();
        assert_eq!(found(&[], &[design("a", not_json())]), [(path, message)]);
    }

    #[test]
    fn json_without_a_test_condition_of_its_slug_and_directory_is_reported_on_the_file() {
        let mut elsewhere = item(TEST_CONDITION, "a", None);
        elsewhere.doc.path = PathBuf::from("test/other/a.md");
        let docs = [elsewhere, item("test_case", "a", None)];

        let found = found(&docs, &[design("b", shape(None)), design("a", Ok(TABLE))]);

        let orphan = "has no test_condition of the same slug in its directory";
        let expected = [
            ("a", orphan),
            ("b", orphan),
            ("b", "does not match the schema: wrong"),
        ]
        .map(|(slug, message)| {
            let path = format!("/p/docs/test/general/{slug}.test-design.json");
            (path, message.to_string())
        });
        assert_eq!(found, expected);
    }

    #[test]
    fn condition_whose_frontmatter_was_not_read_is_not_checked_but_keeps_its_pair() {
        let mut unread = item(TEST_CONDITION, "a", Some("cfd"));
        unread.frontmatter = None;
        let docs = [unread];
        assert_eq!(found(&docs, &[design("a", Ok(TABLE))]), []);
        assert_eq!(found(&docs, &[]), []);
    }

    #[test]
    fn violations_of_documents_come_before_those_of_files() {
        let docs = ["z", "y"].map(|slug| item(TEST_CONDITION, slug, Some("cfd")));

        let found = found(&docs, &[design("a", Ok(TABLE))]);

        let subjects: Vec<_> = found.iter().map(|(subject, _)| subject.as_str()).collect();
        assert_eq!(
            subjects,
            ["z", "y", "/p/docs/test/general/a.test-design.json"]
        );
    }
}
