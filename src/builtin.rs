//! 組み込みの 12 型・11 組の relation・フィールドの定義と、検査や生成が使う組み込みの名前を持つ。
//! 適用先の製品の値（section の値、用語の別言語の名前）はここに持たず、設定から生成する。

/// 型の名前。
pub const SOLUTION: &str = "solution";
pub const USE_CASE: &str = "use_case";
pub const REQUIREMENT: &str = "requirement";
pub const DESIGN: &str = "design";
pub const QUALITY: &str = "quality";
pub const TEST_PLAN: &str = "test_plan";
pub const INFRASTRUCTURE: &str = "infrastructure";
pub const ADR: &str = "adr";
pub const UBIQUITOUS_TERM: &str = "ubiquitous_term";
pub const RISK: &str = "risk";
pub const TEST_CONDITION: &str = "test_condition";
pub const TEST_CASE: &str = "test_case";

/// 置き場所が `docs/test/<区分>/` に決まっていて、設定に置き場所を書かない型。
pub const FIXED_LOCATION_TYPES: [&str; 2] = [TEST_CONDITION, TEST_CASE];

/// テストの区分ごとの置き場所の親。設定ファイルのあるディレクトリからの相対パス。
pub const TEST_ROOT: &str = "docs/test";

/// mitodoke がどの型にも生成するフィールドと、設定の section から生成するフィールドの名前。
pub const STATUS: &str = "status";
pub const STALE_AFTER: &str = "stale_after";
pub const SECTION: &str = "section";

/// risk の採点の組み込みの軸と、導出する level のフィールド。
pub const LIKELIHOOD: &str = "likelihood";
pub const IMPACT: &str = "impact";
pub const LEVEL: &str = "level";
/// 採点の軸と level の値。並びは model.yaml の enum の並び。
pub const SCORE_VALUES: [&str; 3] = ["high", "medium", "low"];

/// risk の品質特性の値。並びは model.yaml の enum の並び。
pub const QUALITY_CHARACTERISTICS: [&str; 9] = [
    "functional_suitability",
    "performance_efficiency",
    "compatibility",
    "interaction_capability",
    "reliability",
    "security",
    "maintainability",
    "flexibility",
    "safety",
];

/// 用語の別言語の名前のフィールドの名前の接頭辞。
pub const TERM_NAME_PREFIX: &str = "name_";

/// 契約が読むフィールドの名前。
pub const RISK_EXEMPT: &str = "risk_exempt";
pub const INFRASTRUCTURE_EXEMPT: &str = "infrastructure_exempt";
pub const HUMAN_JUDGEMENT: &str = "human_judgement";
pub const RESOURCE: &str = "resource";
pub const QUALITY_CHARACTERISTIC: &str = "quality_characteristic";

/// 契約が数える relation の名前。
pub const REFINES: &str = "refines";
pub const DERIVES_FROM: &str = "derives_from";
pub const SATISFIES: &str = "satisfies";
pub const THREATENS: &str = "threatens";
pub const MITIGATES: &str = "mitigates";
pub const COVERS: &str = "covers";
pub const FOLLOWS: &str = "follows";
pub const SUPERSEDES: &str = "supersedes";

/// 上流の変更を下流の再確認待ちに伝播させる組み込みの relation。張る側が下流、張られる側が上流になる。
pub const PROPAGATING_RELATIONS: [&str; 7] = [
    REFINES,
    DERIVES_FROM,
    SATISFIES,
    THREATENS,
    MITIGATES,
    COVERS,
    FOLLOWS,
];

/// 強さを設定できる契約の名前。`check` の結果の item を並べる順に置き、実装した契約だけを入れる。
/// 構造の契約は既定で失敗、つながりの欠けと見直しの義務の契約は既定で報告にする。
pub const STRUCTURAL_CONTRACTS: &[&str] = &[
    "duplicate_identifier",
    "invalid_metadata",
    "broken_reference",
    "circular_reference",
    "invalid_relationship",
    "redundant_relationship",
    "orphan_item",
    "invalid_id",
    "malformed_frontmatter",
    "misplaced_id",
    "test_asset_not_one_to_one",
    "mismatched_risk_level",
    "supersedes_non_deprecated_adr",
    "outdated_file",
    "test_case_without_covers_or_follows",
    "undeclared_frontmatter_key",
    "invalid_okf_key",
    "okf_constraint_violation",
    "misplaced_item",
    "duplicate_test_asset",
    "inconsistent_test_design_json",
];
pub const CONNECTION_CONTRACTS: &[&str] = &[
    "uncovered_test_condition",
    "unmitigated_risk",
    "unthreatened_requirement",
    "unsatisfied_quality",
    "use_case_without_requirement",
    "requirement_under_deprecated_use_case",
    "test_case_under_deprecated_test_plan",
    "quality_characteristic_without_risk",
];
pub const REVIEW_OBLIGATION_CONTRACTS: &[&str] = &[
    "stale_item",
    "generated_not_updated",
    "unverified_high_risk",
    "unverified_validation",
    "expired_item",
    "stale_after_beyond_interval",
];

/// テスト設計の技法を書くフィールドの名前。
pub const TECHNIQUE: &str = "technique";

/// どの型の item も frontmatter に持てる OKF のキーと sara のキー。フィールドの名前に使えない。
pub const OKF_KEYS: [&str; 4] = ["generated", "verified", "sources", "stale_after"];
pub const SARA_KEYS: [&str; 4] = ["id", "type", "name", "description"];

/// 独自のフィールドの名前に使えない名前。mitodoke が生成するフィールドと、OKF のキーと sara のキー。
pub const RESERVED_FIELDS: [&str; 10] = [
    STATUS,
    STALE_AFTER,
    SECTION,
    OKF_KEYS[0],
    OKF_KEYS[1],
    OKF_KEYS[2],
    SARA_KEYS[0],
    SARA_KEYS[1],
    SARA_KEYS[2],
    SARA_KEYS[3],
];

/// すべての型の ID の書式。
pub const ID_FORMAT: &str = "{prefix}-{uuid4}";

/// フィールドの値の型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    Text,
    Date,
    Enum(&'static [&'static str]),
    /// `!list text`。
    TextList,
}

/// フィールド 1 つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldDef {
    pub name: &'static str,
    pub display_name: &'static str,
    pub field_type: FieldType,
    pub required: bool,
    pub placeholder: Option<&'static str>,
}

/// 型 1 つ。`fields` は組み込みのフィールドで、`status`・`stale_after`・`section` を含めない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeDef {
    pub id: &'static str,
    pub display_name: &'static str,
    pub prefix: &'static str,
    pub parent_types: &'static [&'static str],
    pub fields: &'static [FieldDef],
    /// relation の id と張り先の型の組。
    pub allowed_targets: &'static [(&'static str, &'static [&'static str])],
    /// `stale_after` を必須にするか。
    pub stale_after_required: bool,
}

/// relation の向き。逆の relation の向きは、上流なら下流、peer なら peer にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Upstream,
    Peer,
}

/// relation の組 1 つ。`id` が primary の側で、`inverse` がその逆。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationDef {
    pub id: &'static str,
    pub display_name: &'static str,
    pub inverse: &'static str,
    pub inverse_display_name: &'static str,
    pub direction: Direction,
}

/// どの型にも生成する `status`。
pub const STATUS_FIELD: FieldDef = FieldDef {
    name: STATUS,
    display_name: "Status",
    field_type: FieldType::Enum(&["draft", "stable", "deprecated"]),
    required: true,
    placeholder: Some("stable"),
};

const fn score(name: &'static str, display_name: &'static str) -> FieldDef {
    FieldDef {
        name,
        display_name,
        field_type: FieldType::Enum(&SCORE_VALUES),
        required: true,
        placeholder: Some("medium"),
    }
}

const fn text(name: &'static str, display_name: &'static str) -> FieldDef {
    FieldDef {
        name,
        display_name,
        field_type: FieldType::Text,
        required: false,
        placeholder: None,
    }
}

/// 組み込みの 12 型。並びは生成する model.yaml の並び。
pub const TYPES: [TypeDef; 12] = [
    TypeDef {
        id: SOLUTION,
        display_name: "Solution",
        prefix: "SOL",
        parent_types: &[],
        fields: &[],
        allowed_targets: &[],
        stale_after_required: true,
    },
    TypeDef {
        id: USE_CASE,
        display_name: "Use Case",
        prefix: "UC",
        parent_types: &[SOLUTION],
        fields: &[],
        allowed_targets: &[(REFINES, &[SOLUTION])],
        stale_after_required: false,
    },
    TypeDef {
        id: REQUIREMENT,
        display_name: "Requirement",
        prefix: "REQ",
        parent_types: &[USE_CASE],
        fields: &[text(RISK_EXEMPT, "Risk Exempt")],
        allowed_targets: &[(DERIVES_FROM, &[USE_CASE]), ("depends_on", &[REQUIREMENT])],
        stale_after_required: false,
    },
    TypeDef {
        id: DESIGN,
        display_name: "Design",
        prefix: "DSG",
        parent_types: &[REQUIREMENT, TEST_PLAN],
        fields: &[],
        allowed_targets: &[
            (SATISFIES, &[REQUIREMENT, TEST_PLAN]),
            ("depends_on", &[DESIGN]),
        ],
        stale_after_required: false,
    },
    TypeDef {
        id: QUALITY,
        display_name: "Quality",
        prefix: "QA",
        parent_types: &[SOLUTION],
        fields: &[
            FieldDef {
                name: "review_question_for",
                display_name: "Review Question For",
                field_type: FieldType::Enum(&[SOLUTION, USE_CASE]),
                required: false,
                placeholder: None,
            },
            text(INFRASTRUCTURE_EXEMPT, "Infrastructure Exempt"),
        ],
        allowed_targets: &[(DERIVES_FROM, &[SOLUTION]), ("depends_on", &[QUALITY])],
        stale_after_required: false,
    },
    TypeDef {
        id: TEST_PLAN,
        display_name: "Test Plan",
        prefix: "TP",
        parent_types: &[SOLUTION],
        fields: &[],
        allowed_targets: &[(DERIVES_FROM, &[SOLUTION]), ("depends_on", &[TEST_PLAN])],
        stale_after_required: false,
    },
    TypeDef {
        id: INFRASTRUCTURE,
        display_name: "Infrastructure",
        prefix: "INF",
        parent_types: &[QUALITY, DESIGN],
        fields: &[],
        allowed_targets: &[
            (SATISFIES, &[QUALITY, DESIGN]),
            ("depends_on", &[INFRASTRUCTURE]),
        ],
        stale_after_required: false,
    },
    TypeDef {
        id: ADR,
        display_name: "Architecture Decision Record",
        prefix: "ADR",
        parent_types: &[],
        fields: &[],
        allowed_targets: &[
            (
                "justifies",
                &[REQUIREMENT, DESIGN, INFRASTRUCTURE, QUALITY, TEST_PLAN],
            ),
            (SUPERSEDES, &[ADR]),
            ("references", &[ADR]),
        ],
        stale_after_required: false,
    },
    TypeDef {
        id: UBIQUITOUS_TERM,
        display_name: "Ubiquitous Term",
        prefix: "UBQ",
        parent_types: &[],
        fields: &[FieldDef {
            name: "avoid",
            display_name: "Avoid",
            field_type: FieldType::TextList,
            required: false,
            placeholder: None,
        }],
        allowed_targets: &[],
        stale_after_required: false,
    },
    TypeDef {
        id: RISK,
        display_name: "Risk",
        prefix: "RISK",
        parent_types: &[REQUIREMENT, DESIGN],
        fields: &[
            score(LIKELIHOOD, "Likelihood"),
            score(IMPACT, "Impact"),
            score(LEVEL, "Level"),
            FieldDef {
                name: QUALITY_CHARACTERISTIC,
                display_name: "Quality Characteristic",
                field_type: FieldType::Enum(&QUALITY_CHARACTERISTICS),
                required: true,
                placeholder: None,
            },
        ],
        allowed_targets: &[(THREATENS, &[REQUIREMENT, DESIGN])],
        stale_after_required: false,
    },
    TypeDef {
        id: TEST_CONDITION,
        display_name: "Test Condition",
        prefix: "TC",
        parent_types: &[RISK],
        fields: &[
            text(HUMAN_JUDGEMENT, "Human Judgement"),
            FieldDef {
                name: TECHNIQUE,
                display_name: "Technique",
                field_type: FieldType::Enum(&[
                    "equivalence_partitioning",
                    "boundary_value_analysis",
                    "decision_table",
                    "state_transition",
                    "combinatorial",
                    "cfd",
                ]),
                required: false,
                placeholder: None,
            },
        ],
        allowed_targets: &[(MITIGATES, &[RISK])],
        stale_after_required: false,
    },
    TypeDef {
        id: TEST_CASE,
        display_name: "Test Case",
        prefix: "CASE",
        parent_types: &[TEST_CONDITION, TEST_PLAN],
        fields: &[FieldDef {
            name: RESOURCE,
            display_name: "Resource",
            field_type: FieldType::Text,
            required: true,
            placeholder: Some("path/to/test-asset"),
        }],
        allowed_targets: &[(COVERS, &[TEST_CONDITION]), (FOLLOWS, &[TEST_PLAN])],
        stale_after_required: false,
    },
];

/// 組み込みの 11 組の relation。並びは生成する model.yaml の並び。
pub const RELATIONS: [RelationDef; 11] = [
    RelationDef {
        id: REFINES,
        display_name: "Refines",
        inverse: "is_refined_by",
        inverse_display_name: "Is refined by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: DERIVES_FROM,
        display_name: "Derives from",
        inverse: "derives",
        inverse_display_name: "Derives",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: SATISFIES,
        display_name: "Satisfies",
        inverse: "is_satisfied_by",
        inverse_display_name: "Is satisfied by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: "depends_on",
        display_name: "Depends on",
        inverse: "is_required_by",
        inverse_display_name: "Is required by",
        direction: Direction::Peer,
    },
    RelationDef {
        id: "justifies",
        display_name: "Justifies",
        inverse: "justified_by",
        inverse_display_name: "Justified by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: SUPERSEDES,
        display_name: "Supersedes",
        inverse: "superseded_by",
        inverse_display_name: "Superseded by",
        direction: Direction::Peer,
    },
    RelationDef {
        id: "references",
        display_name: "References",
        inverse: "is_referenced_by",
        inverse_display_name: "Is referenced by",
        direction: Direction::Peer,
    },
    RelationDef {
        id: THREATENS,
        display_name: "Threatens",
        inverse: "is_threatened_by",
        inverse_display_name: "Is threatened by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: MITIGATES,
        display_name: "Mitigates",
        inverse: "is_mitigated_by",
        inverse_display_name: "Is mitigated by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: COVERS,
        display_name: "Covers",
        inverse: "is_covered_by",
        inverse_display_name: "Is covered by",
        direction: Direction::Upstream,
    },
    RelationDef {
        id: FOLLOWS,
        display_name: "Follows",
        inverse: "is_followed_by",
        inverse_display_name: "Is followed by",
        direction: Direction::Upstream,
    },
];

/// 設定に導出表が無いときの level の導出表。軸は `likelihood`・`impact` の順で、最後の値が level。
pub const DEFAULT_RISK_MATRIX: [[&str; 3]; 9] = [
    ["high", "high", "high"],
    ["high", "medium", "high"],
    ["high", "low", "medium"],
    ["medium", "high", "high"],
    ["medium", "medium", "medium"],
    ["medium", "low", "low"],
    ["low", "high", "medium"],
    ["low", "medium", "low"],
    ["low", "low", "low"],
];

/// 強さを設定できる契約の名前のすべてを、結果の item を並べる順に返す。
pub fn inspections() -> impl Iterator<Item = &'static str> {
    STRUCTURAL_CONTRACTS
        .iter()
        .chain(CONNECTION_CONTRACTS)
        .chain(REVIEW_OBLIGATION_CONTRACTS)
        .copied()
}

/// 名前が組み込みの型ならその定義を返す。
pub fn type_def(id: &str) -> Option<&'static TypeDef> {
    TYPES.iter().find(|t| t.id == id)
}

/// 名前が組み込みの relation かその逆の relation かを返す。
pub fn is_relation(id: &str) -> bool {
    RELATIONS.iter().any(|r| r.id == id || r.inverse == id)
}
