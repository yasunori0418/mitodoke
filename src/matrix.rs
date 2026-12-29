//! サブコマンド `matrix`。テスト資産ごとに、資産を指す test_case と、その先の test_condition と risk を並べる。
//! sara check の項目の違反では止めず、検証せずに組み立てたグラフの辺をたどる。

use std::collections::BTreeMap;

use crate::builtin::{COVERS, MITIGATES, RESOURCE, RISK, TEST_CASE, TEST_CONDITION};
use crate::config::{ConfigFile, TestAssetExclusion};
use crate::contract;
use crate::generate::{self, GenerateError};
use crate::inventory::{self, InventoryError, Source, TestAsset};
use crate::load::{self, LoadError, LoadedDoc, UnreadableError};
use crate::outturn::{
    ExcludedAsset, ListedDocument, MatrixAsset, MatrixCase, MatrixCondition, MatrixInfo,
    UnlistedCase,
};

/// 設定かモデルか item を読めないか、テスト資産の一覧を作れないか、一覧に重複がある。
#[derive(Debug, thiserror::Error)]
pub enum MatrixError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    #[error(transparent)]
    Inventory(#[from] InventoryError),
    #[error(transparent)]
    Duplicate(#[from] DuplicateAssetError),
}

/// 2 か所以上の出どころから出たテスト資産がある。`assets` は重複のすべてで、資産識別子の順に並ぶ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{} test assets are listed by more than one source", assets.len())]
pub struct DuplicateAssetError {
    pub assets: Vec<DuplicateAsset>,
}

/// 重複したテスト資産 1 つと、その出どころのすべて。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{resource}` is listed by {}", joined(sources))]
pub struct DuplicateAsset {
    pub resource: String,
    pub sources: Vec<Source>,
}

fn joined(sources: &[Source]) -> String {
    let sources: Vec<_> = sources.iter().map(ToString::to_string).collect();
    sources.join(", ")
}

/// 設定から組み立てたモデルで item を読み、テスト資産の一覧と突き合わせた対応表を返す。
pub fn run(file: &ConfigFile) -> Result<MatrixInfo, MatrixError> {
    let prepared = generate::prepare(file)?;
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let loaded = load::readable(loaded)?;
    let graph = loaded.unchecked_graph().map_err(LoadError::from)?;
    let assets = without_duplicates(inventory::read(file, &prepared.config)?)?;
    let (covers, mitigates) = (graph.links(COVERS), graph.links(MITIGATES));
    let table = Table::new(file, &loaded.docs, &covers, &mitigates);
    Ok(table.info(assets, &prepared.config.test_asset_exclusions))
}

/// 除外を当てる前の一覧に重複が無ければそのまま返し、あれば重複のすべてを誤りにする。
fn without_duplicates(assets: Vec<TestAsset>) -> Result<Vec<TestAsset>, DuplicateAssetError> {
    if assets.iter().all(|asset| asset.sources.len() < 2) {
        return Ok(assets);
    }
    let duplicated = assets.into_iter().filter(|asset| asset.sources.len() > 1);
    let duplicated = duplicated.map(|asset| DuplicateAsset {
        resource: asset.resource,
        sources: asset.sources,
    });
    Err(DuplicateAssetError {
        assets: duplicated.collect(),
    })
}

/// ID ごとの有効な item。同じ ID の文書はすべて持ち、パスの順に並べる。
type ById<'a> = BTreeMap<&'a str, Vec<&'a LoadedDoc>>;

/// 張る側の ID ごとの、張り先の ID。
type Links<'a> = BTreeMap<&'a str, Vec<&'a str>>;

/// 対応表を作るのに使う item と辺。
struct Table<'a> {
    file: &'a ConfigFile,
    cases: ById<'a>,
    conditions: ById<'a>,
    risks: ById<'a>,
    covers: Links<'a>,
    mitigates: Links<'a>,
}

impl<'a> Table<'a> {
    /// `covers` と `mitigates` は、張る側と張り先の ID の組を ID の順に並べたもの。
    fn new(
        file: &'a ConfigFile,
        docs: &'a [LoadedDoc],
        covers: &'a [(String, String)],
        mitigates: &'a [(String, String)],
    ) -> Self {
        Self {
            file,
            cases: active(file, docs, TEST_CASE),
            conditions: active(file, docs, TEST_CONDITION),
            risks: active(file, docs, RISK),
            covers: links_of(covers),
            mitigates: links_of(mitigates),
        }
    }

    /// 有効な test_case を、設定の除外、一覧の資産、一覧に無い資産の順に見て、最初に当たる 1 つへ載せる。
    fn info(&self, assets: Vec<TestAsset>, exclusions: &[TestAssetExclusion]) -> MatrixInfo {
        // 資産識別子ごとの、その資産を指す test_case。
        let mut cases: BTreeMap<&str, Vec<MatrixCase>> = BTreeMap::new();
        for doc in self.cases.values().flatten() {
            if let Some(resource) = doc.doc.fields.get(RESOURCE) {
                cases.entry(resource).or_default().push(self.case(doc));
            }
        }
        let exclusions = exclusions.iter().map(|e| (e.resource.as_str(), e));
        let exclusions: BTreeMap<&str, _> = exclusions.collect();
        let excluded_assets = exclusions.values().map(|exclusion| ExcludedAsset {
            resource: exclusion.resource.clone(),
            reason: exclusion.reason.clone(),
            test_cases: cases.remove(&*exclusion.resource).unwrap_or_default(),
        });
        let excluded_assets = excluded_assets.collect();
        let listed = assets.into_iter();
        let listed = listed.filter(|asset| !exclusions.contains_key(&*asset.resource));
        let assets = listed.map(|asset| MatrixAsset {
            test_cases: cases.remove(&*asset.resource).unwrap_or_default(),
            resource: asset.resource,
            kind: asset.kind,
            tests: asset.tests,
        });
        let assets = assets.collect();
        let rest = cases.into_iter().flat_map(|(resource, cases)| {
            let resource = resource.to_string();
            cases.into_iter().map(move |test_case| UnlistedCase {
                resource: resource.clone(),
                test_case,
            })
        });
        let mut test_cases_without_asset: Vec<_> = rest.collect();
        test_cases_without_asset.sort_by(|a, b| {
            let [a, b] = [a, b].map(|case| &case.test_case.document);
            (&a.id, &a.file).cmp(&(&b.id, &b.file))
        });
        MatrixInfo {
            assets,
            excluded_assets,
            test_cases_without_asset,
        }
    }

    fn case(&self, doc: &LoadedDoc) -> MatrixCase {
        let conditions = targets(&self.covers, &self.conditions, doc);
        MatrixCase {
            document: self.listed(doc),
            test_conditions: conditions.into_iter().map(|d| self.condition(d)).collect(),
        }
    }

    fn condition(&self, doc: &LoadedDoc) -> MatrixCondition {
        let risks = targets(&self.mitigates, &self.risks, doc);
        MatrixCondition {
            document: self.listed(doc),
            risks: risks.into_iter().map(|d| self.listed(d)).collect(),
        }
    }

    fn listed(&self, doc: &LoadedDoc) -> ListedDocument {
        ListedDocument {
            id: doc.doc.id.clone(),
            name: doc.doc.name.clone(),
            file: contract::file_of(doc, self.file),
        }
    }
}

fn active<'a>(file: &ConfigFile, docs: &'a [LoadedDoc], type_id: &str) -> ById<'a> {
    let mut found = ById::new();
    for doc in docs {
        if doc.doc.type_id == type_id && doc.is_active() {
            found.entry(&doc.doc.id).or_default().push(doc);
        }
    }
    for docs in found.values_mut() {
        docs.sort_by_cached_key(|doc| contract::file_of(doc, file));
    }
    found
}

fn links_of(pairs: &[(String, String)]) -> Links<'_> {
    let mut found = Links::new();
    for (from, to) in pairs {
        found.entry(from).or_default().push(to);
    }
    found
}

/// `from` が辺を張った先のうち `docs` にあるもの。型の違う先と有効でない先は `docs` に無い。
fn targets<'a>(links: &Links, docs: &ById<'a>, from: &LoadedDoc) -> Vec<&'a LoadedDoc> {
    let ids = links.get(from.doc.id.as_str()).into_iter().flatten();
    let docs = ids.filter_map(|id| docs.get(id)).flatten();
    docs.copied().collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::testutil::loaded;

    /// item 1 つ。ファイル名は `path` で、name は ID から作る。
    fn item_at(path: &str, type_id: &str, id: &str, lines: &str) -> LoadedDoc {
        let content = format!("---\nid: {id}\nname: {id} の名前\n{lines}---\n");
        loaded(type_id, path, &content)
    }

    fn item(type_id: &str, id: &str) -> LoadedDoc {
        item_at(&format!("{id}.md"), type_id, id, "")
    }

    fn deprecated(type_id: &str, id: &str, lines: &str) -> LoadedDoc {
        let lines = format!("{lines}status: deprecated\n");
        item_at(&format!("{id}.md"), type_id, id, &lines)
    }

    fn case(id: &str, resource: &str) -> LoadedDoc {
        let lines = format!("resource: \"{resource}\"\n");
        item_at(&format!("{id}.md"), TEST_CASE, id, &lines)
    }

    fn asset(resource: &str, sources: usize) -> TestAsset {
        let source = |index| Source::File {
            index,
            path: PathBuf::from(format!("/p/{index}.tsv")),
        };
        TestAsset {
            resource: resource.to_string(),
            kind: "unit".to_string(),
            tests: vec!["y".to_string(), String::new()],
            sources: (0..sources).map(source).collect(),
        }
    }

    fn excluded(resources: &[&str]) -> Vec<TestAssetExclusion> {
        let exclusion = |resource: &&str| TestAssetExclusion {
            resource: resource.to_string(),
            reason: format!("{resource} の理由"),
        };
        resources.iter().map(exclusion).collect()
    }

    fn pairs(links: &[(&str, &str)]) -> Vec<(String, String)> {
        let pair = |(from, to): &(&str, &str)| (from.to_string(), to.to_string());
        links.iter().map(pair).collect()
    }

    fn info(
        docs: &[LoadedDoc],
        [covers, mitigates]: [&[(&str, &str)]; 2],
        assets: &[&str],
        exclusions: &[&str],
    ) -> MatrixInfo {
        let dir = PathBuf::from("/p");
        let path = dir.join("mitodoke.yaml");
        let file = ConfigFile { path, dir };
        let (covers, mitigates) = (pairs(covers), pairs(mitigates));
        let assets = assets.iter().map(|resource| asset(resource, 1)).collect();
        Table::new(&file, docs, &covers, &mitigates).info(assets, &excluded(exclusions))
    }

    /// test_case 1 本を、`CASE(TC[RISK,…],…)` の形で表す。
    fn shown(case: &MatrixCase) -> String {
        let conditions = case.test_conditions.iter().map(|condition| {
            let risks: Vec<_> = condition.risks.iter().map(|r| r.id.as_str()).collect();
            format!("{}[{}]", condition.document.id, risks.join(","))
        });
        let conditions = Vec::from_iter(conditions).join(",");
        format!("{}({conditions})", case.document.id)
    }

    /// 3 つの一覧の行を、資産識別子と test_case の組で表す。
    fn rows(info: &MatrixInfo) -> [Vec<(&str, Vec<String>)>; 3] {
        let shown_all = |cases: &[MatrixCase]| cases.iter().map(shown).collect();
        let assets = info.assets.iter();
        let excluded = info.excluded_assets.iter();
        let unlisted = info.test_cases_without_asset.iter();
        [
            assets
                .map(|a| (a.resource.as_str(), shown_all(&a.test_cases)))
                .collect(),
            excluded
                .map(|a| (a.resource.as_str(), shown_all(&a.test_cases)))
                .collect(),
            unlisted
                .map(|c| (c.resource.as_str(), vec![shown(&c.test_case)]))
                .collect(),
        ]
    }

    #[test]
    fn asset_row_keeps_the_inventory_and_names_each_document_by_relative_path() {
        let docs = [
            case("CASE-1", "a"),
            item(TEST_CONDITION, "TC-1"),
            item(RISK, "RISK-1"),
        ];

        let info = info(
            &docs,
            [&[("CASE-1", "TC-1")], &[("TC-1", "RISK-1")]],
            &["a"],
            &[],
        );

        let listed = |id: &str| ListedDocument {
            id: id.to_string(),
            name: format!("{id} の名前"),
            file: PathBuf::from(format!("docs/{id}.md")),
        };
        let test_case = MatrixCase {
            document: listed("CASE-1"),
            test_conditions: vec![MatrixCondition {
                document: listed("TC-1"),
                risks: vec![listed("RISK-1")],
            }],
        };
        let expected = MatrixAsset {
            resource: "a".to_string(),
            kind: "unit".to_string(),
            tests: vec!["y".to_string(), String::new()],
            test_cases: vec![test_case],
        };
        assert_eq!(info.assets, [expected]);
        assert!(info.excluded_assets.is_empty());
        assert!(info.test_cases_without_asset.is_empty());
    }

    #[test]
    fn each_active_test_case_is_listed_once_even_without_an_asset() {
        let docs = [
            case("CASE-5", "z"),
            case("CASE-4", "a"),
            case("CASE-3", "gone"),
            case("CASE-2", "b"),
            case("CASE-1", "a"),
            case("CASE-6", "./a"),
            case("CASE-7", ""),
        ];

        let info = info(&docs, [&[], &[]], &["a", "b", "c"], &["gone", "b"]);

        let one = |id: &str| vec![format!("{id}()")];
        assert_eq!(
            rows(&info),
            [
                vec![
                    ("a", vec!["CASE-1()".to_string(), "CASE-4()".to_string()]),
                    ("c", vec![]),
                ],
                vec![("b", one("CASE-2")), ("gone", one("CASE-3"))],
                vec![
                    ("z", one("CASE-5")),
                    ("./a", one("CASE-6")),
                    ("", one("CASE-7")),
                ],
            ]
        );
        let reasons = info.excluded_assets.iter().map(|e| e.reason.as_str());
        assert_eq!(Vec::from_iter(reasons), ["b の理由", "gone の理由"]);
    }

    #[test]
    fn only_active_items_of_the_expected_type_are_listed() {
        let docs = [
            deprecated(TEST_CASE, "CASE-1", "resource: a\n"),
            deprecated(TEST_CASE, "CASE-2", "resource: gone\n"),
            case("CASE-3", "b"),
            deprecated(TEST_CONDITION, "TC-1", ""),
            item(TEST_CONDITION, "TC-2"),
            item(TEST_CONDITION, "TC-3"),
            deprecated(RISK, "RISK-1", ""),
            item(RISK, "RISK-2"),
            item("spec", "SPEC-1"),
        ];
        let covers = [
            ("CASE-3", "RISK-2"),
            ("CASE-3", "TC-1"),
            ("CASE-3", "TC-2"),
            ("CASE-3", "TC-3"),
            ("CASE-3", "TC-9"),
            ("SPEC-1", "TC-2"),
        ];
        let mitigates = [
            ("TC-1", "RISK-2"),
            ("TC-2", "RISK-1"),
            ("TC-2", "RISK-2"),
            ("TC-2", "SPEC-1"),
        ];

        let info = info(&docs, [&covers, &mitigates], &["a", "b"], &[]);

        let linked = vec!["CASE-3(TC-2[RISK-2],TC-3[])".to_string()];
        assert_eq!(
            rows(&info),
            [vec![("a", vec![]), ("b", linked)], vec![], vec![]]
        );
    }

    #[test]
    fn documents_sharing_an_id_are_all_listed_in_path_order() {
        let docs = [
            item_at("b.md", TEST_CASE, "CASE-1", "resource: gone\n"),
            item_at("a.md", TEST_CASE, "CASE-1", "resource: a\n"),
            item_at("f.md", TEST_CASE, "CASE-2", "resource: gone\n"),
            item_at("e.md", TEST_CASE, "CASE-2", "resource: z\n"),
            item_at("d.md", TEST_CONDITION, "TC-1", ""),
            item_at("c.md", TEST_CONDITION, "TC-1", ""),
        ];

        let info = info(&docs, [&[("CASE-1", "TC-1")], &[]], &["a"], &[]);

        let files = |case: &MatrixCase| {
            let conditions = case.test_conditions.iter().map(|c| &c.document);
            let documents = [&case.document].into_iter().chain(conditions);
            let files = documents.map(|d| d.file.display().to_string());
            files.collect::<Vec<_>>()
        };
        assert_eq!(
            files(&info.assets[0].test_cases[0]),
            ["docs/a.md", "docs/c.md", "docs/d.md"]
        );
        let unlisted = info.test_cases_without_asset.iter();
        let unlisted: Vec<_> = unlisted.map(|c| files(&c.test_case)).collect();
        assert_eq!(
            unlisted,
            [
                vec!["docs/b.md", "docs/c.md", "docs/d.md"],
                vec!["docs/e.md"],
                vec!["docs/f.md"],
            ]
        );
    }

    #[test]
    fn every_asset_from_several_sources_is_an_error() {
        let single = vec![asset("a", 1), asset("b", 1)];
        assert_eq!(without_duplicates(single.clone()), Ok(single));

        let error = without_duplicates(vec![asset("a", 2), asset("b", 1), asset("c", 3)]);

        let assets = error.unwrap_err().assets;
        let shown: Vec<_> = assets.iter().map(ToString::to_string).collect();
        assert_eq!(
            shown,
            [
                "`a` is listed by test_asset_files[0] (/p/0.tsv), test_asset_files[1] (/p/1.tsv)",
                "`c` is listed by test_asset_files[0] (/p/0.tsv), test_asset_files[1] (/p/1.tsv), test_asset_files[2] (/p/2.tsv)",
            ]
        );
    }
}
