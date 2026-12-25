//! `supersedes` の先と、test_case の `covers` と `follows` の 2 つの契約。
//! どちらの側の item に書いた relation も同じ辺として数え、組み込みの型の item だけを調べる。

use std::collections::BTreeMap;

use super::{Violation, readable_document_violations};
use crate::builtin::{ADR, COVERS, FOLLOWS, SUPERSEDES, TEST_CASE};
use crate::load::LoadedDoc;
use crate::sara::DocGraph;

/// 2 つの契約の違反を、契約ごとに渡された文書の順で返す。
pub fn violations<'a>(docs: &'a [LoadedDoc], graph: &DocGraph) -> Vec<Violation<'a>> {
    let [supersedes, covers, follows] =
        [SUPERSEDES, COVERS, FOLLOWS].map(|relation| graph.links(relation));
    violations_of(docs, &supersedes, &covers, &follows)
}

/// 張る側と先の ID の組。
type Link = (String, String);

fn violations_of<'a>(
    docs: &'a [LoadedDoc],
    supersedes: &[Link],
    covers: &[Link],
    follows: &[Link],
) -> Vec<Violation<'a>> {
    [
        supersedes_non_deprecated_adr(docs, supersedes),
        test_case_without_covers_or_follows(docs, covers, follows),
    ]
    .concat()
}

/// 辺を、張る側の ID で先の ID の列を引ける形にする。
fn targets_by_holder(links: &[Link]) -> BTreeMap<&str, Vec<&str>> {
    let mut targets: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (from, to) in links {
        targets.entry(from).or_default().push(to);
    }
    targets
}

fn supersedes_non_deprecated_adr<'a>(
    docs: &'a [LoadedDoc],
    supersedes: &[Link],
) -> Vec<Violation<'a>> {
    let adrs = docs.iter().filter(|d| d.doc.type_id == ADR);
    let adrs: BTreeMap<&str, &LoadedDoc> = adrs.map(|d| (d.doc.id.as_str(), d)).collect();
    let targets = targets_by_holder(supersedes);
    readable_document_violations("supersedes_non_deprecated_adr", docs, |doc, _| {
        if doc.doc.type_id != ADR {
            return Vec::new();
        }
        let targets = targets.get(doc.doc.id.as_str()).into_iter().flatten();
        targets
            .filter_map(|id| adrs.get(id))
            .filter(|target| target.is_active())
            .map(|target| {
                let status = target.doc.status.as_deref().unwrap_or_default();
                let id = &target.doc.id;
                format!("supersedes {id}, whose status is {status}, not deprecated")
            })
            .collect()
    })
}

/// 先の item が無い relation はグラフの辺にならないので、文書に書いた relation も見る。
fn test_case_without_covers_or_follows<'a>(
    docs: &'a [LoadedDoc],
    covers: &[Link],
    follows: &[Link],
) -> Vec<Violation<'a>> {
    let links = [(COVERS, covers), (FOLLOWS, follows)]
        .map(|(relation, links)| (relation, targets_by_holder(links)));
    readable_document_violations("test_case_without_covers_or_follows", docs, |doc, _| {
        if doc.doc.type_id != TEST_CASE {
            return Vec::new();
        }
        let has = |relation: &str, targets: &BTreeMap<&str, Vec<&str>>| {
            targets.contains_key(doc.doc.id.as_str())
                || doc.doc.relations.iter().any(|(name, _)| name == relation)
        };
        let missing = links.iter().filter(|(name, targets)| !has(name, targets));
        missing.map(|(name, _)| format!("has no {name}")).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::Subject;
    use crate::testutil::loaded;

    fn item(type_id: &str, id: &str, status: &str) -> LoadedDoc {
        let content = format!("---\nid: {id}\nstatus: {status}\n---\n");
        loaded(type_id, &format!("{id}.md"), &content)
    }

    /// 文書に relation を書いた item。
    fn with_relations(mut item: LoadedDoc, relations: &[(&str, &str)]) -> LoadedDoc {
        item.doc.relations = links(relations);
        item
    }

    fn links(pairs: &[(&str, &str)]) -> Vec<Link> {
        let pairs = pairs.iter();
        pairs.map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    /// 違反の、契約名・文書の ID・文の組。
    fn found<'a>(found: &'a [Violation]) -> Vec<(&'a str, &'a str, &'a str)> {
        let row = |v: &'a Violation| match v.subject {
            Subject::Document(doc) => (v.contract, doc.doc.id.as_str(), v.message.as_str()),
            _ => panic!("{v:?}"),
        };
        found.iter().map(row).collect()
    }

    /// `supersedes` の辺だけを渡したときの、文書の ID と文の組。
    fn superseding(docs: &[LoadedDoc], supersedes: &[(&str, &str)]) -> Vec<(String, String)> {
        let violations = violations_of(docs, &links(supersedes), &[], &[]);
        let rows = found(&violations).into_iter().map(|(contract, id, text)| {
            assert_eq!(contract, "supersedes_non_deprecated_adr");
            (id.to_string(), text.to_string())
        });
        rows.collect()
    }

    /// 1 つの test_case の違反の文。
    fn case_messages(
        relations: &[(&str, &str)],
        covers: &[(&str, &str)],
        follows: &[(&str, &str)],
    ) -> Vec<String> {
        let docs = [with_relations(item(TEST_CASE, "C", "stable"), relations)];
        let violations = violations_of(&docs, &[], &links(covers), &links(follows));
        let rows = found(&violations).into_iter().map(|(contract, id, text)| {
            assert_eq!((contract, id), ("test_case_without_covers_or_follows", "C"));
            text.to_string()
        });
        rows.collect()
    }

    #[test]
    fn superseded_adr_must_be_deprecated() {
        for (status, violated) in [("stable", true), ("draft", true), ("deprecated", false)] {
            // 張る側の status には依らない。
            for holder in ["stable", "deprecated"] {
                let old = item(ADR, "OLD", status);
                // 古い ADR の側に superseded_by で書いた辺は、グラフの辺にだけある。
                let docs = [old, item(ADR, "NEW", holder)];

                let message = format!("supersedes OLD, whose status is {status}, not deprecated");
                let expected = violated.then(|| ("NEW".to_string(), message));
                assert_eq!(
                    superseding(&docs, &[("NEW", "OLD")]),
                    Vec::from_iter(expected),
                    "{holder} {status}"
                );
            }
        }
    }

    #[test]
    fn deprecated_adr_without_a_successor_is_not_a_violation() {
        assert_eq!(superseding(&[item(ADR, "OLD", "deprecated")], &[]), []);
    }

    #[test]
    fn only_links_between_existing_adrs_are_checked() {
        let docs = [
            item(ADR, "A", "stable"),
            item("requirement", "R", "stable"),
            item("requirement", "S", "stable"),
        ];

        let supersedes = [("A", "MISSING"), ("A", "R"), ("R", "A"), ("R", "S")];
        assert_eq!(superseding(&docs, &supersedes), []);
    }

    #[test]
    fn superseded_adrs_are_reported_in_the_order_of_their_ids() {
        let docs = ["B", "NEW", "A"].map(|id| item(ADR, id, "stable"));

        let found = superseding(&docs, &[("NEW", "A"), ("NEW", "B")]);

        let expected = ["A", "B"].map(|id| {
            let message = format!("supersedes {id}, whose status is stable, not deprecated");
            ("NEW".to_string(), message)
        });
        assert_eq!(found, expected);
    }

    #[test]
    fn test_case_needs_both_covers_and_follows() {
        let (covers, follows) = ((COVERS, "T"), (FOLLOWS, "P"));
        for (relations, expected) in [
            (&[covers, follows][..], &[][..]),
            (&[covers], &["has no follows"]),
            (&[follows], &["has no covers"]),
            (&[], &["has no covers", "has no follows"]),
        ] {
            // 文書に書いた relation だけがあり、グラフの辺が無いのは、先の item が無いときである。
            assert_eq!(case_messages(relations, &[], &[]), expected);
            // 反対の側に書いた辺は、文書の relation に無く、グラフの辺にだけある。
            let edge = |relation| match relations.contains(&relation) {
                true => vec![("C", relation.1)],
                false => vec![],
            };
            assert_eq!(case_messages(&[], &edge(covers), &edge(follows)), expected);
        }
    }

    #[test]
    fn links_of_other_items_and_other_relations_do_not_count() {
        assert_eq!(
            case_messages(&[("depends_on", "T")], &[("D", "C")], &[("D", "P")]),
            ["has no covers", "has no follows"]
        );
    }

    #[test]
    fn violations_follow_the_contracts_then_the_documents() {
        let mut unread = [item(TEST_CASE, "C3", "stable"), item(ADR, "NEW3", "stable")];
        unread.iter_mut().for_each(|d| d.frontmatter = None);
        let mut docs = vec![
            item(TEST_CASE, "C2", "deprecated"),
            item(ADR, "NEW2", "deprecated"),
            item(ADR, "OLD", "stable"),
            item(TEST_CASE, "C1", "stable"),
            item(ADR, "NEW1", "stable"),
            // 組み込みの型でない item は、2 つの relation を持たなくてよい。
            item("spec", "S", "stable"),
        ];
        docs.extend(unread);
        let supersedes = links(&["NEW1", "NEW2", "NEW3"].map(|id| (id, "OLD")));
        let covers = links(&["C1", "C2"].map(|id| (id, "T")));

        let violations = violations_of(&docs, &supersedes, &covers, &[]);

        let old = "supersedes OLD, whose status is stable, not deprecated";
        let (adr, case) = (
            "supersedes_non_deprecated_adr",
            "test_case_without_covers_or_follows",
        );
        assert_eq!(
            found(&violations),
            [
                (adr, "NEW2", old),
                (adr, "NEW1", old),
                (case, "C2", "has no follows"),
                (case, "C1", "has no follows"),
            ]
        );
    }
}
