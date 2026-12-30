//! test_case とテスト資産の 1:1 と、テスト資産の重複の 2 つの契約。
//! 除外を当てる前の一覧を受け、有効な test_case だけを数える。

use std::collections::{BTreeMap, BTreeSet};

use super::{Subject, Violation, readable_document_violations};
use crate::builtin::{RESOURCE, TEST_CASE};
use crate::config::{Config, ConfigFile};
use crate::inventory::TestAsset;
use crate::load::LoadedDoc;

const ONE_TO_ONE: &str = "test_asset_not_one_to_one";

/// 1:1、重複の順に違反を返す。1:1 の中は、一覧の順の資産、渡された順の文書、設定ファイルの順にする。
pub fn violations<'a>(
    file: &ConfigFile,
    config: &Config,
    docs: &'a [LoadedDoc],
    assets: &[TestAsset],
) -> Vec<Violation<'a>> {
    [
        test_asset_not_one_to_one(file, config, docs, assets),
        duplicate_test_asset(assets),
    ]
    .concat()
}

fn test_asset_not_one_to_one<'a>(
    file: &ConfigFile,
    config: &Config,
    docs: &'a [LoadedDoc],
    assets: &[TestAsset],
) -> Vec<Violation<'a>> {
    let listed: BTreeSet<&str> = assets.iter().map(|a| a.resource.as_str()).collect();
    let exclusions = config.test_asset_exclusions.iter();
    let exclusions: Vec<&str> = exclusions.map(|e| e.resource.as_str()).collect();
    let excluded: BTreeSet<&str> = exclusions.iter().copied().collect();
    // 資産識別子ごとの、その資産を指す有効な test_case の ID。
    let mut cases: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for doc in docs {
        if let Some(resource) = active_resource(doc) {
            cases.entry(resource).or_default().insert(&doc.doc.id);
        }
    }

    let unlinked = assets.iter().map(|asset| asset.resource.as_str());
    let unlinked = unlinked.filter(|r| !excluded.contains(r) && !cases.contains_key(r));
    let unlinked = unlinked.map(|resource| Violation {
        contract: ONE_TO_ONE,
        subject: Subject::TestAsset(resource.to_string()),
        message: "has no active test_case".to_string(),
        upstreams: Vec::new(),
    });
    let documents = readable_document_violations(ONE_TO_ONE, docs, |doc, _| {
        let Some(resource) = active_resource(doc) else {
            return Vec::new();
        };
        let has = format!("has the resource `{resource}`, which");
        let missing = !listed.contains(resource);
        let missing = missing.then(|| format!("{has} is not in the test asset inventory"));
        let others = cases.get(resource).into_iter().flatten().copied();
        let others: Vec<&str> = others.filter(|id| *id != doc.doc.id).collect();
        let shared = !others.is_empty();
        let shared = shared.then(|| format!("{has} {} also has", others.join(", ")));
        missing.into_iter().chain(shared).collect()
    });
    let unlisted = exclusions.iter().filter(|r| !listed.contains(**r));
    let unlisted =
        unlisted.map(|r| format!("excludes `{r}`, which is not in the test asset inventory"));
    let linked = exclusions.iter().filter_map(|r| {
        let ids = Vec::from_iter(cases.get(r)?.iter().copied()).join(", ");
        Some(format!("excludes `{r}`, which {ids} has as its resource"))
    });
    let mismatched = unlisted.chain(linked).map(|message| Violation {
        contract: ONE_TO_ONE,
        subject: Subject::File(file.path.clone()),
        message,
        upstreams: Vec::new(),
    });
    unlinked.chain(documents).chain(mismatched).collect()
}

/// 有効な test_case の `resource`。ほかの item なら `None` を返す。
fn active_resource(doc: &LoadedDoc) -> Option<&str> {
    let counted = doc.doc.type_id == TEST_CASE && doc.is_active();
    let resource = counted.then(|| doc.doc.fields.get(RESOURCE))??;
    Some(resource)
}

fn duplicate_test_asset<'a>(assets: &[TestAsset]) -> Vec<Violation<'a>> {
    let duplicated = assets.iter().filter(|asset| asset.sources.len() > 1);
    let violation = |asset: &TestAsset| {
        let sources = asset.sources.iter().map(ToString::to_string);
        Violation {
            contract: "duplicate_test_asset",
            subject: Subject::TestAsset(asset.resource.clone()),
            message: format!("is listed by {}", Vec::from_iter(sources).join(", ")),
            upstreams: Vec::new(),
        }
    };
    duplicated.map(violation).collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::config::TestAssetExclusion;
    use crate::inventory::Source;
    use crate::outturn::{Strength, Target};
    use crate::testutil::{loaded, prepared};

    /// `resource` を持つ item。ファイル名は ID と同じにする。
    fn item(type_id: &str, id: &str, status: &str, resource: &str) -> LoadedDoc {
        let content = format!("---\nid: {id}\nstatus: {status}\nresource: {resource}\n---\n");
        loaded(type_id, &format!("test/general/{id}.md"), &content)
    }

    fn case(id: &str, resource: &str) -> LoadedDoc {
        item(TEST_CASE, id, "stable", resource)
    }

    fn deprecated(id: &str, resource: &str) -> LoadedDoc {
        item(TEST_CASE, id, "deprecated", resource)
    }

    fn list(index: usize) -> Source {
        let path = PathBuf::from(format!("/p/{index}.tsv"));
        Source::File { index, path }
    }

    fn asset(resource: &str, sources: &[Source]) -> TestAsset {
        TestAsset {
            resource: resource.to_string(),
            kind: "unit".to_string(),
            tests: vec!["x".to_string(), "y".to_string()],
            sources: sources.to_vec(),
        }
    }

    /// 出どころ 1 つから出た資産の一覧。
    fn assets(resources: &[&str]) -> Vec<TestAsset> {
        let listed = resources.iter().map(|r| asset(r, &[list(0)]));
        listed.collect()
    }

    /// 違反の、契約名と対象と文の組。対象は資産識別子か、文書の ID か、ファイルのパスで表す。
    fn found(
        excluded: &[&str],
        docs: &[LoadedDoc],
        assets: &[TestAsset],
    ) -> Vec<(&'static str, String, String)> {
        let dir = PathBuf::from("/p");
        let path = dir.join("mitodoke.yaml");
        let mut config = prepared().config;
        let exclusion = |resource: &&str| TestAssetExclusion {
            resource: resource.to_string(),
            reason: "r".to_string(),
        };
        config.test_asset_exclusions = excluded.iter().map(exclusion).collect();
        let row = |v: Violation| {
            let subject = match v.subject {
                Subject::TestAsset(resource) => format!("asset {resource}"),
                Subject::Document(doc) => doc.doc.id.clone(),
                Subject::File(path) => path.display().to_string(),
                Subject::Value(value) => panic!("unexpected value subject: {value}"),
            };
            (v.contract, subject, v.message)
        };
        let found = violations(&ConfigFile { path, dir }, &config, docs, assets);
        found.into_iter().map(row).collect()
    }

    /// 1:1 の違反だけが、対象と文の組の列のとおりに出ることを確かめる。
    fn assert_one_to_one(
        excluded: &[&str],
        docs: &[LoadedDoc],
        assets: &[TestAsset],
        expected: &[(&str, &str)],
    ) {
        let expected = expected.iter().map(|(subject, message)| {
            let contract = "test_asset_not_one_to_one";
            (contract, subject.to_string(), message.to_string())
        });
        let expected: Vec<_> = expected.collect();
        assert_eq!(found(excluded, docs, assets), expected);
    }

    const CONFIG: &str = "/p/mitodoke.yaml";

    #[test]
    fn matching_and_uncounted_forms_are_not_violations() {
        let one = assets(&["a"]);
        assert_one_to_one(&[], &[], &[], &[]);
        assert_one_to_one(&[], &[case("C-1", "a")], &one, &[]);
        assert_one_to_one(&["a"], &[], &one, &[]);
        assert_one_to_one(&["a"], &[deprecated("C-1", "a")], &one, &[]);
        assert_one_to_one(&[], &[deprecated("C-1", "b")], &[], &[]);
        let docs = [case("C-1", "a"), deprecated("C-2", "a")];
        assert_one_to_one(&[], &docs, &one, &[]);
        assert_one_to_one(&[], &[item("note", "N-1", "stable", "b")], &[], &[]);
    }

    #[test]
    fn asset_without_an_active_test_case_is_reported_on_the_asset() {
        let docs = [
            deprecated("C-1", "b"),
            item("note", "N-1", "stable", "c"),
            case("C-2", "d"),
        ];
        let message = "has no active test_case";
        assert_one_to_one(
            &[],
            &docs,
            &assets(&["a", "b", "c", "d"]),
            &[
                ("asset a", message),
                ("asset b", message),
                ("asset c", message),
            ],
        );
    }

    #[test]
    fn resource_outside_the_inventory_is_reported_on_the_test_case_as_written() {
        assert_one_to_one(
            &[],
            &[case("C-2", "./a"), case("C-1", "a")],
            &assets(&["a"]),
            &[(
                "C-2",
                "has the resource `./a`, which is not in the test asset inventory",
            )],
        );
    }

    #[test]
    fn test_cases_sharing_an_asset_are_each_reported_with_the_other_ids_in_order() {
        let docs = [
            case("C-3", "a"),
            deprecated("C-4", "a"),
            case("C-1", "a"),
            case("C-2", "a"),
        ];
        assert_one_to_one(
            &[],
            &docs,
            &assets(&["a"]),
            &[
                ("C-3", "has the resource `a`, which C-1, C-2 also has"),
                ("C-1", "has the resource `a`, which C-2, C-3 also has"),
                ("C-2", "has the resource `a`, which C-1, C-3 also has"),
            ],
        );
    }

    #[test]
    fn mismatched_exclusions_are_reported_on_the_config_file_by_kind_then_as_written() {
        let docs = [case("C-2", "b"), case("C-1", "b"), case("C-3", "a")];
        let shared = |other: &str| format!("has the resource `b`, which {other} also has");
        assert_one_to_one(
            &["b", "z", "a", "y"],
            &docs,
            &assets(&["a", "b"]),
            &[
                ("C-2", &shared("C-1")),
                ("C-1", &shared("C-2")),
                (
                    CONFIG,
                    "excludes `z`, which is not in the test asset inventory",
                ),
                (
                    CONFIG,
                    "excludes `y`, which is not in the test asset inventory",
                ),
                (CONFIG, "excludes `b`, which C-1, C-2 has as its resource"),
                (CONFIG, "excludes `a`, which C-3 has as its resource"),
            ],
        );
    }

    #[test]
    fn every_violation_of_one_asset_is_reported() {
        let missing = "has the resource `a`, which is not in the test asset inventory";
        assert_one_to_one(
            &["a"],
            &[case("C-1", "a"), case("C-2", "a")],
            &[],
            &[
                ("C-1", missing),
                ("C-1", "has the resource `a`, which C-2 also has"),
                ("C-2", missing),
                ("C-2", "has the resource `a`, which C-1 also has"),
                (
                    CONFIG,
                    "excludes `a`, which is not in the test asset inventory",
                ),
                (CONFIG, "excludes `a`, which C-1, C-2 has as its resource"),
            ],
        );
    }

    #[test]
    fn asset_from_several_sources_is_a_duplicate_even_when_excluded() {
        let command = Source::Command {
            index: 0,
            command: "sh".to_string(),
        };
        let assets = [
            asset("a", &[command, list(1)]),
            asset("b", &[list(0), list(1)]),
            asset("c", &[list(0)]),
            asset("d", &[list(0)]),
        ];

        let found = found(&["b"], &[case("C-1", "a"), case("C-2", "c")], &assets);

        let duplicate = "duplicate_test_asset";
        let sources = [
            "is listed by test_asset_commands[0] (`sh`), test_asset_files[1] (/p/1.tsv)",
            "is listed by test_asset_files[0] (/p/0.tsv), test_asset_files[1] (/p/1.tsv)",
        ];
        let expected = [
            (
                "test_asset_not_one_to_one",
                "asset d",
                "has no active test_case",
            ),
            (duplicate, "asset a", sources[0]),
            (duplicate, "asset b", sources[1]),
        ];
        let expected = expected.map(|(c, s, m)| (c, s.to_string(), m.to_string()));
        assert_eq!(found, expected);
    }

    #[test]
    fn violations_of_assets_become_items_keyed_by_the_asset_identifier() {
        let config = prepared().config;
        let dir = PathBuf::from("/p");
        let path = dir.join("mitodoke.yaml");
        let file = ConfigFile { path, dir };
        let assets = assets(&["./a"]);

        let found = violations(&file, &config, &[], &assets);

        let items = found
            .into_iter()
            .map(|v| v.into_item(&file, Strength::Failure));
        let targets: Vec<_> = items.map(|item| item.unwrap().target).collect();
        let value = "./a".to_string();
        assert_eq!(targets, [Target::Value { value }]);
    }
}
