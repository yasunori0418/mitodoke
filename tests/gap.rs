//! サブコマンド `gap` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use common::{Run, fixture, mitodoke, mitodoke_env};
use serde_json::{Value, json};
use tempfile::TempDir;

/// 文書を対象にする 7 つの契約と指摘の文。節の順に並べる。
const CONTRACTS: [(&str, &str); 7] = [
    (
        "uncovered_test_condition",
        "is not covered by an active test_case",
    ),
    (
        "unmitigated_risk",
        "is not mitigated by an active test_condition",
    ),
    (
        "unthreatened_requirement",
        "is not threatened by an active risk and has no risk_exempt",
    ),
    (
        "unsatisfied_quality",
        "is not satisfied by an active infrastructure and has no infrastructure_exempt",
    ),
    ("use_case_without_requirement", "has no active requirement"),
    (
        "requirement_under_deprecated_use_case",
        "derives only from deprecated use_cases",
    ),
    (
        "test_case_under_deprecated_test_plan",
        "follows only deprecated test_plans",
    ),
];

const CHARACTERISTIC: &str = "quality_characteristic_without_risk";

/// 9 つの品質特性の並び。
const CHARACTERISTICS: [&str; 9] = [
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

const UC: &str = "docs/use-cases/uc.md";
const REQ: &str = "docs/requirements/req.md";
const REQ_EXEMPT: &str = "docs/requirements/exempt.md";
const RISK: &str = "docs/risks/risk.md";
const TC: &str = "docs/test/general/tc.md";
const CASE: &str = "docs/test/general/case.md";
const QA_EXEMPT: &str = "docs/quality/exempt.md";
const INF: &str = "docs/infrastructure/inf.md";

fn id(prefix: &str, n: u32) -> String {
    format!("{prefix}-00000000-0000-4000-8000-{n:012}")
}

/// frontmatter の relation 1 つ。
fn relation(name: &str, prefix: &str, n: u32) -> String {
    format!("{name}:\n  - \"{}\"\n", id(prefix, n))
}

/// item を加え、相対パスを返す。ファイル名は番号の大きいものほど前に並ぶ名前にして、ID の順と食い違わせる。
fn add(dir: &Path, prefix: &str, n: u32, lines: &str) -> String {
    let (location, type_id, fields) = match prefix {
        "UC" => ("use-cases", "use_case", ""),
        "REQ" => ("requirements", "requirement", ""),
        "RISK" => (
            "risks",
            "risk",
            "section: general\nlikelihood: low\nimpact: low\nlevel: low\nquality_characteristic: reliability\n",
        ),
        "TC" => ("test/general", "test_condition", ""),
        "CASE" => ("test/general", "test_case", "resource: \"tests/y.rs\"\n"),
        "TP" => ("test-plan", "test_plan", ""),
        "QA" => ("quality", "quality", ""),
        "SPEC" => ("specs", "spec", ""),
        _ => panic!("{prefix}"),
    };
    let path = format!("docs/{location}/{:03}.md", 999 - n);
    let content = format!(
        "---\nid: \"{}\"\ntype: {type_id}\nname: \"{}\"\nstatus: stable\n{fields}{lines}---\n",
        id(prefix, n),
        name(prefix, n)
    );
    fs::write(dir.join(&path), content).unwrap();
    path
}

/// `add` で加えた item の name。
fn name(prefix: &str, n: u32) -> String {
    format!("追加 {prefix} {n}")
}

fn replace(dir: &Path, path: &str, from: &str, to: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    assert!(content.contains(from), "{path} does not contain {from}");
    fs::write(dir.join(path), content.replace(from, to)).unwrap();
}

fn set_status(dir: &Path, path: &str, status: &str) {
    replace(dir, path, "status: stable", &format!("status: {status}"));
}

/// frontmatter の status の後ろに行を足す。
fn add_lines(dir: &Path, path: &str, lines: &str) {
    replace(
        dir,
        path,
        "status: stable\n",
        &format!("status: stable\n{lines}"),
    );
}

/// 対象外の宣言を、渡した特性だけの宣言に置き換える。
fn exclude(dir: &Path, characteristics: &[&str]) {
    let entries: String = characteristics
        .iter()
        .map(|c| format!("  - {{quality_characteristic: {c}, reason: 理由}}\n"))
        .collect();
    set_exclusions(
        dir,
        &format!("quality_characteristic_exclusions:\n{entries}"),
    );
}

fn set_exclusions(dir: &Path, exclusions: &str) {
    let path = dir.join("mitodoke.yaml");
    let config = fs::read_to_string(&path).unwrap();
    let (head, _) = config
        .split_once("quality_characteristic_exclusions:")
        .unwrap();
    fs::write(path, format!("{head}{exclusions}")).unwrap();
}

/// 契約 1 つだけに反する item を加え、その name とパスを返す。番号は `n` と `n + 1` を使う。
fn break_contract(dir: &Path, contract: &str, n: u32) -> (String, String) {
    let (prefix, lines) = match contract {
        "uncovered_test_condition" => ("TC", relation("mitigates", "RISK", 6)),
        "unmitigated_risk" => ("RISK", relation("threatens", "REQ", 3)),
        "unthreatened_requirement" => ("REQ", relation("derives_from", "UC", 2)),
        "unsatisfied_quality" => ("QA", relation("derives_from", "SOL", 1)),
        "use_case_without_requirement" => ("UC", relation("refines", "SOL", 1)),
        "requirement_under_deprecated_use_case" => {
            let parent = add(dir, "UC", n + 1, &relation("refines", "SOL", 1));
            set_status(dir, &parent, "deprecated");
            let parent = relation("derives_from", "UC", n + 1);
            ("REQ", format!("risk_exempt: \"理由\"\n{parent}"))
        }
        "test_case_under_deprecated_test_plan" => {
            let plan = add(dir, "TP", n + 1, &relation("derives_from", "SOL", 1));
            set_status(dir, &plan, "deprecated");
            let plan = relation("follows", "TP", n + 1);
            ("CASE", relation("covers", "TC", 7) + &plan)
        }
        _ => panic!("{contract}"),
    };
    let path = add(dir, prefix, n, &lines);
    (name(prefix, n), path)
}

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// `gap --json` を実行し、exit code を確かめてエンベロープを返す。
fn gap(dir: &TempDir, code: i32) -> Value {
    let run = mitodoke(dir.path(), &["--json", "gap"]);
    assert_eq!(run.code, Some(code), "{run:?}");
    envelope(&run)
}

fn items(v: &Value) -> &Vec<Value> {
    v["results"][0]["result"]["items"].as_array().unwrap()
}

/// 該当した item の `kind` と `label` の組。
fn found(v: &Value) -> Vec<(&str, &str)> {
    items(v)
        .iter()
        .map(|i| (i["kind"].as_str().unwrap(), i["label"].as_str().unwrap()))
        .collect()
}

fn info(v: &Value) -> &Value {
    &v["results"][0]["result"]["info"]
}

/// 情報の一覧の name の列。
fn listed<'a>(v: &'a Value, key: &str) -> Vec<&'a str> {
    let rows = info(v)[key].as_array().unwrap();
    rows.iter().map(|r| r["name"].as_str().unwrap()).collect()
}

/// requirement・test_plan・quality の到達率の、分母と分子の組。
fn reach(v: &Value) -> [(u64, u64); 3] {
    ["requirement", "test_plan", "quality"].map(|key| {
        let rate = &info(v)["reach"][key];
        let count = |key: &str| rate[key].as_u64().unwrap();
        (count("total"), count("reached"))
    })
}

/// 実行した mitodoke が名指す絶対パス。作業ディレクトリのシンボリックリンクは解決された形になる。
fn absolute(dir: &Path, name: &str) -> String {
    format!("{}/{name}", canonical(dir))
}

fn canonical(dir: &Path) -> String {
    dir.canonicalize().unwrap().display().to_string()
}

/// exit code 2 の結果が、結果を持たず、読んだ設定ファイルを記録することを確かめ、`errors[]` を返す。
/// text の診断が同じ誤りを 1 行ずつ標準エラーに出すことも確かめる。
fn errors(dir: &TempDir) -> Vec<Value> {
    let v = gap(dir, 2);
    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], true, "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}), "{v}");
    let errors = v["errors"].as_array().unwrap().clone();
    let text = mitodoke(dir.path(), &["gap"]);
    let expected: String = errors
        .iter()
        .map(|e| format!("error: {}\n", e["message"].as_str().unwrap()))
        .collect();
    assert_eq!(
        (text.code, text.stdout.as_str(), text.stderr),
        (Some(2), "", expected)
    );
    errors
}

/// ディレクトリの下のファイルのすべての、相対パスと中身。
fn snapshot(dir: &Path) -> BTreeMap<String, String> {
    fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, found);
            } else {
                let name = path.strip_prefix(base).unwrap().display().to_string();
                found.insert(name, fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

#[test]
fn complete_graph_exits_zero_with_info_lists_and_reach() {
    let dir = fixture("gap");

    let v = gap(&dir, 0);

    assert_eq!(v["command"], "gap");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["status"], "success");
    assert!(v.get("errors").is_none(), "{v}");
    assert_eq!(v["workingDirectory"], canonical(dir.path()));
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    let result = &v["results"][0]["result"];
    assert!(result.get("changes").is_none(), "{v}");
    assert_eq!(found(&v), []);
    let full = json!({"total": 1, "reached": 1, "ratio": 1.0});
    assert_eq!(
        *info(&v),
        json!({
            "exempt": [{"id": id("REQ", 4), "name": "免除の要件", "file": REQ_EXEMPT}],
            "exempt_quality": [{"id": id("QA", 11), "name": "免除の規範", "file": QA_EXEMPT}],
            "human_judgement": [],
            "reach": {"requirement": full, "test_plan": full, "quality": full},
        })
    );
}

#[test]
fn each_missing_connection_alone_is_one_failed_item() {
    for (contract, message) in CONTRACTS {
        let dir = fixture("gap");
        let (label, path) = break_contract(dir.path(), contract, 20);

        let v = gap(&dir, 1);

        assert_eq!(found(&v), [(contract, label.as_str())]);
        let item = &items(&v)[0];
        assert_eq!(item["status"], "failed", "{v}");
        let code = format!("E_MITODOKE_{}", contract.to_uppercase());
        assert_eq!(item["error"], json!({"code": code, "message": message}));
        assert!(item.get("warnings").is_none(), "{v}");
        assert_eq!(item["info"], json!({"file": path}));
        assert_eq!(v["status"], "error");
        assert!(!v.to_string().contains("E_PRECONDITION"), "{v}");
    }
}

#[test]
fn edges_from_deprecated_items_do_not_connect() {
    for (paths, expected, expected_reach) in [
        (
            &[RISK][..],
            &[
                ("unthreatened_requirement", "要件"),
                (CHARACTERISTIC, "reliability"),
            ][..],
            [(1, 0), (1, 1), (1, 1)],
        ),
        (
            &[TC],
            &[("unmitigated_risk", "リスク")],
            [(1, 0), (1, 1), (1, 1)],
        ),
        (
            &[CASE],
            &[("uncovered_test_condition", "条件")],
            [(1, 0), (1, 0), (1, 1)],
        ),
        (
            &[INF],
            &[("unsatisfied_quality", "規範")],
            [(1, 1), (1, 1), (1, 0)],
        ),
        (
            &[REQ, REQ_EXEMPT],
            &[("use_case_without_requirement", "要求")],
            [(0, 0), (1, 1), (1, 1)],
        ),
    ] {
        let dir = fixture("gap");
        for path in paths {
            set_status(dir.path(), path, "deprecated");
        }

        let v = gap(&dir, 1);

        assert_eq!(found(&v), expected, "{paths:?}");
        assert_eq!(reach(&v), expected_reach, "{paths:?}");
    }
}

/// fixture に 7 つの契約の欠けを加え、すべての item の status を変える。
fn broken_with_status(status: &str) -> TempDir {
    let dir = fixture("gap");
    for (i, (contract, _)) in (0..).zip(CONTRACTS) {
        break_contract(dir.path(), contract, 20 + 2 * i);
    }
    for path in snapshot(&dir.path().join("docs")).keys() {
        let content = fs::read_to_string(dir.path().join("docs").join(path)).unwrap();
        let content = content.replace("status: stable", &format!("status: {status}"));
        fs::write(dir.path().join("docs").join(path), content).unwrap();
    }
    dir
}

#[test]
fn deprecated_items_are_not_reported() {
    let v = gap(&broken_with_status("deprecated"), 1);

    assert_eq!(found(&v), [(CHARACTERISTIC, "reliability")]);
    assert_eq!(listed(&v, "exempt"), [""; 0]);
    assert_eq!(listed(&v, "exempt_quality"), [""; 0]);
    let empty = json!({"total": 0, "reached": 0, "ratio": 1.0});
    assert_eq!(
        info(&v)["reach"],
        json!({"requirement": empty, "test_plan": empty, "quality": empty})
    );
}

#[test]
fn draft_items_are_reported_and_connect() {
    let v = gap(&broken_with_status("draft"), 1);

    let kinds: Vec<_> = found(&v).into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(kinds, CONTRACTS.map(|(contract, _)| contract));
    assert_eq!(reach(&v), [(2, 1), (1, 1), (2, 1)]);
}

#[test]
fn one_active_parent_or_no_parent_is_not_reported() {
    let dir = fixture("gap");
    for (contract, relation, prefix, n, active) in [
        (CONTRACTS[5].0, "derives_from", "UC", 20, 2),
        (CONTRACTS[6].0, "follows", "TP", 30, 9),
    ] {
        let (_, path) = break_contract(dir.path(), contract, n);
        let to = format!("{relation}:\n  - \"{}\"", id(prefix, active));
        replace(dir.path(), &path, &format!("{relation}:"), &to);
    }
    // 独自の relation だけで上流につながる requirement と、follows の無い test_case。
    let implements = relation("implements", "SPEC", 13);
    let no_parent = format!("risk_exempt: \"理由\"\n{implements}");
    add(dir.path(), "REQ", 40, &no_parent);
    add(dir.path(), "CASE", 41, &relation("covers", "TC", 7));

    assert_eq!(found(&gap(&dir, 0)), []);
}

#[test]
fn edges_from_custom_types_do_not_connect() {
    let dir = fixture("gap");
    add(dir.path(), "UC", 20, &relation("refines", "SOL", 1));
    replace(dir.path(), CASE, &relation("covers", "TC", 7), "");
    let edges = relation("derives_from", "UC", 20) + &relation("covers", "TC", 7);
    add(dir.path(), "SPEC", 21, &edges);

    let v = gap(&dir, 1);

    let uc = name("UC", 20);
    assert_eq!(
        found(&v),
        [
            ("uncovered_test_condition", "条件"),
            ("use_case_without_requirement", uc.as_str())
        ]
    );
    assert_eq!(reach(&v)[0], (1, 0));
}

#[test]
fn edge_written_from_either_side_connects() {
    let dir = fixture("gap");
    let parent = relation("derives_from", "UC", 2);
    let upstream_side = format!("{parent}{}", relation("is_threatened_by", "RISK", 6));
    add(dir.path(), "REQ", 20, &upstream_side);
    add(dir.path(), "REQ", 21, &parent);
    let target = format!("threatens:\n  - \"{}\"", id("REQ", 21));
    replace(dir.path(), RISK, "threatens:", &target);

    let v = gap(&dir, 0);

    assert_eq!(found(&v), []);
    assert_eq!(reach(&v)[0], (3, 3));
}

#[test]
fn design_does_not_carry_reach_and_is_not_reported() {
    let dir = fixture("gap");
    replace(dir.path(), RISK, &id("REQ", 3), &id("DSG", 5));

    let v = gap(&dir, 1);

    assert_eq!(found(&v), [("unthreatened_requirement", "要件")]);
    assert_eq!(reach(&v)[0], (1, 0));
}

#[test]
fn empty_exempt_values_count_as_absent_and_blank_values_as_present() {
    for value in ["理由の 1 文", "  "] {
        let dir = fixture("gap");
        for path in [REQ_EXEMPT, QA_EXEMPT] {
            replace(dir.path(), path, "\"理由\"", &format!("\"{value}\""));
        }
        let field = format!("human_judgement: \"{value}\"\n");
        add_lines(dir.path(), TC, &field);

        let v = gap(&dir, 0);

        assert_eq!(listed(&v, "exempt"), ["免除の要件"], "{value:?}");
        assert_eq!(listed(&v, "exempt_quality"), ["免除の規範"], "{value:?}");
        let row = json!([{"id": id("TC", 7), "name": "条件", "file": TC}]);
        assert_eq!(info(&v)["human_judgement"], row, "{value:?}");
        assert_eq!(reach(&v), [(1, 1); 3], "{value:?}");
    }
    // 文字列でない値も、欄を持たないものとして扱う。
    for value in ["\"\"", "null", "", "5"] {
        let dir = fixture("gap");
        for path in [REQ_EXEMPT, QA_EXEMPT] {
            replace(dir.path(), path, "\"理由\"", value);
        }
        add_lines(dir.path(), TC, &format!("human_judgement: {value}\n"));

        let v = gap(&dir, 1);

        assert_eq!(
            found(&v),
            [
                ("unthreatened_requirement", "免除の要件"),
                ("unsatisfied_quality", "免除の規範")
            ],
            "{value:?}"
        );
        for key in ["exempt", "exempt_quality", "human_judgement"] {
            assert_eq!(info(&v)[key], json!([]), "{value:?}");
        }
        assert_eq!(reach(&v), [(2, 1), (1, 1), (2, 1)], "{value:?}");
    }
}

#[test]
fn human_judgement_does_not_hide_missing_connection() {
    let dir = fixture("gap");
    let (label, path) = break_contract(dir.path(), "uncovered_test_condition", 20);
    add_lines(dir.path(), &path, "human_judgement: \"理由\"\n");

    let v = gap(&dir, 1);

    let label = label.as_str();
    assert_eq!(found(&v), [("uncovered_test_condition", label)]);
    assert_eq!(listed(&v, "human_judgement"), [label]);
}

/// 報告した品質特性の item の値。ファイルのパスを持たないことも確かめる。
fn characteristics(v: &Value) -> Vec<&str> {
    let items = items(v).iter().filter(|i| i["kind"] == CHARACTERISTIC);
    items
        .map(|i| {
            assert_eq!(i["status"], "failed", "{i}");
            assert_eq!(
                i["error"]["message"],
                "has no active risk and is not excluded in the config file"
            );
            assert!(i.get("info").is_none(), "{i}");
            i["label"].as_str().unwrap()
        })
        .collect()
}

#[test]
fn characteristics_without_active_risk_are_listed_in_enum_order() {
    for characteristic in CHARACTERISTICS {
        let dir = fixture("gap");
        exclude(dir.path(), &[]);
        replace(dir.path(), RISK, "reliability", characteristic);

        let v = gap(&dir, 1);

        let expected = CHARACTERISTICS.into_iter().filter(|c| *c != characteristic);
        assert_eq!(characteristics(&v), expected.collect::<Vec<_>>());
        assert_eq!(items(&v).len(), 8);
    }
}

#[test]
fn excluded_characteristics_are_not_reported() {
    let others = |excluded: &[&str]| -> Vec<&str> {
        let known = |c: &&str| *c == "reliability" || excluded.contains(c);
        CHARACTERISTICS.into_iter().filter(|c| !known(c)).collect()
    };
    let some = "quality_characteristic_exclusions:\n  - {quality_characteristic: safety, reason: 理由}\n  - {quality_characteristic: compatibility, reason: '  '}\n";
    for (exclusions, expected) in [
        ("", others(&[])),
        ("quality_characteristic_exclusions: []\n", others(&[])),
        ("quality_characteristic_exclusions:\n", others(&[])),
        (some, others(&["safety", "compatibility"])),
    ] {
        let dir = fixture("gap");
        set_exclusions(dir.path(), exclusions);

        assert_eq!(characteristics(&gap(&dir, 1)), expected, "{exclusions:?}");
    }
}

#[test]
fn invalid_exclusions_exit_two() {
    let entry = |body: &str| format!("quality_characteristic_exclusions:\n  - {{{body}}}\n");
    let safety = "quality_characteristic: safety, reason: x";
    for exclusions in [
        entry("quality_characteristic: nosuch, reason: x"),
        entry("quality_characteristic: safety"),
        entry("quality_characteristic: safety, reason: ''"),
        entry(safety) + &format!("  - {{{safety}}}\n"),
    ] {
        let dir = fixture("gap");
        set_exclusions(dir.path(), &exclusions);

        let errors = errors(&dir);

        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0]["code"], "E_INPUT", "{errors:?}");
        let message = errors[0]["message"].as_str().unwrap();
        let config = absolute(dir.path(), "mitodoke.yaml");
        assert!(message.contains(&config), "{message}");
        assert!(
            message.contains("quality_characteristic_exclusions"),
            "{message}"
        );
    }
}

#[test]
fn reach_stops_at_deprecated_links_and_is_not_rounded() {
    let dir = fixture("gap");
    let dir_path = dir.path();
    // 途中の test_condition が deprecated の連鎖と、末端の test_case が deprecated の連鎖。
    for n in [20, 30] {
        add(dir_path, "REQ", n, &relation("derives_from", "UC", 2));
        add(dir_path, "RISK", n + 1, &relation("threatens", "REQ", n));
        let mitigates = relation("mitigates", "RISK", n + 1);
        let condition = add(dir_path, "TC", n + 2, &mitigates);
        let edges = relation("covers", "TC", n + 2) + &relation("follows", "TP", 9);
        let case = add(dir_path, "CASE", n + 3, &edges);
        let stopped = if n == 20 { condition } else { case };
        set_status(dir_path, &stopped, "deprecated");
    }

    let v = gap(&dir, 1);

    let rate = &info(&v)["reach"]["requirement"];
    assert_eq!(
        *rate,
        json!({"total": 3, "reached": 1, "ratio": 1.0 / 3.0}),
        "{v}"
    );
}

#[test]
fn reach_below_one_alone_exits_zero() {
    let dir = fixture("gap");
    add(dir.path(), "TP", 20, &relation("derives_from", "SOL", 1));

    let v = gap(&dir, 0);

    assert_eq!(found(&v), []);
    assert_eq!(
        info(&v)["reach"]["test_plan"],
        json!({"total": 2, "reached": 1, "ratio": 0.5})
    );
}

#[test]
fn empty_graph_reports_only_characteristics_that_are_not_excluded() {
    for (excluded, code) in [(&CHARACTERISTICS[..], 0), (&[], 1)] {
        for keep_root in [true, false] {
            let dir = fixture("gap");
            fs::remove_dir_all(dir.path().join("docs")).unwrap();
            if keep_root {
                fs::create_dir(dir.path().join("docs")).unwrap();
            }
            exclude(dir.path(), excluded);

            let v = gap(&dir, code);

            let expected = if code == 0 { &[] } else { &CHARACTERISTICS[..] };
            assert_eq!(characteristics(&v), expected);
            assert_eq!(items(&v).len(), expected.len());
            let empty = json!({"total": 0, "reached": 0, "ratio": 1.0});
            assert_eq!(
                *info(&v),
                json!({
                    "exempt": [],
                    "exempt_quality": [],
                    "human_judgement": [],
                    "reach": {"requirement": empty, "test_plan": empty, "quality": empty},
                })
            );
        }
    }
}

#[test]
fn items_are_ordered_by_id_within_sections() {
    let dir = fixture("gap");
    let mut expected = Vec::new();
    for (i, (contract, _)) in (0..).zip(CONTRACTS) {
        for n in [20 + 10 * i, 25 + 10 * i] {
            let (label, _) = break_contract(dir.path(), contract, n);
            expected.push((contract, label));
        }
    }

    let v = gap(&dir, 1);

    let expected: Vec<_> = expected.iter().map(|(c, l)| (*c, l.as_str())).collect();
    assert_eq!(found(&v), expected);
}

#[test]
fn config_option_resolves_paths_from_config_directory() {
    let dir = fixture("gap");
    let (_, path) = break_contract(dir.path(), "unmitigated_risk", 20);
    add_lines(dir.path(), TC, "human_judgement: \"理由\"\n");
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    // 作業ディレクトリの設定を読めば誤りになる。
    fs::write(work.join("mitodoke.yaml"), "unknown: 1\n").unwrap();

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "gap"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["workingDirectory"], canonical(&work));
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(items(&v)[0]["info"]["file"], path);
    for (key, file) in [
        ("exempt", REQ_EXEMPT),
        ("exempt_quality", QA_EXEMPT),
        ("human_judgement", TC),
    ] {
        assert_eq!(info(&v)[key][0]["file"], file);
    }

    let own = mitodoke(&work, &["--json", "gap"]);

    assert_eq!(own.code, Some(2), "{own:?}");
    let v = envelope(&own);
    assert_eq!(v["info"]["configFile"], absolute(&work, "mitodoke.yaml"));
}

#[test]
fn missing_config_exits_two_and_parent_is_not_read() {
    let dir = fixture("gap");
    let empty = tempfile::tempdir().unwrap();
    let sub = dir.path().join("docs");
    for (dir, args, path) in [
        (sub.as_path(), &["gap"][..], "mitodoke.yaml"),
        (empty.path(), &["gap"], "mitodoke.yaml"),
        (dir.path(), &["--config", "other.yaml", "gap"], "other.yaml"),
    ] {
        let text = mitodoke(dir, args);
        let json = mitodoke(dir, &[args, &["--json"]].concat());

        assert_eq!(text.code, Some(2), "{text:?}");
        assert!(text.stdout.is_empty(), "{text:?}");
        assert!(text.stderr.contains(&absolute(dir, path)), "{text:?}");
        assert_eq!(json.code, Some(2), "{json:?}");
        let v = envelope(&json);
        assert_eq!(v["errors"][0]["code"], "E_NOTFOUND");
        assert_eq!(v["results"], json!([]));
        assert!(v.get("info").is_none(), "{v}");
    }
}

/// 誤りのすべてが違反の写しで、契約名・ID・ファイルの組が期待の順に並ぶことを確かめる。
fn assert_violations(dir: &TempDir, expected: &[(&str, &[String], &str)]) {
    let errors = errors(dir);
    assert_eq!(errors.len(), expected.len(), "{errors:?}");
    for (error, (contract, ids, file)) in errors.iter().zip(expected) {
        let path = absolute(dir.path(), file);
        assert_eq!(error["code"], "E_INPUT", "{errors:?}");
        assert_eq!(error["detail"], json!({"contract": contract, "path": path}));
        let head = format!("{contract}: {} ({path}): ", ids.join(" "));
        let message = error["message"].as_str().unwrap();
        assert!(message.starts_with(&head), "{message}");
        assert!(message.len() > head.len(), "{message}");
    }
}

#[test]
fn every_violation_found_on_the_graph_stops_gap() {
    let dir = fixture("gap");
    let orphans = [20, 21].map(|n| add(dir.path(), "RISK", n, ""));
    let broken = add(dir.path(), "TC", 22, &relation("mitigates", "RISK", 99));
    add_lines(dir.path(), UC, &relation("derives", "REQ", 3));

    assert_violations(
        &dir,
        &[
            ("broken_reference", &[id("TC", 22), id("RISK", 99)], &broken),
            ("orphan_item", &[id("RISK", 20)], &orphans[0]),
            ("orphan_item", &[id("RISK", 21)], &orphans[1]),
            ("redundant_relationship", &[id("UC", 2), id("REQ", 3)], UC),
        ],
    );
}

#[test]
fn each_violation_alone_stops_gap_even_on_deprecated_item() {
    for status in ["stable", "deprecated"] {
        let orphan = fixture("gap");
        let path = add(orphan.path(), "RISK", 20, "");
        set_status(orphan.path(), &path, status);
        assert_violations(&orphan, &[("orphan_item", &[id("RISK", 20)], &path)]);

        let broken = fixture("gap");
        let path = add(broken.path(), "TC", 20, &relation("mitigates", "RISK", 99));
        set_status(broken.path(), &path, status);
        let ids = [id("TC", 20), id("RISK", 99)];
        assert_violations(&broken, &[("broken_reference", &ids, &path)]);
    }
}

/// 検証の前段の違反があると、sara-core は後段の違反を調べない。前段の違反どうしはすべて出る。
#[test]
fn every_violation_found_before_building_the_graph_stops_gap() {
    let dir = fixture("gap");
    replace(
        dir.path(),
        "docs/solution/sol.md",
        "\"2099-01-01T00:00:00+09:00\"",
        "\"\"",
    );
    for path in [REQ, UC, TC] {
        let content = fs::read_to_string(dir.path().join(path)).unwrap();
        fs::write(dir.path().join(path.replace(".md", "-copy.md")), content).unwrap();
    }

    let errors = errors(&dir);

    let heads: Vec<_> = errors
        .iter()
        .map(|e| {
            assert_eq!(e["code"], "E_INPUT", "{errors:?}");
            let message = e["message"].as_str().unwrap();
            let mut words = message.split([' ', ':']).filter(|w| !w.is_empty());
            let contract = words.next().unwrap();
            assert_eq!(e["detail"]["contract"], contract, "{errors:?}");
            (contract, words.next().unwrap().to_string())
        })
        .collect();
    assert_eq!(
        heads,
        [
            ("duplicate_identifier", id("REQ", 3)),
            ("duplicate_identifier", id("TC", 7)),
            ("duplicate_identifier", id("UC", 2)),
            ("invalid_metadata", id("SOL", 1)),
        ]
    );
    let solution = absolute(dir.path(), "docs/solution/sol.md");
    assert_eq!(errors[3]["detail"]["path"], solution);
}

#[test]
fn every_unreadable_file_stops_gap_before_violations() {
    let dir = fixture("gap");
    // 接続漏れの違反。読み飛ばしがあるあいだは出ない。
    add(dir.path(), "RISK", 20, "");
    let stale_after = "stale_after: \"2099-01-01T00:00:00+09:00\"\n";
    replace(dir.path(), "docs/solution/sol.md", stale_after, "");
    replace(dir.path(), RISK, "section: general", "section: bogus");

    let errors = errors(&dir);

    assert_eq!(errors.len(), 2, "{errors:?}");
    for (path, cause) in [("docs/solution/sol.md", "stale_after"), (RISK, "bogus")] {
        let path = absolute(dir.path(), path);
        let error = errors
            .iter()
            .find(|e| e["detail"]["path"] == path.as_str())
            .unwrap_or_else(|| panic!("no error for {path}: {errors:?}"));
        assert_eq!(error["code"], "E_INPUT");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(&path), "{message}");
        assert!(message.contains(cause), "{message}");
    }
}

#[test]
fn gap_reads_model_built_from_config_and_writes_nothing() {
    let complete = fixture("gap");
    let broken = fixture("gap");
    break_contract(broken.path(), "unmitigated_risk", 20);
    // コミットした model.yaml を読めば、独自の型の item は違反でなく読み飛ばしになる。
    let violated = fixture("gap");
    let path = add(
        violated.path(),
        "SPEC",
        20,
        &relation("derives_from", "UC", 99),
    );

    for (dir, code) in [(&complete, 0), (&broken, 1), (&violated, 2)] {
        let before = snapshot(dir.path());
        gap(dir, code);
        assert_eq!(snapshot(dir.path()), before);
    }
    let ids = [id("SPEC", 20), id("UC", 99)];
    assert_violations(&violated, &[("broken_reference", &ids, &path)]);
}

#[test]
fn help_and_argument_errors() {
    let empty = tempfile::tempdir().unwrap();
    for args in [
        &["gap", "--help"][..],
        &["gap", "-h"],
        &["--json", "gap", "--help"],
        &["gap", "--help", "--nope"],
        &["--json", "gap", "--help", "--nope"],
    ] {
        let run = mitodoke(empty.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke gap"), "{run:?}");
        assert!(!run.stdout.contains("specVersion"), "{run:?}");
        assert!(run.stderr.is_empty(), "{run:?}");
        assert!(
            run.stdout.contains(
                "Report missing connections between items and how far the items are connected"
            ),
            "{run:?}"
        );
    }

    let dir = fixture("gap");
    for (args, cause) in [
        (&["gap", "--nope"][..], "--nope"),
        (&["gap", "--nope", "--help"], "--nope"),
        (&["gap", "extra"], "extra"),
        (&["gap", "--config"], "--config"),
    ] {
        let run = mitodoke(dir.path(), args);
        let json = mitodoke(dir.path(), &[&["--json"], args].concat());

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(run.stdout.is_empty(), "{args:?}: {run:?}");
        let first = run.stderr.lines().next().unwrap();
        assert!(first.contains(cause), "{args:?}: {run:?}");
        assert_eq!(json.code, Some(2), "{args:?}: {json:?}");
        let error = &envelope(&json)["errors"][0];
        assert_eq!(error["code"], "E_INPUT", "{args:?}");
        assert_eq!(error["detail"]["argument"], cause, "{args:?}");
    }
}

/// 該当があり、3 つの一覧がどれも空でないグラフ。
fn graph_with_items_and_lists() -> TempDir {
    let dir = fixture("gap");
    add_lines(dir.path(), TC, "human_judgement: \"理由\"\n");
    break_contract(dir.path(), "unsatisfied_quality", 20);
    break_contract(dir.path(), "unthreatened_requirement", 21);
    let parent = relation("derives_from", "UC", 2);
    let exempt = format!("risk_exempt: \"理由\"\n{parent}");
    add(dir.path(), "REQ", 22, &exempt);
    dir
}

/// `--json` の `result.info` から組み立てた、text の一覧と到達率の節。
fn info_text(v: &Value) -> String {
    let mut text = String::new();
    for key in ["exempt", "exempt_quality", "human_judgement"] {
        let rows = info(v)[key].as_array().unwrap();
        if !rows.is_empty() {
            text += &format!("## {key}\n");
        }
        for row in rows {
            let [id, name, file] = ["id", "name", "file"].map(|k| row[k].as_str().unwrap());
            text += &format!("{id}\t{name}\t{file}\n");
        }
    }
    text += "## reach\n";
    for key in ["requirement", "test_plan", "quality"] {
        let rate = &info(v)["reach"][key];
        let (reached, total, ratio) = (&rate["reached"], &rate["total"], &rate["ratio"]);
        text += &format!("{key}\t{reached}\t{total}\t{ratio}\n");
    }
    text
}

#[test]
fn text_shows_items_then_lists_and_reach() {
    let dir = graph_with_items_and_lists();

    let run = mitodoke(dir.path(), &["gap"]);

    assert_eq!((run.code, run.stderr.as_str()), (Some(1), ""), "{run:?}");
    let [req, qa, tc] = [("REQ", 21), ("QA", 20), ("TC", 7)].map(|(p, n)| id(p, n));
    let [req_4, req_22, qa_11] = [("REQ", 4), ("REQ", 22), ("QA", 11)].map(|(p, n)| id(p, n));
    let expected = format!(
        "## unthreatened_requirement\n\
         {req}\t追加 REQ 21\tdocs/requirements/978.md\tE_MITODOKE_UNTHREATENED_REQUIREMENT\tis not threatened by an active risk and has no risk_exempt\n\
         ## unsatisfied_quality\n\
         {qa}\t追加 QA 20\tdocs/quality/979.md\tE_MITODOKE_UNSATISFIED_QUALITY\tis not satisfied by an active infrastructure and has no infrastructure_exempt\n\
         ## exempt\n\
         {req_4}\t免除の要件\tdocs/requirements/exempt.md\n\
         {req_22}\t追加 REQ 22\tdocs/requirements/977.md\n\
         ## exempt_quality\n\
         {qa_11}\t免除の規範\tdocs/quality/exempt.md\n\
         ## human_judgement\n\
         {tc}\t条件\tdocs/test/general/tc.md\n\
         ## reach\n\
         requirement\t1\t2\t0.5\n\
         test_plan\t1\t1\t1.0\n\
         quality\t1\t2\t0.5\n"
    );
    assert_eq!(run.stdout, expected);
    assert!(expected.ends_with(&info_text(&gap(&dir, 1))));
}

#[test]
fn text_without_items_omits_empty_lists_and_always_shows_reach() {
    let dir = fixture("gap");
    for n in [20, 21] {
        add(dir.path(), "TP", n, &relation("derives_from", "SOL", 1));
    }

    let run = mitodoke(dir.path(), &["gap"]);

    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    let (req, qa) = (id("REQ", 4), id("QA", 11));
    let expected = format!(
        "No findings.\n\
         ## exempt\n\
         {req}\t免除の要件\tdocs/requirements/exempt.md\n\
         ## exempt_quality\n\
         {qa}\t免除の規範\tdocs/quality/exempt.md\n\
         ## reach\n\
         requirement\t1\t1\t1.0\n\
         test_plan\t1\t3\t0.3333333333333333\n\
         quality\t1\t1\t1.0\n"
    );
    assert_eq!(run.stdout, expected);
    assert!(expected.ends_with(&info_text(&gap(&dir, 0))));
}

#[test]
fn text_output_and_diagnostics_stay_english_under_other_locales() {
    let failed = graph_with_items_and_lists();
    let complete = fixture("gap");
    let violated = fixture("gap");
    add(violated.path(), "RISK", 20, "");
    for (dir, args) in [
        (&failed, &["gap"][..]),
        (&complete, &["gap"]),
        (&violated, &["gap"]),
        (&complete, &["gap", "--help"]),
    ] {
        let run_in = |locale| {
            let env = ["LANG", "LC_ALL", "LANGUAGE"].map(|key| (key, locale));
            let run = mitodoke_env(dir.path(), args, &env);
            (run.code, run.stdout, run.stderr)
        };
        let c = run_in("C");
        for locale in ["ja_JP.UTF-8", "de_DE.UTF-8"] {
            assert_eq!(run_in(locale), c, "{args:?} {locale}");
        }
        let mut text = c.1 + &c.2;
        for name in ["免除の要件", "免除の規範", "条件", "追加"] {
            text = text.replace(name, "");
        }
        assert!(text.is_ascii(), "{args:?}: {text}");
    }
}
