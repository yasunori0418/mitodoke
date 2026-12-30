//! つながりの欠けの 8 つの契約と、情報の一覧と到達率。
//! 有効な item だけを調べ、組み込みの型の有効な item が張った辺だけを数える。

use std::collections::{BTreeMap, BTreeSet};

use super::{Subject, Violation};
use crate::builtin::{
    COVERS, DERIVES_FROM, FOLLOWS, HUMAN_JUDGEMENT, INFRASTRUCTURE, INFRASTRUCTURE_EXEMPT,
    MITIGATES, QUALITY, QUALITY_CHARACTERISTIC, QUALITY_CHARACTERISTICS, REQUIREMENT, RISK,
    RISK_EXEMPT, SATISFIES, TEST_CASE, TEST_CONDITION, TEST_PLAN, THREATENS, USE_CASE,
};
use crate::config::{Config, QualityCharacteristicExclusion};
use crate::load::LoadedDoc;
use crate::sara::DocGraph;

/// 欠けに数えない情報の一覧と到達率。一覧は有効な文書を ID の順に並べる。
#[derive(Debug, Clone, PartialEq)]
pub struct Summary<'a> {
    /// `risk_exempt` を持つ requirement。
    pub exempt: Vec<&'a LoadedDoc>,
    /// `infrastructure_exempt` を持つ quality。
    pub exempt_quality: Vec<&'a LoadedDoc>,
    /// `human_judgement` を持つ test_condition。
    pub human_judgement: Vec<&'a LoadedDoc>,
    pub requirement: Reach,
    pub test_plan: Reach,
    pub quality: Reach,
}

/// 1 つの型の到達率。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    /// 分母。
    pub total: usize,
    /// 分子。
    pub reached: usize,
}

impl Reach {
    /// 分子を分母で割った比を、丸めずに返す。分母が 0 なら 1 を返す。
    pub fn ratio(self) -> f64 {
        if self.total == 0 {
            1.0
        } else {
            self.reached as f64 / self.total as f64
        }
    }
}

/// 8 つの契約の違反を契約の順に返す。契約の中では、文書は ID の順、品質特性は 9 つの並びの順に並ぶ。
pub fn violations<'a>(
    config: &Config,
    docs: &'a [LoadedDoc],
    graph: &DocGraph,
) -> Vec<Violation<'a>> {
    violations_of(
        &config.quality_characteristic_exclusions,
        &Connections::new(docs, edges_of(graph)),
    )
}

/// 情報の一覧と到達率を返す。
pub fn summary<'a>(docs: &'a [LoadedDoc], graph: &DocGraph) -> Summary<'a> {
    summary_of(&Connections::new(docs, edges_of(graph)))
}

/// 契約が数える relation の辺のすべて。
fn edges_of(graph: &DocGraph) -> Vec<Edge> {
    [
        DERIVES_FROM,
        SATISFIES,
        THREATENS,
        MITIGATES,
        COVERS,
        FOLLOWS,
    ]
    .into_iter()
    .flat_map(|relation| {
        let links = graph.links(relation).into_iter();
        links.map(move |(from, to)| Edge { relation, from, to })
    })
    .collect()
}

/// `from` が `to` へ張った辺。`from` と `to` は item の ID。
struct Edge {
    relation: &'static str,
    from: String,
    to: String,
}

/// 読み込んだ item と辺。
struct Connections<'a> {
    docs: BTreeMap<&'a str, &'a LoadedDoc>,
    edges: Vec<Edge>,
}

impl<'a> Connections<'a> {
    fn new(docs: &'a [LoadedDoc], edges: Vec<Edge>) -> Self {
        Self {
            docs: docs.iter().map(|d| (d.doc.id.as_str(), d)).collect(),
            edges,
        }
    }

    /// 型の有効な item を ID の順に返す。
    fn active(&self, type_id: &str) -> impl Iterator<Item = &'a LoadedDoc> {
        let docs = self.docs.values().copied();
        docs.filter(move |d| d.doc.type_id == type_id && d.is_active())
    }

    /// 型の有効な item が relation を張った先の ID。
    fn targets(&self, relation: &str, from_type: &str) -> BTreeSet<&str> {
        self.targets_from(relation, &ids(self.active(from_type)))
    }

    /// `from` の item が relation を張った先の ID。
    fn targets_from(&self, relation: &str, from: &BTreeSet<&str>) -> BTreeSet<&str> {
        self.edges
            .iter()
            .filter(|e| e.relation == relation && from.contains(e.from.as_str()))
            .map(|e| e.to.as_str())
            .collect()
    }

    /// 文書が relation の先を 1 つ以上持ち、そのすべてが型の `deprecated` の item か。
    fn only_deprecated(&self, doc: &LoadedDoc, relation: &str, to_type: &str) -> bool {
        let targets = self.targets_from(relation, &BTreeSet::from([doc.doc.id.as_str()]));
        !targets.is_empty()
            && targets.iter().all(|id| {
                let target = self.docs.get(id);
                target.is_some_and(|d| d.doc.type_id == to_type && !d.is_active())
            })
    }
}

fn ids<'a>(docs: impl Iterator<Item = &'a LoadedDoc>) -> BTreeSet<&'a str> {
    docs.map(|d| d.doc.id.as_str()).collect()
}

/// 文書がフィールドを持つか。長さ 0 の値は持たないものとして扱う。
fn has(doc: &LoadedDoc, field: &str) -> bool {
    doc.doc.fields.get(field).is_some_and(|v| !v.is_empty())
}

fn violations_of<'a>(
    exclusions: &[QualityCharacteristicExclusion],
    connections: &Connections<'a>,
) -> Vec<Violation<'a>> {
    [
        uncovered_test_condition(connections),
        unmitigated_risk(connections),
        unthreatened_requirement(connections),
        unsatisfied_quality(connections),
        use_case_without_requirement(connections),
        requirement_under_deprecated_use_case(connections),
        test_case_under_deprecated_test_plan(connections),
        quality_characteristic_without_risk(exclusions, connections),
    ]
    .concat()
}

fn document_violations<'a>(
    contract: &'static str,
    message: &str,
    docs: impl Iterator<Item = &'a LoadedDoc>,
) -> Vec<Violation<'a>> {
    docs.map(|doc| Violation {
        contract,
        subject: Subject::Document(doc),
        message: message.to_string(),
        upstreams: Vec::new(),
    })
    .collect()
}

fn uncovered_test_condition<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    let covered = connections.targets(COVERS, TEST_CASE);
    document_violations(
        "uncovered_test_condition",
        "is not covered by an active test_case",
        connections
            .active(TEST_CONDITION)
            .filter(|d| !covered.contains(d.doc.id.as_str())),
    )
}

fn unmitigated_risk<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    let mitigated = connections.targets(MITIGATES, TEST_CONDITION);
    document_violations(
        "unmitigated_risk",
        "is not mitigated by an active test_condition",
        connections
            .active(RISK)
            .filter(|d| !mitigated.contains(d.doc.id.as_str())),
    )
}

fn unthreatened_requirement<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    let threatened = connections.targets(THREATENS, RISK);
    document_violations(
        "unthreatened_requirement",
        "is not threatened by an active risk and has no risk_exempt",
        connections
            .active(REQUIREMENT)
            .filter(|d| !threatened.contains(d.doc.id.as_str()) && !has(d, RISK_EXEMPT)),
    )
}

fn unsatisfied_quality<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    let satisfied = connections.targets(SATISFIES, INFRASTRUCTURE);
    document_violations(
        "unsatisfied_quality",
        "is not satisfied by an active infrastructure and has no infrastructure_exempt",
        connections
            .active(QUALITY)
            .filter(|d| !satisfied.contains(d.doc.id.as_str()) && !has(d, INFRASTRUCTURE_EXEMPT)),
    )
}

fn use_case_without_requirement<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    let derived = connections.targets(DERIVES_FROM, REQUIREMENT);
    document_violations(
        "use_case_without_requirement",
        "has no active requirement",
        connections
            .active(USE_CASE)
            .filter(|d| !derived.contains(d.doc.id.as_str())),
    )
}

fn requirement_under_deprecated_use_case<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    document_violations(
        "requirement_under_deprecated_use_case",
        "derives only from deprecated use_cases",
        connections
            .active(REQUIREMENT)
            .filter(|d| connections.only_deprecated(d, DERIVES_FROM, USE_CASE)),
    )
}

fn test_case_under_deprecated_test_plan<'a>(connections: &Connections<'a>) -> Vec<Violation<'a>> {
    document_violations(
        "test_case_under_deprecated_test_plan",
        "follows only deprecated test_plans",
        connections
            .active(TEST_CASE)
            .filter(|d| connections.only_deprecated(d, FOLLOWS, TEST_PLAN)),
    )
}

fn quality_characteristic_without_risk<'a>(
    exclusions: &[QualityCharacteristicExclusion],
    connections: &Connections<'a>,
) -> Vec<Violation<'a>> {
    let known: BTreeSet<&str> = connections
        .active(RISK)
        .filter_map(|d| d.doc.fields.get(QUALITY_CHARACTERISTIC))
        .chain(exclusions.iter().map(|e| &e.quality_characteristic))
        .map(String::as_str)
        .collect();
    QUALITY_CHARACTERISTICS
        .into_iter()
        .filter(|c| !known.contains(c))
        .map(|c| Violation {
            contract: "quality_characteristic_without_risk",
            subject: Subject::Value(c),
            message: "has no active risk and is not excluded in the config file".to_string(),
            upstreams: Vec::new(),
        })
        .collect()
}

fn summary_of<'a>(connections: &Connections<'a>) -> Summary<'a> {
    let with = |type_id, field| {
        let docs = connections.active(type_id);
        docs.filter(|d| has(d, field)).collect()
    };
    let covered = connections.targets(COVERS, TEST_CASE);
    let conditions = &ids(connections.active(TEST_CONDITION)) & &covered;
    let mitigated = connections.targets_from(MITIGATES, &conditions);
    let risks = &ids(connections.active(RISK)) & &mitigated;
    let threatened = connections.targets_from(THREATENS, &risks);
    Summary {
        exempt: with(REQUIREMENT, RISK_EXEMPT),
        exempt_quality: with(QUALITY, INFRASTRUCTURE_EXEMPT),
        human_judgement: with(TEST_CONDITION, HUMAN_JUDGEMENT),
        requirement: reach_of(
            connections
                .active(REQUIREMENT)
                .filter(|d| !has(d, RISK_EXEMPT)),
            &threatened,
        ),
        test_plan: reach_of(
            connections.active(TEST_PLAN),
            &connections.targets(FOLLOWS, TEST_CASE),
        ),
        quality: reach_of(
            connections
                .active(QUALITY)
                .filter(|d| !has(d, INFRASTRUCTURE_EXEMPT)),
            &connections.targets(SATISFIES, INFRASTRUCTURE),
        ),
    }
}

/// 分母の文書のうち、`reached` に ID があるものを分子に数える。
fn reach_of<'a>(docs: impl Iterator<Item = &'a LoadedDoc>, reached: &BTreeSet<&str>) -> Reach {
    let counted = ids(docs);
    Reach {
        total: counted.len(),
        reached: counted.intersection(reached).count(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::builtin::DESIGN;
    use crate::sara::Doc;

    /// 独自の型の名前。
    const SPEC: &str = "spec";

    fn item(id: &str, type_id: &str) -> LoadedDoc {
        LoadedDoc {
            doc: Doc {
                id: id.to_string(),
                type_id: type_id.to_string(),
                name: id.to_string(),
                description: None,
                root: PathBuf::from("/docs"),
                path: PathBuf::from(format!("{id}.md")),
                status: Some("stable".to_string()),
                fields: BTreeMap::new(),
                relations: Vec::new(),
            },
            frontmatter: None,
            body: None,
        }
    }

    fn with_field(id: &str, type_id: &str, field: &str, value: &str) -> LoadedDoc {
        let mut item = item(id, type_id);
        item.doc.fields.insert(field.to_string(), value.to_string());
        item
    }

    /// どの文書の契約にも反しないグラフ。design は risk を持たない。
    fn complete_docs() -> Vec<LoadedDoc> {
        vec![
            item("UC-1", USE_CASE),
            item("REQ-1", REQUIREMENT),
            item("DSG-1", DESIGN),
            with_field("RISK-1", RISK, QUALITY_CHARACTERISTIC, "reliability"),
            item("TC-1", TEST_CONDITION),
            item("CASE-1", TEST_CASE),
            item("TP-1", TEST_PLAN),
            item("QA-1", QUALITY),
            item("INF-1", INFRASTRUCTURE),
        ]
    }

    const COMPLETE_EDGES: [(&str, &str, &str); 8] = [
        (DERIVES_FROM, "REQ-1", "UC-1"),
        (SATISFIES, "DSG-1", "REQ-1"),
        (THREATENS, "RISK-1", "REQ-1"),
        (MITIGATES, "TC-1", "RISK-1"),
        (COVERS, "CASE-1", "TC-1"),
        (FOLLOWS, "CASE-1", "TP-1"),
        (SATISFIES, "INF-1", "QA-1"),
        (DERIVES_FROM, "QA-1", "SOL-1"),
    ];

    fn set_status(docs: &mut [LoadedDoc], id: &str, status: &str) {
        let item = docs.iter_mut().find(|d| d.doc.id == id).unwrap();
        item.doc.status = Some(status.to_string());
    }

    fn connect<'a>(docs: &'a [LoadedDoc], edges: &[(&'static str, &str, &str)]) -> Connections<'a> {
        let edges = edges.iter().map(|&(relation, from, to)| Edge {
            relation,
            from: from.to_string(),
            to: to.to_string(),
        });
        Connections::new(docs, edges.collect())
    }

    fn exclude(names: &[&str]) -> Vec<QualityCharacteristicExclusion> {
        let exclusion = |name: &&str| QualityCharacteristicExclusion {
            quality_characteristic: name.to_string(),
            reason: "理由".to_string(),
        };
        names.iter().map(exclusion).collect()
    }

    /// 文書の契約の違反を、契約名と文書の ID の組で返す。
    fn found(
        docs: &[LoadedDoc],
        edges: &[(&'static str, &str, &str)],
    ) -> Vec<(&'static str, String)> {
        violations_of(&exclude(&QUALITY_CHARACTERISTICS), &connect(docs, edges))
            .into_iter()
            .map(|v| match v.subject {
                Subject::Document(doc) => (v.contract, doc.doc.id.clone()),
                other => panic!("unexpected non-document subject: {other:?}"),
            })
            .collect()
    }

    fn missing_characteristics(
        exclusions: &[QualityCharacteristicExclusion],
        docs: &[LoadedDoc],
    ) -> Vec<&'static str> {
        violations_of(exclusions, &connect(docs, &[]))
            .into_iter()
            .filter(|v| v.contract == "quality_characteristic_without_risk")
            .map(|v| match v.subject {
                Subject::Value(value) => value,
                other => panic!("unexpected non-quality-characteristic subject: {other:?}"),
            })
            .collect()
    }

    fn listed<'a>(docs: &[&'a LoadedDoc]) -> Vec<&'a str> {
        docs.iter().map(|d| d.doc.id.as_str()).collect()
    }

    fn reach(total: usize, reached: usize) -> Reach {
        Reach { total, reached }
    }

    fn reaches(docs: &[LoadedDoc], edges: &[(&'static str, &str, &str)]) -> [Reach; 3] {
        let connections = connect(docs, edges);
        let summary = summary_of(&connections);
        [summary.requirement, summary.test_plan, summary.quality]
    }

    #[test]
    fn complete_graph_has_no_violation_even_with_a_design_without_risk() {
        assert_eq!(found(&complete_docs(), &COMPLETE_EDGES), []);
    }

    #[test]
    fn violations_name_the_contract_the_document_and_the_reason() {
        let mut docs = vec![
            item("CASE-1", TEST_CASE),
            item("QA-1", QUALITY),
            item("REQ-1", REQUIREMENT),
            item("RISK-1", RISK),
            item("TC-1", TEST_CONDITION),
            item("UC-1", USE_CASE),
            item("UC-2", USE_CASE),
            item("TP-1", TEST_PLAN),
        ];
        set_status(&mut docs, "UC-2", "deprecated");
        set_status(&mut docs, "TP-1", "deprecated");
        let edges = [(DERIVES_FROM, "REQ-1", "UC-2"), (FOLLOWS, "CASE-1", "TP-1")];

        let violations = violations_of(
            &exclude(&QUALITY_CHARACTERISTICS[1..]),
            &connect(&docs, &edges),
        );

        let rows: Vec<_> = violations
            .iter()
            .map(|v| {
                let subject = match v.subject {
                    Subject::Document(doc) => doc.doc.id.as_str(),
                    Subject::Value(value) => value,
                    Subject::File(ref path) => panic!("unexpected file subject: {path:?}"),
                    Subject::TestAsset(ref asset) => panic!("unexpected asset subject: {asset}"),
                };
                (v.contract, subject, v.message.as_str())
            })
            .collect();
        assert_eq!(
            rows,
            [
                (
                    "uncovered_test_condition",
                    "TC-1",
                    "is not covered by an active test_case"
                ),
                (
                    "unmitigated_risk",
                    "RISK-1",
                    "is not mitigated by an active test_condition"
                ),
                (
                    "unthreatened_requirement",
                    "REQ-1",
                    "is not threatened by an active risk and has no risk_exempt"
                ),
                (
                    "unsatisfied_quality",
                    "QA-1",
                    "is not satisfied by an active infrastructure and has no infrastructure_exempt"
                ),
                (
                    "use_case_without_requirement",
                    "UC-1",
                    "has no active requirement"
                ),
                (
                    "requirement_under_deprecated_use_case",
                    "REQ-1",
                    "derives only from deprecated use_cases"
                ),
                (
                    "test_case_under_deprecated_test_plan",
                    "CASE-1",
                    "follows only deprecated test_plans"
                ),
                (
                    "quality_characteristic_without_risk",
                    "functional_suitability",
                    "has no active risk and is not excluded in the config file"
                ),
            ]
        );
    }

    #[test]
    fn deprecating_one_end_of_an_edge_reports_only_the_other_end() {
        for (deprecated, contract, reported) in [
            ("CASE-1", "uncovered_test_condition", "TC-1"),
            ("TC-1", "unmitigated_risk", "RISK-1"),
            ("RISK-1", "unthreatened_requirement", "REQ-1"),
            ("INF-1", "unsatisfied_quality", "QA-1"),
            ("REQ-1", "use_case_without_requirement", "UC-1"),
            ("UC-1", "requirement_under_deprecated_use_case", "REQ-1"),
            ("TP-1", "test_case_under_deprecated_test_plan", "CASE-1"),
        ] {
            let mut docs = complete_docs();
            set_status(&mut docs, deprecated, "deprecated");

            assert_eq!(
                found(&docs, &COMPLETE_EDGES),
                [(contract, reported.to_string())],
                "{deprecated}"
            );
        }
    }

    #[test]
    fn edges_from_custom_types_do_not_connect() {
        for (id, contract, reported) in [
            ("CASE-1", "uncovered_test_condition", "TC-1"),
            ("TC-1", "unmitigated_risk", "RISK-1"),
            ("RISK-1", "unthreatened_requirement", "REQ-1"),
            ("INF-1", "unsatisfied_quality", "QA-1"),
            ("REQ-1", "use_case_without_requirement", "UC-1"),
        ] {
            let mut docs = complete_docs();
            let source = docs.iter_mut().find(|d| d.doc.id == id).unwrap();
            source.doc.type_id = SPEC.to_string();

            assert_eq!(
                found(&docs, &COMPLETE_EDGES),
                [(contract, reported.to_string())],
                "{id}"
            );
        }
    }

    #[test]
    fn draft_items_connect_and_are_reported() {
        let mut docs = complete_docs();
        for doc in &mut docs {
            doc.doc.status = Some("draft".to_string());
        }

        assert_eq!(found(&docs, &COMPLETE_EDGES), []);
        assert_eq!(
            found(&docs, &[]),
            [
                ("uncovered_test_condition", "TC-1".to_string()),
                ("unmitigated_risk", "RISK-1".to_string()),
                ("unthreatened_requirement", "REQ-1".to_string()),
                ("unsatisfied_quality", "QA-1".to_string()),
                ("use_case_without_requirement", "UC-1".to_string()),
            ]
        );
    }

    #[test]
    fn deprecated_items_are_not_reported() {
        let mut docs = complete_docs();
        for doc in &mut docs {
            doc.doc.status = Some("deprecated".to_string());
        }

        assert_eq!(found(&docs, &COMPLETE_EDGES), []);
        assert_eq!(found(&docs, &[]), []);
    }

    #[test]
    fn one_active_parent_is_enough_and_no_parent_is_not_reported() {
        let mut docs = complete_docs();
        docs.extend([
            item("UC-2", USE_CASE),
            item("TP-2", TEST_PLAN),
            with_field("REQ-2", REQUIREMENT, RISK_EXEMPT, "理由"),
            item("CASE-2", TEST_CASE),
        ]);
        set_status(&mut docs, "UC-2", "deprecated");
        set_status(&mut docs, "TP-2", "deprecated");
        let mut edges = COMPLETE_EDGES.to_vec();
        edges.extend([(DERIVES_FROM, "REQ-1", "UC-2"), (FOLLOWS, "CASE-1", "TP-2")]);

        assert_eq!(found(&docs, &edges), []);
    }

    #[test]
    fn documents_are_reported_in_id_order_within_a_contract() {
        let docs = ["UC-3", "UC-1", "UC-2"].map(|id| item(id, USE_CASE));

        assert_eq!(
            found(&docs, &[]),
            ["UC-1", "UC-2", "UC-3"].map(|id| ("use_case_without_requirement", id.to_string()))
        );
    }

    #[test]
    fn exempt_items_leave_the_gaps_and_the_denominator_unless_the_value_is_empty() {
        for (value, exempt) in [("理由", true), ("  ", true), ("", false)] {
            let docs = [
                with_field("REQ-1", REQUIREMENT, RISK_EXEMPT, value),
                with_field("QA-1", QUALITY, INFRASTRUCTURE_EXEMPT, value),
            ];
            let connections = connect(&docs, &[]);
            let summary = summary_of(&connections);

            if exempt {
                assert_eq!(found(&docs, &[]), [], "{value:?}");
                assert_eq!(listed(&summary.exempt), ["REQ-1"], "{value:?}");
                assert_eq!(listed(&summary.exempt_quality), ["QA-1"], "{value:?}");
            } else {
                assert_eq!(
                    found(&docs, &[]),
                    [
                        ("unthreatened_requirement", "REQ-1".to_string()),
                        ("unsatisfied_quality", "QA-1".to_string()),
                    ]
                );
                assert!(summary.exempt.is_empty() && summary.exempt_quality.is_empty());
            }
            let total = usize::from(!exempt);
            assert_eq!(summary.requirement, reach(total, 0), "{value:?}");
            assert_eq!(summary.quality, reach(total, 0), "{value:?}");
        }
    }

    #[test]
    fn human_judgement_is_listed_unless_empty_and_does_not_hide_the_gap() {
        let docs = [
            with_field("TC-1", TEST_CONDITION, HUMAN_JUDGEMENT, "理由"),
            with_field("TC-2", TEST_CONDITION, HUMAN_JUDGEMENT, " "),
            with_field("TC-3", TEST_CONDITION, HUMAN_JUDGEMENT, ""),
        ];

        let connections = connect(&docs, &[]);

        assert_eq!(
            listed(&summary_of(&connections).human_judgement),
            ["TC-1", "TC-2"]
        );
        assert_eq!(
            found(&docs, &[]),
            ["TC-1", "TC-2", "TC-3"].map(|id| ("uncovered_test_condition", id.to_string()))
        );
    }

    #[test]
    fn lists_hold_active_items_of_the_named_type_in_id_order() {
        let mut docs = Vec::new();
        for (type_id, prefix, field) in [
            (REQUIREMENT, "REQ", RISK_EXEMPT),
            (QUALITY, "QA", INFRASTRUCTURE_EXEMPT),
            (TEST_CONDITION, "TC", HUMAN_JUDGEMENT),
        ] {
            docs.extend(
                [3, 1, 2].map(|n| with_field(&format!("{prefix}-{n}"), type_id, field, "理由")),
            );
            set_status(&mut docs, &format!("{prefix}-2"), "deprecated");
            docs.push(with_field(&format!("SPEC-{prefix}"), SPEC, field, "理由"));
        }

        let connections = connect(&docs, &[]);
        let summary = summary_of(&connections);

        assert_eq!(listed(&summary.exempt), ["REQ-1", "REQ-3"]);
        assert_eq!(listed(&summary.exempt_quality), ["QA-1", "QA-3"]);
        assert_eq!(listed(&summary.human_judgement), ["TC-1", "TC-3"]);
    }

    #[test]
    fn characteristics_without_risk_follow_the_fixed_order_even_on_an_empty_graph() {
        assert_eq!(
            missing_characteristics(&[], &[]),
            [
                "functional_suitability",
                "performance_efficiency",
                "compatibility",
                "interaction_capability",
                "reliability",
                "security",
                "maintainability",
                "flexibility",
                "safety",
            ]
        );
    }

    #[test]
    fn only_active_risks_and_exclusions_remove_a_characteristic() {
        let risk = |id: &str, value: &str| with_field(id, RISK, QUALITY_CHARACTERISTIC, value);
        let mut docs = vec![
            risk("RISK-1", "reliability"),
            risk("RISK-2", "security"),
            risk("RISK-3", "safety"),
            with_field("SPEC-1", SPEC, QUALITY_CHARACTERISTIC, "flexibility"),
        ];
        set_status(&mut docs, "RISK-2", "draft");
        set_status(&mut docs, "RISK-3", "deprecated");
        let exclusions = exclude(&["performance_efficiency", "maintainability"]);

        assert_eq!(
            missing_characteristics(&exclusions, &docs),
            [
                "functional_suitability",
                "compatibility",
                "interaction_capability",
                "flexibility",
                "safety",
            ]
        );
    }

    #[test]
    fn each_characteristic_is_removed_by_its_own_risk_or_exclusion() {
        for name in QUALITY_CHARACTERISTICS {
            let rest: Vec<_> = QUALITY_CHARACTERISTICS
                .into_iter()
                .filter(|c| *c != name)
                .collect();
            let risk = with_field("RISK-1", RISK, QUALITY_CHARACTERISTIC, name);

            assert_eq!(missing_characteristics(&[], &[risk]), rest);
            assert_eq!(missing_characteristics(&exclude(&[name]), &[]), rest);
        }
    }

    #[test]
    fn reach_counts_chains_that_arrive_at_the_last_item() {
        assert_eq!(
            reaches(&complete_docs(), &COMPLETE_EDGES),
            [reach(1, 1), reach(1, 1), reach(1, 1)]
        );
    }

    #[test]
    fn reach_stops_at_deprecated_and_custom_type_items() {
        for (id, expected) in [
            ("RISK-1", [reach(1, 0), reach(1, 1), reach(1, 1)]),
            ("TC-1", [reach(1, 0), reach(1, 1), reach(1, 1)]),
            ("CASE-1", [reach(1, 0), reach(1, 0), reach(1, 1)]),
            ("INF-1", [reach(1, 1), reach(1, 1), reach(1, 0)]),
        ] {
            let mut deprecated = complete_docs();
            set_status(&mut deprecated, id, "deprecated");
            let mut custom = complete_docs();
            let source = custom.iter_mut().find(|d| d.doc.id == id).unwrap();
            source.doc.type_id = SPEC.to_string();

            assert_eq!(reaches(&deprecated, &COMPLETE_EDGES), expected, "{id}");
            assert_eq!(reaches(&custom, &COMPLETE_EDGES), expected, "{id}");
        }
    }

    #[test]
    fn requirement_reached_only_through_a_design_is_not_counted() {
        let edges = COMPLETE_EDGES.map(|edge| match edge {
            (THREATENS, from, _) => (THREATENS, from, "DSG-1"),
            other => other,
        });

        assert_eq!(reaches(&complete_docs(), &edges)[0], reach(1, 0));
    }

    #[test]
    fn ratio_is_not_rounded() {
        let mut docs = complete_docs();
        docs.extend(["REQ-2", "REQ-3"].map(|id| item(id, REQUIREMENT)));

        let requirement = reaches(&docs, &COMPLETE_EDGES)[0];

        assert_eq!(requirement, reach(3, 1));
        assert_eq!(requirement.ratio(), 1.0 / 3.0);
    }

    #[test]
    fn ratio_is_one_when_nothing_is_counted() {
        let exempt = [
            with_field("REQ-1", REQUIREMENT, RISK_EXEMPT, "理由"),
            with_field("QA-1", QUALITY, INFRASTRUCTURE_EXEMPT, "理由"),
        ];
        let mut deprecated = complete_docs();
        for doc in &mut deprecated {
            doc.doc.status = Some("deprecated".to_string());
        }

        for docs in [&[][..], &exempt, &deprecated] {
            for rate in reaches(docs, &COMPLETE_EDGES) {
                assert_eq!(rate, reach(0, 0));
                assert_eq!(rate.ratio(), 1.0);
            }
        }
    }
}
