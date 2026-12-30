//! サブコマンド `check`。構造の契約とつながりの欠けと見直しの義務をまとめて調べ、契約ごとの強さの指摘にする。
//! 読み飛ばしか検証の前段の違反があるグラフでは、ほかの item が要る契約を働かせず、その名前を記録する。

use std::collections::BTreeMap;

use crate::builtin;
use crate::config::ConfigFile;
use crate::contract::generated_update::{self, BASE_SUFFIXES, GeneratedUpdateError};
use crate::contract::{self, Subject, Violation, connection, freshness, frontmatter, item, link};
use crate::generate::{self, GenerateError};
use crate::git::{self, GitError};
use crate::index::{self, IndexError};
use crate::inventory::{self, InventoryError};
use crate::load::{self, LoadError, Loaded, LoadedDoc};
use crate::outturn::{CheckInfo, OUTDATED_FILE, ResultItem, Strength, Target};
use crate::sara::{self, Finding, SaraKind, Skipped};
use crate::test_design::{self, TestDesignReadError};
use crate::time::Timestamp;

/// 設定かモデルを読めないか、比べるファイルを読めないか、テスト資産の一覧を作れないか、
/// 基準のリビジョンと比べられない。
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Index(#[from] IndexError),
    #[error(transparent)]
    TestDesign(#[from] TestDesignReadError),
    #[error(transparent)]
    Inventory(#[from] InventoryError),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    GeneratedUpdate(#[from] GeneratedUpdateError),
}

/// 違反の item と、働かせなかった契約の記録。
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub items: Vec<ResultItem>,
    pub info: CheckInfo,
}

/// item 1 つで判定できる契約。読み飛ばしか検証の前段の違反があっても働かせる。
const SINGLE_ITEM_CONTRACTS: [&str; 11] = [
    "malformed_frontmatter",
    "misplaced_id",
    "mismatched_risk_level",
    "undeclared_frontmatter_key",
    "invalid_okf_key",
    "okf_constraint_violation",
    "misplaced_item",
    "unverified_high_risk",
    "unverified_validation",
    "expired_item",
    "stale_after_beyond_interval",
];

/// 基準のリビジョンを渡した実行だけが働かせる契約。
const NEEDS_BASE: &str = "generated_not_updated";

/// 検証の前段が見つける違反の種類。1 つでもあると、読み込みの結果はグラフを持たない。
const EARLY_KINDS: [SaraKind; 2] = [SaraKind::DuplicateIdentifier, SaraKind::InvalidMetadata];

/// 設定から組み立てたモデルで item を読み、働かせられる契約をすべて調べる。
/// `now` より後の `generated.at` と `verified` の `at` と、`now` より前の `stale_after` を違反にする。
/// 基準のリビジョン `base` は、更新漏れを検査できないグラフでも解決できることを確かめる。
pub fn run(file: &ConfigFile, now: &Timestamp, base: Option<&str>) -> Result<Checked, CheckError> {
    let prepared = generate::prepare(file)?;
    let config = &prepared.config;
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let merge_base = base.map(|revision| git::merge_base(&file.dir, revision));
    let merge_base = merge_base.transpose()?;
    let docs = loaded.docs.as_slice();
    let by_id = by_id(docs);

    let model = sara::model_schema();
    let mut violations = frontmatter::violations(&model, now, docs);
    violations.extend(item::violations(file, config, &model, docs));
    violations.extend(freshness::item_violations(config, docs, now));
    let mut found = Vec::new();
    if loaded.skipped.is_empty() {
        violations.extend(sara_violations(&loaded.findings, file, docs, &by_id));
        if let Some(graph) = &loaded.graph {
            violations.extend(link::violations(docs, graph));
            violations.extend(connection::violations(config, docs, graph));
            violations.extend(freshness::stale_violations(config, docs, graph));
            let strength = config.strength_of(OUTDATED_FILE);
            found.extend(index::differences(file, config, docs, strength)?);
            let designs = test_design::read(file, config, docs)?;
            violations.extend(contract::test_design::violations(docs, &designs));
            if let Some(commit) = &merge_base {
                let base = git::read_base(&file.dir, commit, &BASE_SUFFIXES)?;
                // 作業ツリーの読めない対の JSON は、対の JSON の契約が違反にする。
                let update = generated_update::violations(file, config, docs, &base)?;
                violations.extend(update.violations);
            }
            let assets = inventory::read(file, config)?;
            let asset_violations = contract::test_asset::violations(file, config, docs, &assets);
            violations.extend(asset_violations);
        }
    }
    found.extend(violations.into_iter().filter_map(|mut violation| {
        if let Subject::Document(doc) = violation.subject {
            violation.subject = subject_of(doc, &by_id);
        }
        let strength = config.strength_of(violation.contract);
        violation.into_item(file, strength)
    }));
    found.sort_by_cached_key(|item| (order_of(&item.kind), key_of(item)));

    let mut items = unreadable(&loaded.skipped, file);
    items.extend(found);
    let info = CheckInfo {
        contracts_not_run: contracts_not_run(&loaded, base.is_some()),
        generated_update_check_skipped: base.is_none(),
    };
    Ok(Checked { items, info })
}

type ById<'a> = BTreeMap<&'a str, Vec<&'a LoadedDoc>>;

fn by_id(docs: &[LoadedDoc]) -> ById<'_> {
    let mut found = ById::new();
    for doc in docs {
        found.entry(doc.doc.id.as_str()).or_default().push(doc);
    }
    found
}

/// 文書を表す対象。同じ ID のファイルが 2 つ以上あれば、ID で区別できないのでファイルにする。
fn subject_of<'a>(doc: &'a LoadedDoc, by_id: &ById) -> Subject<'a> {
    if by_id.get(doc.doc.id.as_str()).is_some_and(|d| d.len() > 1) {
        Subject::File(doc.doc.root.join(&doc.doc.path))
    } else {
        Subject::Document(doc)
    }
}

/// グラフが欠けているので働かせなかった契約の名前を、結果の item を並べる順に返す。
/// 更新漏れの契約は、基準のリビジョンを渡した実行でだけ並べる。
fn contracts_not_run(loaded: &Loaded, has_base: bool) -> Vec<&'static str> {
    let readable = loaded.skipped.is_empty();
    let runs = |name: &str| {
        let early = EARLY_KINDS.iter().any(|k| k.contract_name() == name);
        SINGLE_ITEM_CONTRACTS.contains(&name) || readable && (early || loaded.graph.is_some())
    };
    builtin::inspections()
        .filter(|name| !runs(name) && (has_base || *name != NEEDS_BASE))
        .collect()
}

/// 読み飛ばしたファイルの item を `key` の順に返す。強さの設定に依らず失敗にする。
fn unreadable(skipped: &[Skipped], file: &ConfigFile) -> Vec<ResultItem> {
    let item = |skip: &Skipped| {
        let violation = Violation {
            contract: skip.contract_name(),
            subject: Subject::File(skip.path.clone()),
            message: format!("cannot be read: {}", skip.reason),
            upstreams: Vec::new(),
        };
        violation.into_item(file, Strength::Failure)
    };
    let mut items: Vec<_> = skipped.iter().filter_map(item).collect();
    items.sort_by_cached_key(key_of);
    items
}

/// 検証の指摘を、直す文書の違反にして文の順に返す。文書が見つからない指摘は、分かるファイルの違反にする。
fn sara_violations<'a>(
    findings: &[Finding],
    file: &ConfigFile,
    docs: &'a [LoadedDoc],
    by_id: &ById<'a>,
) -> Vec<Violation<'a>> {
    let mut findings: Vec<_> = findings.iter().collect();
    findings.sort_by_key(|finding| &finding.message);
    let violations_of = |finding: &Finding| {
        let mut subjects: Vec<_> = documents_of(finding, docs, by_id)
            .into_iter()
            .map(Subject::Document)
            .collect();
        if subjects.is_empty() {
            let path = finding.file.as_ref().unwrap_or(&file.path);
            subjects.push(Subject::File(path.clone()));
        }
        let violation = |subject| Violation {
            contract: finding.kind.contract_name(),
            subject,
            message: finding.message.clone(),
            upstreams: Vec::new(),
        };
        subjects.into_iter().map(violation).collect::<Vec<_>>()
    };
    findings.into_iter().flat_map(violations_of).collect()
}

/// 指摘を直す文書。ID の重複は ID を持つすべての文書、循環は循環に入るすべての文書、
/// 必須の値の欠けは指摘のファイルの文書、ほかは 1 つ目の ID の文書にする。
fn documents_of<'a>(
    finding: &Finding,
    docs: &'a [LoadedDoc],
    by_id: &ById<'a>,
) -> Vec<&'a LoadedDoc> {
    let of_ids = |ids: &[String]| {
        let docs = ids.iter().filter_map(|id| by_id.get(id.as_str()));
        docs.flatten().copied().collect()
    };
    match finding.kind {
        // ID を持たない指摘は、文書を 1 つに絞れていない。
        SaraKind::InvalidMetadata if finding.ids.is_empty() => Vec::new(),
        SaraKind::InvalidMetadata => {
            let path_of = |doc: &LoadedDoc| doc.doc.root.join(&doc.doc.path);
            let same = |doc: &&LoadedDoc| finding.file.as_ref() == Some(&path_of(doc));
            docs.iter().filter(same).collect()
        }
        SaraKind::DuplicateIdentifier | SaraKind::CircularReference => of_ids(&finding.ids),
        SaraKind::BrokenReference
        | SaraKind::InvalidRelationship
        | SaraKind::RedundantRelationship
        | SaraKind::OrphanItem
        | SaraKind::InvalidId => of_ids(finding.ids.get(..1).unwrap_or_default()),
    }
}

fn order_of(contract: &str) -> usize {
    builtin::inspections()
        .position(|name| name == contract)
        .expect("contract name is in the list of configurable contracts")
}

/// 契約の中の並びの値。品質特性は渡された順を保つために、どれも同じ値にする。
fn key_of(item: &ResultItem) -> String {
    if item.kind == "quality_characteristic_without_risk" {
        return String::new();
    }
    match &item.target {
        Target::Document { id, .. } => id.clone(),
        Target::File { path } => path.to_string_lossy().into_owned(),
        Target::Value { value } => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::testutil::install_test_model;
    use crate::{config, init};

    /// 初期の設定に `extra` を足した設定と、その設定から生成した sara.toml。
    fn generated(extra: &str) -> (config::Config, String) {
        let dir = tempfile::tempdir().unwrap();
        init::run(dir.path(), None).unwrap();
        let path = dir.path().join("mitodoke.yaml");
        fs::write(&path, format!("{}{extra}", init::TEMPLATE)).unwrap();
        let file = config::locate(dir.path(), None).unwrap();
        let config = config::read(&file).unwrap();
        (config, generate::generate(&file).unwrap().sara_toml)
    }

    fn item(type_id: &str, id: &str, lines: &str) -> String {
        format!("---\nid: {id}\ntype: {type_id}\nname: n\n{lines}---\n")
    }

    /// 走査を直接呼ぶ。`load` は自分でモデルを install するので、同じプロセスのほかのテストと一緒には使えない。
    fn scan(items: &[String]) -> sara::Scan {
        install_test_model();
        let dir = tempfile::tempdir().unwrap();
        for (n, content) in items.iter().enumerate() {
            fs::write(dir.path().join(format!("{n}.md")), content).unwrap();
        }
        sara::scan(&[dir.path().to_path_buf()])
    }

    /// 破る集合。検証が error にする 5 つの契約を 1 つずつ破る。
    fn error_sets() -> Vec<(&'static str, Vec<String>)> {
        let req = |lines| item("requirement", "REQ-001", lines);
        let dsg = |id, to| item("design", id, &format!("satisfies: [{to}]\n"));
        vec![
            ("duplicate_identifier", vec![req(""), req("")]),
            ("invalid_metadata", vec![req("specification: 曖昧な要件\n")]),
            ("broken_reference", vec![dsg("DSG-001", "REQ-999")]),
            (
                "circular_reference",
                vec![dsg("DSG-001", "DSG-002"), dsg("DSG-002", "DSG-001")],
            ),
            (
                "invalid_relationship",
                vec![dsg("DSG-001", "UC-001"), item("use_case", "UC-001", "")],
            ),
        ]
    }

    /// warning だけを持つ集合。検証が strict でないとき warning にする 3 つの契約を 1 つずつ破る。
    fn warning_sets() -> Vec<(&'static str, Vec<String>)> {
        let design = item("design", "DSG-001", "satisfies: [REQ-001]\n");
        let inverse = item("requirement", "REQ-001", "is_satisfied_by: [DSG-001]\n");
        vec![
            ("redundant_relationship", vec![inverse, design]),
            ("orphan_item", vec![item("design", "DSG-001", "")]),
            ("invalid_id", vec![item("requirement", "XXX-001", "")]),
        ]
    }

    #[test]
    fn default_strengths_agree_with_sara_check_under_the_generated_sara_toml() {
        let (config, sara_toml) = generated("");
        let lenient = sara_toml.replace("strict_mode = true", "strict_mode = false");
        assert_ne!(lenient, sara_toml);
        let conforming = vec![
            item("requirement", "REQ-001", ""),
            item("design", "DSG-001", "satisfies: [REQ-001]\n"),
        ];
        // 集合が破る契約、集合、strict でないときの sara check の合否。
        let errors = error_sets().into_iter().map(|(c, s)| (Some(c), s, false));
        let warnings = warning_sets().into_iter().map(|(c, s)| (Some(c), s, true));
        let sets = [(None, conforming, true)].into_iter();

        for (contract, items, passes_leniently) in sets.chain(errors).chain(warnings) {
            let passes = contract.is_none();
            let scan = scan(&items);
            assert_eq!(scan.skipped, [], "{contract:?}");
            assert_eq!(scan.docs.len(), items.len(), "{contract:?}");

            let findings = sara::check(&scan).unwrap().findings;

            let kinds: Vec<_> = findings.iter().map(|f| f.kind.contract_name()).collect();
            assert!(kinds.iter().all(|k| Some(*k) == contract), "{findings:?}");
            assert_eq!(kinds.is_empty(), passes, "{contract:?}");
            let fails = |k: &&str| config.strength_of(k) == Strength::Failure;
            assert_eq!(!kinds.iter().any(fails), passes, "{contract:?}");
            let sara_passes = |toml: &str| sara::passes_under_sara_toml(toml, &scan);
            assert_eq!(sara_passes(&sara_toml), passes, "{contract:?}");
            // warning だけを持つ集合であることを、strict でない検証の合否で確かめる。
            assert_eq!(sara_passes(&lenient), passes_leniently, "{contract:?}");
        }
    }

    #[test]
    fn sara_toml_stays_strict_when_every_sara_contract_is_reported() {
        let sets = [error_sets(), warning_sets()].concat();
        let strengths: String = sets
            .iter()
            .map(|(c, _)| format!("  {c}: report\n"))
            .collect();

        let (config, sara_toml) = generated(&format!("inspection_strengths:\n{strengths}"));

        assert_eq!(sets.len(), 8);
        let reported = |c: &str| config.strength_of(c) == Strength::Report;
        assert!(sets.iter().all(|(c, _)| reported(c)));
        assert_eq!(sara_toml, generated("").1);
        assert!(sara_toml.contains("strict_mode = true"), "{sara_toml}");
    }
}
