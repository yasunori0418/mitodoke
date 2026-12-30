//! サブコマンド `check` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::time::Instant;

use common::{CountingGit, Run, fixture, git, git_repository, mitodoke, mitodoke_env};
use serde_json::{Value, json};
use tempfile::TempDir;

/// 強さを設定できる契約の名前。item の並びの順に置く。前段の 2 つ、sara check のほかの 6 つ、
/// 構造の契約のほかの 13 個、つながりの欠けの 8 つ、見直しの義務の 6 つの順になる。
const CONTRACTS: [&str; 35] = [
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
    "uncovered_test_condition",
    "unmitigated_risk",
    "unthreatened_requirement",
    "unsatisfied_quality",
    "use_case_without_requirement",
    "requirement_under_deprecated_use_case",
    "test_case_under_deprecated_test_plan",
    "quality_characteristic_without_risk",
    "stale_item",
    NOT_UPDATED,
    "unverified_high_risk",
    "unverified_validation",
    "expired_item",
    "stale_after_beyond_interval",
];
/// 基準のリビジョンを渡した実行だけが働かせる契約。
const NOT_UPDATED: &str = "generated_not_updated";
/// 検証の前段の契約の数と、つながりの欠けと見直しの義務の始まりの位置。
const EARLY: usize = 2;
const CONNECTION: usize = 21;
const REVIEW: usize = 29;
/// 見直しの義務のうち、item 1 つで判定できる契約の始まりの位置。
const SINGLE_REVIEW: usize = 31;
/// 構造の契約のうち、item 1 つで判定できる契約。
const SINGLE_ITEM: [&str; 7] = [
    "malformed_frontmatter",
    "misplaced_id",
    "mismatched_risk_level",
    "undeclared_frontmatter_key",
    "invalid_okf_key",
    "okf_constraint_violation",
    "misplaced_item",
];
/// テスト資産の 2 つの契約。
const ASSET: [&str; 2] = ["test_asset_not_one_to_one", "duplicate_test_asset"];

const SOL: &str = "docs/solution/sol.md";
const UC: &str = "docs/use-cases/uc.md";
const REQ: &str = "docs/requirements/req.md";
/// どの item からも指されない requirement。
const EXEMPT: &str = "docs/requirements/exempt.md";
const RISK: &str = "docs/risks/risk.md";
const TC: &str = "docs/test/general/tc.md";
/// 条件の item の対の JSON。
const TC_DESIGN: &str = "docs/test/general/tc.test-design.json";
/// テスト資産の一覧のファイル。
const ASSETS: &str = "test-assets.tsv";
const ADR_INDEX: &str = "docs/adr/index.md";
const STALE_AFTER: &str = "\"2099-01-01T00:00:00+09:00\"";
const DECISION_TABLE: &str = r#"{"technique":"decision_table","conditions":["a"],"actions":["x"],"rules":[{"when":{"a":"Y"},"then":["x"]}]}"#;

fn id(prefix: &str, n: u32) -> String {
    format!("{prefix}-00000000-0000-4000-8000-{n:012}")
}

/// `add` で加えた item の name。
fn name(prefix: &str, n: u32) -> String {
    format!("追加 {prefix} {n}")
}

/// frontmatter の relation 1 つ。
fn relation(name: &str, prefix: &str, n: u32) -> String {
    format!("{name}:\n  - \"{}\"\n", id(prefix, n))
}

/// item を加え、相対パスを返す。ファイル名は番号の大きいものほど前に並ぶ名前にして、ID の順と食い違わせる。
/// test_case には番号ごとに別のテスト資産を指させ、その資産を一覧に加える。
fn add(dir: &Path, prefix: &str, n: u32, lines: &str) -> String {
    let resource = format!("resource: \"tests/{n}.rs\"\n");
    let (location, type_id, fields) = match prefix {
        "UC" => ("use-cases", "use_case", VERIFIED),
        "REQ" => ("requirements", "requirement", ""),
        "RISK" => (
            "risks",
            "risk",
            "section: general\nlikelihood: low\nimpact: low\nlevel: low\nquality_characteristic: reliability\n",
        ),
        "TC" => ("test/general", "test_condition", ""),
        "CASE" => ("test/general", "test_case", resource.as_str()),
        "TP" => ("test-plan", "test_plan", ""),
        "QA" => ("quality", "quality", ""),
        "ADR" => ("adr", "adr", ""),
        "SPEC" => ("specs", "spec", ""),
        _ => panic!("{prefix}"),
    };
    let path = format!("docs/{location}/{:03}.md", 999 - n);
    let content = format!(
        "---\nid: \"{}\"\ntype: {type_id}\nname: \"{}\"\nstatus: stable\n{GENERATED}{fields}{lines}---\n",
        id(prefix, n),
        name(prefix, n)
    );
    fs::write(dir.join(&path), content).unwrap();
    if prefix == "CASE" {
        add_asset(dir, &format!("tests/{n}.rs"));
    }
    path
}

/// テスト資産を一覧のファイルに加える。
fn add_asset(dir: &Path, resource: &str) {
    let list = fs::read_to_string(dir.join(ASSETS)).unwrap();
    fs::write(dir.join(ASSETS), format!("{list}{resource}\tunit\tx\n")).unwrap();
}

/// 中身が `content` の 2 つ目の一覧のファイルを加える。
fn add_second_list(dir: &Path, content: &str) {
    fs::write(dir.join("more-assets.tsv"), content).unwrap();
    let files = "test_asset_files: [test-assets.tsv";
    replace(
        dir,
        "mitodoke.yaml",
        files,
        &format!("{files}, more-assets.tsv"),
    );
}

/// fixture と `add` の item の `generated.at`。
const AT: &str = "2026-12-01T00:00:00+09:00";
const GENERATED: &str = "generated:\n  by: \"human:a\"\n  at: \"2026-12-01T00:00:00+09:00\"\n";
const VERIFIED: &str = "verified:\n  - by: \"human:a\"\n    at: \"2026-12-01T00:00:00+09:00\"\n";

/// どの契約にも反しない requirement の relation とフィールド。
fn exempt_requirement() -> String {
    format!(
        "risk_exempt: \"理由\"\n{}",
        relation("derives_from", "UC", 2)
    )
}

fn replace(dir: &Path, path: &str, from: &str, to: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    assert!(content.contains(from), "{path} does not contain {from}");
    fs::write(dir.join(path), content.replace(from, to)).unwrap();
}

/// frontmatter の status の後ろに行を足す。
fn add_lines(dir: &Path, path: &str, lines: &str) {
    let status = "status: stable\n";
    replace(dir, path, status, &format!("{status}{lines}"));
}

/// `path` の写しを同じディレクトリの `copy.md` に置き、相対パスを返す。
fn copy(dir: &Path, path: &str) -> String {
    let target = Path::new(path).with_file_name("copy.md");
    fs::copy(dir.join(path), dir.join(&target)).unwrap();
    target.display().to_string()
}

/// 設定に強さを書く。前に書いた強さは消す。
fn set_strengths(dir: &Path, strengths: &[(&str, &str)]) {
    let path = dir.join("mitodoke.yaml");
    let config = fs::read_to_string(&path).unwrap();
    let head = config.split("inspection_strengths:").next().unwrap();
    let entries: Vec<_> = strengths.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    let line = format!("inspection_strengths: {{{}}}\n", entries.join(", "));
    fs::write(path, format!("{head}{line}")).unwrap();
}

fn all_reported() -> Vec<(&'static str, &'static str)> {
    CONTRACTS.map(|c| (c, "report")).to_vec()
}

/// item を加えたあとの index.md を生成し直す。
fn index(dir: &Path) {
    let run = mitodoke(dir, &["index"]);
    assert_eq!(run.code, Some(0), "{run:?}");
}

/// つながりの欠けの契約 1 つだけに反するグラフにする。番号は `n` と `n + 1` を使う。
fn break_connection(dir: &Path, contract: &str, n: u32) {
    let deprecated = |prefix, relation: String| {
        let path = add(dir, prefix, n + 1, &relation);
        replace(dir, &path, "status: stable", "status: deprecated");
    };
    let (prefix, lines) = match contract {
        "uncovered_test_condition" => ("TC", relation("mitigates", "RISK", 6)),
        "unmitigated_risk" => ("RISK", relation("threatens", "REQ", 3)),
        "unthreatened_requirement" => ("REQ", relation("derives_from", "UC", 2)),
        "unsatisfied_quality" => ("QA", relation("derives_from", "SOL", 1)),
        "use_case_without_requirement" => ("UC", relation("refines", "SOL", 1)),
        "requirement_under_deprecated_use_case" => {
            deprecated("UC", relation("refines", "SOL", 1));
            let parent = relation("derives_from", "UC", n + 1);
            ("REQ", format!("risk_exempt: \"理由\"\n{parent}"))
        }
        "test_case_under_deprecated_test_plan" => {
            deprecated("TP", relation("derives_from", "SOL", 1));
            let plan = relation("follows", "TP", n + 1);
            ("CASE", relation("covers", "TC", 7) + &plan)
        }
        "quality_characteristic_without_risk" => {
            let line = "  - {quality_characteristic: safety, reason: 理由}\n";
            return replace(dir, "mitodoke.yaml", line, "");
        }
        _ => panic!("{contract}"),
    };
    add(dir, prefix, n, &lines);
}

/// 8 文字の省略形。
fn short(prefix: &str) -> String {
    format!("{prefix}-abcdef01")
}

/// item を同じディレクトリの `sub` に移し、移した先の相対パスを返す。
fn move_to_sub(dir: &Path, path: &str) -> String {
    let path = Path::new(path);
    let sub = path.with_file_name("sub");
    let target = sub.join(path.file_name().unwrap());
    fs::create_dir_all(dir.join(sub)).unwrap();
    fs::rename(dir.join(path), dir.join(&target)).unwrap();
    target.display().to_string()
}

/// item 1 つで判定できる契約 1 つだけに反する item を加える。level の導出は risk、ほかは requirement にする。
fn break_single_item(dir: &Path, contract: &str, n: u32) {
    let lines = match contract {
        "malformed_frontmatter" => "depends_on: 5\n",
        "misplaced_id" => &format!("# {}\n", short("REQ")),
        "mismatched_risk_level" => {
            let lines = VERIFIED.to_string() + &relation("threatens", "REQ", 3);
            let path = add(dir, "RISK", n, &lines);
            return replace(dir, &path, "level: low", "level: high");
        }
        "undeclared_frontmatter_key" => "foo: x\n",
        "invalid_okf_key" => "stale_after: x\n",
        "okf_constraint_violation" => "verified: {}\n",
        "misplaced_item" => "",
        _ => panic!("{contract}"),
    };
    let path = add(dir, "REQ", n, &(lines.to_string() + &exempt_requirement()));
    if contract == "misplaced_item" {
        move_to_sub(dir, &path);
    }
}

/// 見直しの義務の契約 1 つだけに反する item を加え、相対パスを返す。番号は `n` と `n + 1` を使う。
/// 更新漏れは、返したパスの本文を基準のコミットのあとに変えると違反になる。
fn break_review(dir: &Path, contract: &str, n: u32) -> String {
    let use_case = |n| add(dir, "UC", n, &relation("refines", "SOL", 1));
    let requirement = |n, uc, lines: &str| {
        let parent = relation("derives_from", "UC", uc);
        add(
            dir,
            "REQ",
            n,
            &format!("risk_exempt: \"理由\"\n{parent}{lines}"),
        )
    };
    match contract {
        "stale_item" => {
            let upstream = use_case(n + 1);
            replace(dir, &upstream, AT, "2026-12-02T00:00:00+09:00");
            requirement(n, n + 1, "")
        }
        NOT_UPDATED => requirement(n, 2, ""),
        "unverified_high_risk" => {
            let edges = relation("threatens", "REQ", 3) + &relation("is_mitigated_by", "TC", 7);
            let path = add(dir, "RISK", n, &edges);
            replace(dir, &path, ": low", ": high");
            path
        }
        "unverified_validation" => {
            let path = use_case(n);
            replace(dir, &path, VERIFIED, "");
            requirement(n + 1, n, "");
            path
        }
        "expired_item" => requirement(n, 2, "stale_after: \"2000-01-01T00:00:00Z\"\n"),
        "stale_after_beyond_interval" => {
            let config = fs::read_to_string(dir.join("mitodoke.yaml")).unwrap();
            if !config.contains("stale_after_days:") {
                let days = "stale_after_days: {requirement: 30}\ntest_categories:";
                replace(dir, "mitodoke.yaml", "test_categories:", days);
            }
            requirement(n, 2, &format!("stale_after: {STALE_AFTER}\n"))
        }
        _ => panic!("{contract}"),
    }
}

/// `break_review` が加えた、契約に反する item の name。
fn review_name(contract: &str, n: u32) -> String {
    let prefix = match contract {
        "unverified_high_risk" => "RISK",
        "unverified_validation" => "UC",
        _ => "REQ",
    };
    name(prefix, n)
}

/// `add` が番号 `n` の item を置く相対パス。
fn added_path(location: &str, n: u32) -> String {
    format!("docs/{location}/{:03}.md", 999 - n)
}

/// 本文に行を足す。
fn append(dir: &Path, path: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    fs::write(dir.join(path), content + "加えた本文\n").unwrap();
}

/// 契約のうち、欠けたグラフで働かせないもの。
fn without_single_item(contracts: &[&'static str]) -> Vec<&'static str> {
    let single = [&SINGLE_ITEM[..], &CONTRACTS[SINGLE_REVIEW..]].concat();
    let contracts = contracts.iter().copied();
    contracts.filter(|c| !single.contains(c)).collect()
}

/// 基準のリビジョンを渡さない引数と、渡す引数。
const WITHOUT_BASE: &[&str] = &[];
const WITH_BASE: &[&str] = &["--base", "HEAD"];

/// 契約のうち、渡した引数の実行で対象になるもの。更新漏れは基準のリビジョンがあるときだけ残す。
fn for_args<'a>(contracts: &[&'a str], args: &[&str]) -> Vec<&'a str> {
    let contracts = contracts.iter().copied();
    contracts
        .filter(|c| *c != NOT_UPDATED || args == WITH_BASE)
        .collect()
}

/// `graph_violating_every_later_contract` で見直しの義務に反する item の、契約名と番号。
fn review_numbers() -> impl Iterator<Item = (&'static str, u32)> {
    let contracts = CONTRACTS[REVIEW..].iter().copied();
    contracts.zip((110..).step_by(2))
}

/// 検証の前段の 2 つを除くすべての契約の違反を持つグラフを最初のコミットにし、更新漏れの違反を加えたリポジトリ。
fn repository_violating_every_later_contract() -> TempDir {
    let dir = graph_violating_every_later_contract();
    git_repository(dir.path());
    let (_, n) = review_numbers().find(|(c, _)| *c == NOT_UPDATED).unwrap();
    append(dir.path(), &added_path("requirements", n));
    dir
}

/// 検証の前段の 2 つと更新漏れを除くすべての契約の違反を持つグラフ。
fn graph_violating_every_later_contract() -> TempDir {
    let dir = fixture("check");
    let path = dir.path();
    for (n, contract) in (30..).step_by(2).zip(&CONTRACTS[CONNECTION..REVIEW]) {
        break_connection(path, contract, n);
    }
    for (contract, n) in review_numbers() {
        break_review(path, contract, n);
    }
    for (n, contract) in (70..).zip(SINGLE_ITEM) {
        break_single_item(path, contract, n);
    }
    add_undeprecated_superseded_adr(path);
    add(path, "CASE", 82, &relation("covers", "TC", 7));
    add_asset(path, "tests/unlinked.rs");
    add_second_list(path, "tests/x.rs\tacceptance\tx\n");
    let unpaired = "docs/test/general/unpaired.test-design.json";
    fs::write(path.join(unpaired), DECISION_TABLE).unwrap();
    let exempt = exempt_requirement();
    add(
        path,
        "REQ",
        50,
        &(relation("depends_on", "REQ", 99) + &exempt),
    );
    add_cycle(path);
    add(path, "REQ", 54, &(relation("covers", "TC", 7) + &exempt));
    add_lines(path, UC, &relation("derives", "REQ", 3));
    for n in [55, 56] {
        add(path, "RISK", n, "");
    }
    let wrong = add(path, "REQ", 57, &exempt);
    replace(path, &wrong, &id("REQ", 57), "REQ-57");
    index(path);
    fs::remove_file(path.join(ADR_INDEX)).unwrap();
    dir
}

/// 番号 81 の ADR が置き換えた番号 80 の ADR を、deprecated にせずに加える。relation は古い ADR の側に書く。
/// 古い ADR と新しい ADR の相対パスを返す。
fn add_undeprecated_superseded_adr(dir: &Path) -> [String; 2] {
    let justifies = relation("justifies", "REQ", 3);
    let superseded = relation("superseded_by", "ADR", 81);
    let old = add(dir, "ADR", 80, &(superseded + &justifies));
    [old, add(dir, "ADR", 81, &justifies)]
}

/// 3 つの requirement の循環を加える。
fn add_cycle(dir: &Path) {
    for (n, to) in [(51, 52), (52, 53), (53, 51)] {
        let lines = relation("depends_on", "REQ", to) + &exempt_requirement();
        add(dir, "REQ", n, &lines);
    }
}

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// `check --json` を実行し、exit code を確かめてエンベロープを返す。
fn check(dir: &Path, code: i32) -> Value {
    check_with(dir, WITHOUT_BASE, code)
}

/// `check` に引数を足して実行する。
fn check_with(dir: &Path, args: &[&str], code: i32) -> Value {
    let run = mitodoke(dir, &[&["--json", "check"], args].concat());
    assert_eq!(run.code, Some(code), "{run:?}");
    envelope(&run)
}

fn items(v: &Value) -> &Vec<Value> {
    v["results"][0]["result"]["items"].as_array().unwrap()
}

/// item の `kind`・`label`・`status` の組。
fn found(v: &Value) -> Vec<(&str, &str, &str)> {
    items(v)
        .iter()
        .map(|i| {
            (
                i["kind"].as_str().unwrap(),
                i["label"].as_str().unwrap(),
                i["status"].as_str().unwrap(),
            )
        })
        .collect()
}

fn info(v: &Value) -> &Value {
    &v["results"][0]["result"]["info"]
}

/// text 出力の指摘の行の、契約名・`key`・`file` の組。
fn rows(dir: &Path) -> Vec<(String, String, String)> {
    let run = mitodoke(dir, &["check"]);
    let mut kind = "";
    let mut rows = Vec::new();
    for line in run.stdout.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        if let Some(heading) = line.strip_prefix("## ") {
            kind = heading;
        } else if let [key, _, file, _, _] = columns[..] {
            rows.push((kind.to_string(), key.to_string(), file.to_string()));
        }
    }
    rows
}

/// 契約 1 つの指摘の行の `key` の列。
fn keys(dir: &Path, contract: &str) -> Vec<String> {
    let rows = rows(dir).into_iter().filter(|(kind, ..)| kind == contract);
    rows.map(|(_, key, _)| key).collect()
}

/// 実行した mitodoke が名指す絶対パス。作業ディレクトリのシンボリックリンクは解決された形になる。
fn absolute(dir: &Path, name: &str) -> String {
    format!("{}/{name}", dir.canonicalize().unwrap().display())
}

/// ディレクトリの下のファイルのすべての、相対パスと中身。
fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, found);
            } else {
                let name = path.strip_prefix(base).unwrap().display().to_string();
                found.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

#[test]
fn conforming_graph_exits_zero_and_records_the_skipped_update_check() {
    let dir = fixture("check");

    let v = check(dir.path(), 0);

    assert_eq!(v["command"], "check");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["status"], "success");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    assert!(v["results"][0]["result"].get("changes").is_none(), "{v}");
    assert_eq!(found(&v), []);
    assert_eq!(*info(&v), json!({"generated_update_check_skipped": true}));
    let text = mitodoke(dir.path(), &["check"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert_eq!(
        text.stdout,
        "No findings.\ngenerated_update_check_skipped: true\n"
    );
}

#[test]
fn only_structural_violations_fail_by_default() {
    let dir = repository_violating_every_later_contract();
    let without_base = check(dir.path(), 1);
    let skipped = json!({"generated_update_check_skipped": true});
    assert_eq!(*info(&without_base), skipped);
    let without_base: Vec<_> = found(&without_base).iter().map(|i| i.0).collect();
    assert!(!without_base.contains(&NOT_UPDATED), "{without_base:?}");

    let v = check_with(dir.path(), WITH_BASE, 1);

    let mut kinds: Vec<_> = found(&v).iter().map(|i| i.0).collect();
    kinds.dedup();
    assert_eq!(kinds, CONTRACTS[EARLY..]);
    // 更新漏れを検査した実行は、どちらの記録のキーも出さない。
    assert_eq!(*info(&v), Value::Null);
    let text = mitodoke(dir.path(), &[&["check"], WITH_BASE].concat()).stdout;
    assert!(!text.contains("generated_update_check_skipped"), "{text}");
    assert!(!v.to_string().contains("E_PRECONDITION"), "{v}");
    for item in items(&v) {
        let kind = item["kind"].as_str().unwrap();
        let code = kind.to_uppercase();
        if CONTRACTS[CONNECTION..].contains(&kind) {
            assert_eq!(item["status"], "success", "{item}");
            assert!(item.get("error").is_none(), "{item}");
            let warning = &item["warnings"][0];
            assert_eq!(warning["code"], format!("W_MITODOKE_{code}"));
        } else {
            assert_eq!(item["status"], "failed", "{item}");
            assert_eq!(item["error"]["code"], format!("E_MITODOKE_{code}"));
            assert!(item.get("warnings").is_none(), "{item}");
        }
    }
}

#[test]
fn missing_connections_alone_exit_zero() {
    for contract in &CONTRACTS[CONNECTION..REVIEW] {
        let dir = fixture("check");
        break_connection(dir.path(), contract, 20);
        index(dir.path());

        let v = check(dir.path(), 0);

        let found = found(&v);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].0, found[0].2), (*contract, "success"));
    }
}

/// 契約ごとに、強さを既定と逆にした設定で、その契約の item だけの `status` が変わることを確かめる。
fn assert_each_strength_changes_only_its_contract(dir: &Path, args: &[&str], contracts: &[&str]) {
    let default = check_with(dir, args, 1);
    for contract in contracts {
        let reported = CONTRACTS[CONNECTION..].contains(contract);
        let (strength, status) = if reported {
            ("failure", "failed")
        } else {
            ("report", "success")
        };
        set_strengths(dir, &[(contract, strength)]);

        let v = check_with(dir, args, 1);

        let changed = found(&default)
            .into_iter()
            .map(|(k, l, s)| (k, l, if k == *contract { status } else { s }));
        assert_eq!(found(&v), changed.collect::<Vec<_>>(), "{contract}");
        assert_ne!(found(&v), found(&default), "{contract}");
    }
}

#[test]
fn strength_setting_changes_only_the_named_inspection() {
    let later = repository_violating_every_later_contract();
    assert_each_strength_changes_only_its_contract(later.path(), WITH_BASE, &CONTRACTS[EARLY..]);

    let early = fixture("check");
    replace(early.path(), SOL, STALE_AFTER, "\"\"");
    copy(early.path(), REQ);
    assert_each_strength_changes_only_its_contract(early.path(), WITHOUT_BASE, &CONTRACTS[..EARLY]);
}

#[test]
fn reported_violations_exit_zero_in_check_and_still_stop_other_subcommands() {
    let dir = repository_violating_every_later_contract();
    set_strengths(dir.path(), &all_reported());

    let v = check_with(dir.path(), WITH_BASE, 0);

    assert_eq!(v["status"], "success");
    assert!(found(&v).iter().all(|i| i.2 == "success"), "{v}");
    assert_eq!(mitodoke(dir.path(), &["gap"]).code, Some(2));
    for command in ["index", "model"] {
        let run = mitodoke(dir.path(), &[command, "--check"]);
        assert_eq!(run.code, Some(1), "{run:?}");
    }

    let gaps = fixture("check");
    break_connection(gaps.path(), "unmitigated_risk", 20);
    set_strengths(gaps.path(), &all_reported());
    assert_eq!(mitodoke(gaps.path(), &["gap"]).code, Some(1));
}

#[test]
fn strengths_of_unknown_and_unconfigurable_inspections_are_rejected() {
    for name in ["nosuch", "unreadable_file"] {
        let dir = fixture("check");
        set_strengths(dir.path(), &[(name, "report")]);

        let v = check(dir.path(), 2);

        assert_eq!(v["results"], json!([]), "{v}");
        assert_eq!(v["errors"][0]["code"], "E_INPUT", "{v}");
        let message = v["errors"][0]["message"].as_str().unwrap();
        let config = absolute(dir.path(), "mitodoke.yaml");
        assert!(message.contains(&config), "{message}");
        assert!(message.contains(name), "{message}");
    }
}

/// 働かせなかった契約の名前と、基準のリビジョンが無いときだけ更新漏れの記録が、`result.info` と text 出力にあることを確かめる。
fn assert_not_run(dir: &Path, args: &[&str], v: &Value, names: &[&str]) {
    let mut expected = json!({"contracts_not_run": names});
    let mut lines = format!("\ncontracts_not_run: {}\n", names.join(", "));
    if args == WITHOUT_BASE {
        expected["generated_update_check_skipped"] = json!(true);
        lines += "generated_update_check_skipped: true\n";
    }
    assert_eq!(*info(v), expected);
    let text = mitodoke(dir, &[&["check"], args].concat()).stdout;
    assert!(text.ends_with(&lines), "{text}");
}

#[test]
fn unreadable_files_fail_and_stop_contracts_that_need_other_items() {
    let dir = repository_violating_every_later_contract();
    // 前段の違反。読み飛ばしがあるあいだは出ない。
    copy(dir.path(), REQ);
    replace(dir.path(), TC, "status: stable", "status: bogus");
    replace(dir.path(), RISK, "level: low\n", "");

    let not_run = without_single_item(&CONTRACTS);
    for (strengths, args) in [
        (vec![], WITHOUT_BASE),
        (vec![], WITH_BASE),
        (all_reported(), WITHOUT_BASE),
    ] {
        set_strengths(dir.path(), &strengths);

        let v = check_with(dir.path(), args, 1);

        // ほかの item が要る契約の違反は出ず、item 1 つで判定できる契約の違反は出る。
        let status = if strengths.is_empty() {
            "failed"
        } else {
            "success"
        };
        // 54 は不正な relation の covers を持ち、requirement では宣言の無いキーにも当たる。
        let labels = [70, 71, 54, 73, 74, 75, 76].map(|n| name("REQ", n));
        let risk = name("RISK", 72);
        let review: Vec<_> = review_numbers()
            .filter(|(contract, _)| CONTRACTS[SINGLE_REVIEW..].contains(contract))
            .map(|(contract, n)| (contract, review_name(contract, n)))
            .collect();
        let review = review
            .iter()
            .map(|(c, label)| (*c, label.as_str(), "success"));
        let mut expected = vec![
            ("unreadable_file", RISK, "failed"),
            ("unreadable_file", TC, "failed"),
            ("malformed_frontmatter", &labels[0], status),
            ("misplaced_id", &labels[1], status),
            ("mismatched_risk_level", &risk, status),
            ("undeclared_frontmatter_key", &labels[2], status),
            ("undeclared_frontmatter_key", &labels[3], status),
            ("invalid_okf_key", &labels[4], status),
            ("okf_constraint_violation", &labels[5], status),
            ("misplaced_item", &labels[6], status),
        ];
        expected.extend(review);
        assert_eq!(found(&v), expected);
        for (item, cause) in items(&v).iter().zip(["level", "bogus"]) {
            assert_eq!(item["error"]["code"], "E_MITODOKE_UNREADABLE_FILE");
            let message = item["error"]["message"].as_str().unwrap();
            assert!(message.starts_with("cannot be read: "), "{message}");
            assert!(message.contains(cause), "{message}");
            assert!(item.get("info").is_none(), "{item}");
        }
        assert_not_run(dir.path(), args, &v, &for_args(&not_run, args));
    }
}

#[test]
fn prevalidation_violations_stop_contracts_that_need_the_graph() {
    for early in &CONTRACTS[..EARLY] {
        let dir = repository_violating_every_later_contract();
        if *early == "invalid_metadata" {
            replace(dir.path(), SOL, STALE_AFTER, "\"\"");
        } else {
            // 片方の risk の辺が欠けたグラフで判定すると、その risk が覆う requirement の偽の指摘が出る。
            let derives = relation("derives_from", "UC", 2);
            add(dir.path(), "REQ", 60, &derives);
            let copied = copy(dir.path(), RISK);
            replace(dir.path(), &copied, &id("REQ", 3), &id("REQ", 60));
        }

        // 前段の契約の強さと、item 1 つで判定できる契約の強さ。
        let not_run = without_single_item(&CONTRACTS[EARLY..]);
        for (strength, single, args, code) in [
            ("failure", "report", WITHOUT_BASE, 1),
            ("report", "failure", WITHOUT_BASE, 1),
            ("report", "report", WITHOUT_BASE, 0),
            ("report", "report", WITH_BASE, 0),
        ] {
            let mut strengths = SINGLE_ITEM.map(|c| (c, single)).to_vec();
            strengths.push((early, strength));
            set_strengths(dir.path(), &strengths);

            let v = check_with(dir.path(), args, code);

            let mut kinds: Vec<_> = found(&v).iter().map(|i| i.0).collect();
            kinds.dedup();
            let review = &CONTRACTS[SINGLE_REVIEW..];
            assert_eq!(kinds, [&[*early][..], &SINGLE_ITEM, review].concat());
            assert_not_run(dir.path(), args, &v, &for_args(&not_run, args));
        }
    }
}

#[test]
fn relation_findings_target_the_document_that_declares_the_relation() {
    let dir = graph_violating_every_later_contract();

    let rows = rows(dir.path());

    let expected = |contract: &str, key: String, file: &str| {
        let row = (contract.to_string(), key, file.to_string());
        let same: Vec<_> = rows.iter().filter(|r| r.0 == contract).collect();
        assert_eq!(same, [&row]);
    };
    let added = |n: u32| format!("docs/requirements/{:03}.md", 999 - n);
    expected("broken_reference", id("REQ", 50), &added(50));
    expected("invalid_relationship", id("REQ", 54), &added(54));
    // 逆向きの名前で書いた側の文書になる。
    expected("redundant_relationship", id("UC", 2), UC);
    expected("invalid_id", "REQ-57".to_string(), &added(57));
}

#[test]
fn findings_of_one_document_and_contract_are_one_item_in_message_order() {
    let dir = fixture("check");
    let missing = [99, 98].map(|n| format!("  - \"{}\"\n", id("REQ", n)));
    let depends = format!("depends_on:\n{}", missing.concat());
    add(dir.path(), "REQ", 20, &(depends + &exempt_requirement()));
    index(dir.path());

    let v = check(dir.path(), 1);

    let label = name("REQ", 20);
    assert_eq!(found(&v), [("broken_reference", label.as_str(), "failed")]);
    let error = &items(&v)[0]["error"];
    let additional = error["detail"]["additional"].as_array().unwrap();
    assert_eq!(additional.len(), 1, "{error}");
    for (message, to) in [(&error["message"], 98), (&additional[0], 99)] {
        let message = message.as_str().unwrap();
        assert!(message.contains(&id("REQ", 20)), "{message}");
        assert!(message.contains(&id("REQ", to)), "{message}");
    }
}

#[test]
fn cycle_is_reported_for_each_document_in_key_order() {
    let dir = fixture("check");
    add_cycle(dir.path());
    index(dir.path());

    let v = check(dir.path(), 1);

    let labels = [51, 52, 53].map(|n| name("REQ", n));
    let expected = labels
        .iter()
        .map(|l| ("circular_reference", l.as_str(), "failed"));
    assert_eq!(found(&v), expected.collect::<Vec<_>>());
    let expected = [51, 52, 53].map(|n| id("REQ", n));
    assert_eq!(keys(dir.path(), "circular_reference"), expected);
}

#[test]
fn items_are_ordered_by_key_within_a_contract() {
    let dir = graph_violating_every_later_contract();
    let config = "  - {quality_characteristic: compatibility, reason: 理由}\n";
    replace(dir.path(), "mitodoke.yaml", config, "");
    let config = "  - {quality_characteristic: functional_suitability, reason: 理由}\n";
    replace(dir.path(), "mitodoke.yaml", config, "");
    replace(dir.path(), "docs/requirements/index.md", "# ", "## ");

    let orphans = [55, 56].map(|n| id("RISK", n));
    assert_eq!(keys(dir.path(), "orphan_item"), orphans);
    assert_eq!(
        keys(dir.path(), "outdated_file"),
        [ADR_INDEX, "docs/requirements/index.md"]
    );
    // 品質特性は名前の順でなく、モデルの enum の順に並ぶ。
    assert_eq!(
        keys(dir.path(), "quality_characteristic_without_risk"),
        ["functional_suitability", "compatibility", "safety"]
    );
}

#[test]
fn documents_with_the_same_id_are_reported_per_file() {
    let dir = fixture("check");
    replace(dir.path(), SOL, STALE_AFTER, "\"\"");
    let copied = copy(dir.path(), SOL);

    let v = check(dir.path(), 1);

    assert_eq!(
        found(&v),
        [
            ("duplicate_identifier", copied.as_str(), "failed"),
            ("duplicate_identifier", SOL, "failed"),
            ("invalid_metadata", &copied, "failed"),
            ("invalid_metadata", SOL, "failed"),
        ]
    );
    assert!(items(&v).iter().all(|i| i.get("info").is_none()), "{v}");

    // 違反の無いほうのファイルは invalid_metadata の対象にならない。
    replace(dir.path(), SOL, "\"\"", STALE_AFTER);
    assert_eq!(keys(dir.path(), "invalid_metadata"), [copied]);
}

#[test]
fn each_single_item_contract_fails_on_its_own_violation() {
    let status = "status: stable\n";
    let at = "\"2026-12-01T00:00:00+09:00\"";
    for (contract, from, to, message) in [
        (
            "malformed_frontmatter",
            status,
            "status: stable\nrisk_exempt: 5\n",
            "has a risk_exempt that is not a string",
        ),
        (
            "undeclared_frontmatter_key",
            status,
            "status: stable\nfoo: x\n",
            "has the undeclared key foo",
        ),
        (
            "invalid_okf_key",
            at,
            "\"2999-01-01T00:00:00Z\"",
            "has a generated.at later than the current time",
        ),
        (
            "okf_constraint_violation",
            "\"human:a\"",
            "\"\"",
            "has a generated.by that is empty",
        ),
    ] {
        let dir = fixture("check");
        // 時刻を先にすると下流が再確認待ちになるので、時刻の契約だけは下流の無い item を使う。
        let (path, label) = if contract == "invalid_okf_key" {
            (EXEMPT, "免除の要件")
        } else {
            (REQ, "要件")
        };
        replace(dir.path(), path, from, to);

        let v = check(dir.path(), 1);

        assert_eq!(found(&v), [(contract, label, "failed")]);
        assert_eq!(items(&v)[0]["error"]["message"], message);
        assert_eq!(items(&v)[0]["info"]["file"], path);
    }
}

#[test]
fn misplaced_id_level_and_location_fail_on_the_document() {
    let dir = fixture("check");
    let uc = id("UC", 2);
    replace(dir.path(), REQ, "# 要件", &format!("# 要件 {uc}"));
    replace(dir.path(), RISK, "level: low", "level: high");
    let moved = move_to_sub(dir.path(), "docs/requirements/exempt.md");
    index(dir.path());

    let v = check(dir.path(), 1);

    let misplaced =
        format!("has the full ID {uc} outside id, the relations and the item_ref fields");
    let level = "has level high, but the risk matrix gives low for likelihood low and impact low";
    let location = "is not directly under docs/requirements, the location of its type";
    let expected = [
        ("misplaced_id", "要件", misplaced.as_str(), REQ),
        ("mismatched_risk_level", "リスク", level, RISK),
        ("misplaced_item", "免除の要件", location, &moved),
    ];
    let expected_items = expected.map(|(kind, label, ..)| (kind, label, "failed"));
    assert_eq!(found(&v), expected_items);
    for (item, (_, _, message, file)) in items(&v).iter().zip(expected) {
        assert_eq!(item["error"]["message"], message);
        assert_eq!(item["info"]["file"], file);
    }
}

#[test]
fn superseded_adr_status_and_test_case_links_fail_on_the_declaring_document() {
    let dir = fixture("check");
    let [old_file, new_file] = add_undeprecated_superseded_adr(dir.path());
    let case = add(dir.path(), "CASE", 82, &relation("covers", "TC", 7));
    index(dir.path());

    let v = check(dir.path(), 1);

    // relation は番号 80 の ADR に書いてあり、違反は張る側の番号 81 の ADR に出る。
    let (adr, case_name) = (name("ADR", 81), name("CASE", 82));
    assert_eq!(
        found(&v),
        [
            ("supersedes_non_deprecated_adr", adr.as_str(), "failed"),
            ("test_case_without_covers_or_follows", &case_name, "failed"),
        ]
    );
    let old = id("ADR", 80);
    let message = format!("supersedes {old}, whose status is stable, not deprecated");
    for (item, (message, file)) in items(&v).iter().zip([
        (message.as_str(), new_file.as_str()),
        ("has no follows", &case),
    ]) {
        assert_eq!(item["error"]["message"], message);
        assert_eq!(item["info"]["file"], file);
    }

    replace(
        dir.path(),
        &old_file,
        "status: stable",
        "status: deprecated",
    );
    add_lines(dir.path(), &case, &relation("follows", "TP", 9));
    // 2 つの relation の片方を、反対の側にだけ書く。両方をそう書くと、接続漏れの違反になる。
    add(dir.path(), "CASE", 83, &relation("follows", "TP", 9));
    add_lines(dir.path(), TC, &relation("is_covered_by", "CASE", 83));
    add(dir.path(), "CASE", 84, &relation("covers", "TC", 7));
    let plan = "docs/test-plan/tp.md";
    add_lines(dir.path(), plan, &relation("is_followed_by", "CASE", 84));
    index(dir.path());

    assert_eq!(found(&check(dir.path(), 0)), []);
}

#[test]
fn test_asset_violations_fail_on_the_asset_in_identifier_order() {
    let dir = fixture("check");
    for resource in ["src/b.rs", "src/a.rs"] {
        add_asset(dir.path(), resource);
    }
    let same = "tests/x.rs\tacceptance\ty\nsrc/b.rs\tunit\ty\n";
    add_second_list(dir.path(), same);

    let v = check(dir.path(), 1);

    let [one_to_one, duplicate] = ASSET;
    let first = absolute(dir.path(), ASSETS);
    let second = absolute(dir.path(), "more-assets.tsv");
    let unlinked = "has no active test_case";
    let listed =
        format!("is listed by test_asset_files[0] ({first}), test_asset_files[1] ({second})");
    let expected = [
        (one_to_one, "src/a.rs", unlinked),
        (one_to_one, "src/b.rs", unlinked),
        (duplicate, "src/b.rs", &listed),
        (duplicate, "tests/x.rs", &listed),
    ];
    let failed = expected.map(|(kind, label, _)| (kind, label, "failed"));
    assert_eq!(found(&v), failed);
    assert_eq!(keys(dir.path(), one_to_one), ["src/a.rs", "src/b.rs"]);
    assert_eq!(keys(dir.path(), duplicate), ["src/b.rs", "tests/x.rs"]);
    for (item, (_, _, message)) in items(&v).iter().zip(expected) {
        assert_eq!(item["error"]["message"], message, "{item}");
        assert!(item.get("info").is_none(), "{item}");
    }
}

/// 設定の一覧の出どころを、`keys` の行に置き換える。
fn set_sources(dir: &Path, keys: &str) {
    let files = "test_asset_files: [test-assets.tsv]\n";
    replace(dir, "mitodoke.yaml", files, &format!("{keys}\n"));
}

/// 一覧を作れずに exit code 2 で終わることを確かめ、誤りのコードと文の組を返す。
fn inventory_errors(dir: &Path) -> Vec<(String, String)> {
    let v = check(dir, 2);
    assert_eq!(v["results"], json!([]), "{v}");
    let config = absolute(dir, "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    let text = |value: &Value| value.as_str().unwrap().to_string();
    let errors = v["errors"].as_array().unwrap().iter();
    errors
        .map(|e| (text(&e["code"]), text(&e["message"])))
        .collect()
}

#[test]
fn well_formed_inventory_lines_exit_zero() {
    for content in [
        "tests/x.rs\tunit\tx\n",
        "tests/x.rs\tmanual procedure\t\n",
        "\ntests/x.rs\tcharter\tx\n\n",
        "tests/x.rs\tunit\tx\ntests/x.rs\tunit\ty\n",
    ] {
        let dir = fixture("check");
        fs::write(dir.path().join(ASSETS), content).unwrap();

        assert_eq!(found(&check(dir.path(), 0)), [], "{content:?}");
    }
}

#[test]
fn malformed_inventory_lines_exit_two_with_source_and_line_number() {
    for (line, problem) in [
        ("src/a.rs\tunit", "has 2 columns, not 3"),
        ("# comment", "has 1 columns, not 3"),
        ("src/a.rs\tunit\tx\ty", "has 4 columns, not 3"),
        ("\tunit\tx", "has an empty asset identifier"),
        ("src/a.rs\t\tx", "has an empty kind"),
    ] {
        let dir = fixture("check");
        let content = format!("tests/x.rs\tacceptance\tx\n\n{line}\n");
        fs::write(dir.path().join(ASSETS), content).unwrap();

        let list = absolute(dir.path(), ASSETS);
        let message = format!("test_asset_files[0] ({list}) line 3: {problem}");
        let expected = [("E_INPUT".to_string(), message)];
        assert_eq!(inventory_errors(dir.path()), expected);
    }
}

#[test]
fn different_kinds_of_one_asset_exit_two_instead_of_a_duplicate() {
    let other = "tests/x.rs\tunit\ty\n";
    let same_source = fixture("check");
    let content = format!("tests/x.rs\tacceptance\tx\n{other}");
    fs::write(same_source.path().join(ASSETS), content).unwrap();
    let two_sources = fixture("check");
    add_second_list(two_sources.path(), other);

    for (dir, second) in [
        (&same_source, format!("[0] ({{dir}}/{ASSETS}) line 2")),
        (&two_sources, "[1] ({dir}/more-assets.tsv) line 1".into()),
    ] {
        let first = absolute(dir.path(), ASSETS);
        let second = second.replace("{dir}/", &absolute(dir.path(), ""));
        let message = format!(
            "test_asset_files{second}: gives `tests/x.rs` the kind `unit`, \
             but test_asset_files[0] ({first}) line 1 gives `acceptance`"
        );
        let expected = [("E_INPUT".to_string(), message)];
        assert_eq!(inventory_errors(dir.path()), expected);
    }
}

#[test]
fn unreadable_inventory_sources_exit_two_with_the_code_of_the_cause() {
    for (keys, code, source, cause) in [
        (
            "test_asset_commands: [[{command: sh, args: [-c, exit 3]}]]",
            "E_IO",
            "test_asset_commands[0] (`sh`)",
            "`sh` exited with status 3",
        ),
        (
            "test_asset_commands: [[{command: mitodoke-no-such-command}]]",
            "E_IO",
            "test_asset_commands[0] (`mitodoke-no-such-command`)",
            "cannot run `mitodoke-no-such-command`: ",
        ),
        (
            r"test_asset_commands: [[{command: printf, args: ['\377']}]]",
            "E_INPUT",
            "test_asset_commands[0] (`printf`)",
            "is not UTF-8",
        ),
        (
            "test_asset_files: [missing.tsv]",
            "E_NOTFOUND",
            "test_asset_files[0] ({dir}/missing.tsv)",
            "cannot be read: ",
        ),
        (
            "test_asset_files: [docs]",
            "E_IO",
            "test_asset_files[0] ({dir}/docs)",
            "cannot be read: ",
        ),
        (
            "test_asset_files: [bytes.tsv]",
            "E_INPUT",
            "test_asset_files[0] ({dir}/bytes.tsv)",
            "is not UTF-8",
        ),
    ] {
        let dir = fixture("check");
        fs::write(dir.path().join("bytes.tsv"), b"a\tunit\t\xff\n").unwrap();
        set_sources(dir.path(), keys);

        let errors = inventory_errors(dir.path());

        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].0, code, "{errors:?}");
        let source = source.replace("{dir}/", &absolute(dir.path(), ""));
        let start = format!("{source}: {cause}");
        assert!(errors[0].1.starts_with(&start), "{errors:?}");
    }
}

#[test]
fn problems_of_every_inventory_source_are_reported_in_order() {
    let dir = fixture("check");
    set_sources(
        dir.path(),
        "test_asset_files: [missing.tsv]\ntest_asset_commands: [[{command: 'false'}]]",
    );

    let errors = inventory_errors(dir.path());

    let missing = absolute(dir.path(), "missing.tsv");
    let starts = [
        ("E_IO", "test_asset_commands[0] (`false`): ".to_string()),
        ("E_NOTFOUND", format!("test_asset_files[0] ({missing}): ")),
    ];
    assert_eq!(errors.len(), starts.len(), "{errors:?}");
    for ((code, message), (expected, start)) in errors.iter().zip(&starts) {
        assert_eq!(code, expected, "{errors:?}");
        assert!(message.starts_with(start), "{errors:?}");
    }
    let text = mitodoke(dir.path(), &["check"]);
    assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
    let lines = errors
        .iter()
        .map(|(_, message)| format!("error: {message}"));
    let lines: Vec<_> = lines.collect();
    assert_eq!(text.stderr.lines().collect::<Vec<_>>(), lines);
}

#[test]
fn inventory_sources_are_based_on_the_config_directory() {
    let dir = fixture("check");
    let command = "test_asset_commands: [[{command: cat, args: [more-assets.tsv]}]]";
    let files = "test_asset_files: [test-assets.tsv]";
    set_sources(dir.path(), &format!("{command}\n{files}"));
    let list = dir.path().join(ASSETS);
    let fixture_list = fs::read_to_string(&list).unwrap();
    let links = relation("covers", "TC", 7) + &relation("follows", "TP", 9);
    add(dir.path(), "CASE", 20, &links);
    index(dir.path());
    fs::write(&list, fixture_list).unwrap();
    let more = dir.path().join("more-assets.tsv");
    fs::write(more, "tests/20.rs\tunit\tx\n").unwrap();
    // 作業ディレクトリの一覧を読めば、行の誤りになる。
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    for name in [ASSETS, "more-assets.tsv"] {
        fs::write(work.join(name), "broken\n").unwrap();
    }

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "check"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(found(&envelope(&run)), []);
}

#[test]
fn inventory_is_not_read_when_its_contracts_do_not_run() {
    let command = "[{command: sh, args: [-c, 'echo run >> calls; exit 1']}]";
    let keys = format!("test_asset_commands: [{command}]\ntest_asset_files: [missing.tsv]");
    let dir = fixture("check");
    set_sources(dir.path(), &keys);
    assert_eq!(inventory_errors(dir.path()).len(), 2);
    assert!(dir.path().join("calls").exists());

    for (path, from, to, expected) in [
        (RISK, "level: low\n", "", ("unreadable_file", RISK)),
        (SOL, STALE_AFTER, "\"\"", ("invalid_metadata", "解決策")),
    ] {
        let dir = fixture("check");
        set_sources(dir.path(), &keys);
        replace(dir.path(), path, from, to);

        let v = check(dir.path(), 1);

        assert_eq!(found(&v), [(expected.0, expected.1, "failed")]);
        assert!(!v.to_string().contains("E_IO"), "{v}");
        assert!(!dir.path().join("calls").exists());
    }
}

/// 設定で外すテスト資産を書く。
fn exclude_assets(dir: &Path, resources: &[&str]) {
    let entry = |r: &&str| format!("  - {{resource: {r}, reason: 理由}}\n");
    let entries: String = resources.iter().map(entry).collect();
    let keys = format!("test_asset_exclusions:\n{entries}test_asset_files:");
    replace(dir, "mitodoke.yaml", "test_asset_files:", &keys);
}

/// 条件を覆いテスト計画に従う test_case を加え、相対パスを返す。
fn add_linked_case(dir: &Path, n: u32) -> String {
    let links = relation("covers", "TC", 7) + &relation("follows", "TP", 9);
    add(dir, "CASE", n, &links)
}

#[test]
fn asset_from_several_sources_fails_even_when_excluded() {
    let print = "[{command: cat, args: [test-assets.tsv]}]";
    let command = |n| format!("test_asset_commands[{n}] (`cat`)");
    let file = |n, name| format!("test_asset_files[{n}] ({{dir}}/{name})");
    let copied = "copied.tsv";
    for (keys, first, second) in [
        (
            format!("test_asset_commands: [{print}, {print}]"),
            command(0),
            command(1),
        ),
        (
            format!("test_asset_files: [{ASSETS}, {copied}]"),
            file(0, ASSETS),
            file(1, copied),
        ),
        (
            format!("test_asset_files: [{ASSETS}, {ASSETS}]"),
            file(0, ASSETS),
            file(1, ASSETS),
        ),
        (
            format!("test_asset_commands: [{print}]\ntest_asset_files: [{copied}]"),
            command(0),
            file(0, copied),
        ),
    ] {
        let dir = fixture("check");
        add_asset(dir.path(), "src/a.rs");
        fs::copy(dir.path().join(ASSETS), dir.path().join(copied)).unwrap();
        exclude_assets(dir.path(), &["src/a.rs"]);
        set_sources(dir.path(), &keys);

        let v = check(dir.path(), 1);

        let expected = ["src/a.rs", "tests/x.rs"].map(|r| (ASSET[1], r, "failed"));
        assert_eq!(found(&v), expected, "{keys}");
        let message = format!("is listed by {first}, {second}");
        let message = message.replace("{dir}/", &absolute(dir.path(), ""));
        for item in items(&v) {
            assert_eq!(item["error"]["message"], message, "{keys}");
        }
    }
}

#[test]
fn one_to_one_violations_of_every_target_are_ordered_by_key() {
    let dir = fixture("check");
    let path = dir.path();
    let [missing, first, second] = [20, 21, 22].map(|n| add_linked_case(path, n));
    // パスとしては同じでも、文字列が違えば別の資産になる。
    replace(path, &missing, "tests/20.rs", "./tests/20.rs");
    replace(path, &second, "tests/22.rs", "tests/21.rs");
    exclude_assets(path, &["./tests/20.rs", "tests/x.rs"]);
    index(path);

    let v = check(path, 1);

    let shared = |n| {
        let other = id("CASE", n);
        format!("has the resource `tests/21.rs`, which {other} also has")
    };
    let unlisted = "which is not in the test asset inventory";
    let unlinked = "has no active test_case".to_string();
    let case = |n| (id("CASE", n), name("CASE", n));
    let same = |text: &str| (text.to_string(), text.to_string());
    // 契約は資産、文書、設定ファイルの順に違反を返す。key の順では文書、設定ファイル、資産になる。
    let expected = [
        (
            case(20),
            Some(&missing),
            format!("has the resource `./tests/20.rs`, {unlisted}"),
        ),
        (case(21), Some(&first), shared(22)),
        (case(22), Some(&second), shared(21)),
        (
            same("mitodoke.yaml"),
            None,
            format!("excludes `./tests/20.rs`, {unlisted}"),
        ),
        (same("tests/20.rs"), None, unlinked.clone()),
        (same("tests/22.rs"), None, unlinked),
    ];
    let labels = expected.each_ref().map(|((_, label), ..)| label.as_str());
    assert_eq!(found(&v), labels.map(|label| (ASSET[0], label, "failed")));
    let expected_keys = expected.each_ref().map(|((key, _), ..)| key.as_str());
    // text 出力は、1 つの item の指摘ごとに 1 行を出す。
    let mut found_keys = keys(path, ASSET[0]);
    found_keys.dedup();
    assert_eq!(found_keys, expected_keys);
    for (item, (_, file, message)) in items(&v).iter().zip(&expected) {
        assert_eq!(item["error"]["message"], *message, "{item}");
        let file = file.map(|file| json!(file));
        assert_eq!(item["info"].get("file"), file.as_ref(), "{item}");
    }
    // 1 つの資産が当たる違反はすべて出て、設定ファイルの違反は 1 つの item にまとまる。
    let linked = [("./tests/20.rs", 20), ("tests/x.rs", 8)].map(|(r, n)| {
        format!(
            "excludes `{r}`, which {} has as its resource",
            id("CASE", n)
        )
    });
    let additional = &items(&v)[3]["error"]["detail"]["additional"];
    assert_eq!(*additional, json!(linked));
}

#[test]
fn empty_side_of_one_to_one_is_still_compared() {
    let empty_list = fixture("check");
    fs::write(empty_list.path().join(ASSETS), "").unwrap();
    let no_source = fixture("check");
    set_sources(no_source.path(), "");
    for dir in [empty_list, no_source] {
        let v = check(dir.path(), 1);
        assert_eq!(found(&v), [(ASSET[0], "ケース", "failed")]);
    }

    let no_case = fixture("check");
    fs::remove_file(no_case.path().join("docs/test/general/case.md")).unwrap();
    index(no_case.path());
    let expected = [
        (ASSET[0], "tests/x.rs", "failed"),
        ("uncovered_test_condition", "条件", "success"),
    ];
    assert_eq!(found(&check(no_case.path(), 1)), expected);
}

#[test]
fn excluded_assets_and_deprecated_test_cases_are_not_counted() {
    let unlinked = fixture("check");
    let path = unlinked.path();
    add_asset(path, "src/a.rs");
    assert_failed(path, &[(ASSET[0], "src/a.rs")]);
    exclude_assets(path, &["src/a.rs"]);
    assert_eq!(found(&check(path, 0)), []);

    let deprecated = fixture("check");
    let path = deprecated.path();
    let original = fs::read_to_string(path.join(ASSETS)).unwrap();
    let case = add_linked_case(path, 20);
    replace(path, &case, "status: stable", "status: deprecated");
    index(path);
    assert_failed(path, &[(ASSET[0], "tests/20.rs")]);
    // 一覧に無い資産を deprecated の test_case だけが指しても、違反にならない。
    let listed = fs::read_to_string(path.join(ASSETS)).unwrap();
    fs::write(path.join(ASSETS), original).unwrap();
    assert_eq!(found(&check(path, 0)), []);
    fs::write(path.join(ASSETS), listed).unwrap();
    exclude_assets(path, &["tests/20.rs"]);
    assert_eq!(found(&check(path, 0)), []);
}

/// 条件の item に technique を足す。
fn add_technique(dir: &Path, technique: &str) {
    add_lines(dir, TC, &format!("technique: {technique}\n"));
}

#[test]
fn paired_design_of_the_same_technique_is_not_a_violation() {
    let dir = fixture("check");
    add_technique(dir.path(), "decision_table");
    fs::write(dir.path().join(TC_DESIGN), DECISION_TABLE).unwrap();
    // 区分の下の、test_condition の無いサブディレクトリは探さない。
    fs::create_dir(dir.path().join("docs/test/general/sub")).unwrap();
    let unsearched = "docs/test/general/sub/x.test-design.json";
    fs::write(dir.path().join(unsearched), DECISION_TABLE).unwrap();

    assert_eq!(found(&check(dir.path(), 0)), []);

    // 区分の直下に無い test_condition も、隣の JSON と対になる。
    move_to_sub(dir.path(), TC);
    move_to_sub(dir.path(), TC_DESIGN);
    fs::remove_file(dir.path().join(unsearched)).unwrap();
    index(dir.path());

    let v = check(dir.path(), 1);

    assert_eq!(found(&v), [("misplaced_item", "条件", "failed")]);
}

#[test]
fn paired_design_violations_fail_on_the_test_condition() {
    let repeated = DECISION_TABLE.replace(r#""a":"Y""#, r#""a":"Y","a":"N""#);
    let no_technique = "has a paired tc.test-design.json but no technique";
    let mismatch = "has technique cfd, but tc.test-design.json has decision_table";
    let not_json = "has a paired tc.test-design.json that is not JSON: ";
    let schema = "has a paired tc.test-design.json that does not match the schema: ";
    for (technique, content, expected) in [
        (
            Some("cfd"),
            None,
            &["has no paired tc.test-design.json for its technique cfd"][..],
        ),
        (None, Some(DECISION_TABLE), &[no_technique]),
        (Some("cfd"), Some(DECISION_TABLE), &[mismatch]),
        (Some("cfd"), Some("{"), &[not_json]),
        (Some("decision_table"), Some(&repeated), &[schema]),
        (Some("cfd"), Some(&repeated), &[mismatch, schema]),
    ] {
        let dir = fixture("check");
        if let Some(technique) = technique {
            add_technique(dir.path(), technique);
        }
        if let Some(content) = content {
            fs::write(dir.path().join(TC_DESIGN), content).unwrap();
        }

        let v = check(dir.path(), 1);

        let kind = "inconsistent_test_design_json";
        assert_eq!(found(&v), [(kind, "条件", "failed")], "{expected:?}");
        assert_eq!(items(&v)[0]["info"]["file"], TC);
        let error = &items(&v)[0]["error"];
        let additional = error["detail"]["additional"].as_array();
        let messages: Vec<_> = [&error["message"]]
            .into_iter()
            .chain(additional.into_iter().flatten())
            .map(|m| m.as_str().unwrap())
            .collect();
        assert_eq!(messages.len(), expected.len(), "{messages:?}");
        for (message, start) in messages.iter().zip(expected) {
            assert!(message.starts_with(start), "{message}");
        }
    }
}

#[test]
fn design_without_a_test_condition_fails_on_its_file() {
    let dir = fixture("check");
    let [orphan, broken] = ["y", "x"].map(|n| format!("docs/test/general/{n}.test-design.json"));
    fs::write(dir.path().join(&orphan), DECISION_TABLE).unwrap();
    fs::write(dir.path().join(&broken), "").unwrap();

    let v = check(dir.path(), 1);

    let kind = "inconsistent_test_design_json";
    let expected = [&broken, &orphan].map(|path| (kind, path.as_str(), "failed"));
    assert_eq!(found(&v), expected);
    assert!(items(&v).iter().all(|i| i.get("info").is_none()), "{v}");
    let message = |n: usize| items(&v)[n]["error"]["message"].as_str().unwrap();
    assert!(message(0).starts_with("is not JSON: "), "{v}");
    assert_eq!(
        message(1),
        "has no test_condition of the same slug in its directory"
    );
}

#[test]
fn design_that_cannot_be_read_exits_two_only_when_the_contract_runs() {
    let dir = fixture("check");
    fs::create_dir(dir.path().join(TC_DESIGN)).unwrap();

    let v = check(dir.path(), 2);

    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["errors"][0]["code"], "E_IO", "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    let text = mitodoke(dir.path(), &["check"]);
    assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
    let design = absolute(dir.path(), TC_DESIGN);
    assert!(text.stderr.contains(&design), "{text:?}");

    replace(dir.path(), RISK, "level: low\n", "");
    let v = check(dir.path(), 1);
    assert_eq!(found(&v), [("unreadable_file", RISK, "failed")]);
}

/// 置き場所を設定に持たない独自の型を 2 つ加える。`event` の ID は UUIDv7、`memo` の ID は連番の形にし、
/// `memo` は `item_ref` のフィールドと、そのリストのフィールドを持つ。
fn add_types_without_location(dir: &Path) {
    let types = r"    - id: event
      display_name: Event
      prefix: EVT
      id_format: '{prefix}-{uuid7}'
      fields: []
      allowed_targets:
        - {relation: derives_from, targets: [use_case]}
    - id: memo
      display_name: Memo
      prefix: MEMO
      id_format: '{prefix}-{seq:08}'
      fields:
        - {name: about, display_name: About, field_type: item_ref, required: false}
        - {name: refs, display_name: Refs, field_type: !list item_ref, required: false}
      allowed_targets:
        - {relation: derives_from, targets: [use_case]}
";
    let spec = "    - id: spec\n";
    replace(dir, "mitodoke.yaml", spec, &format!("{types}{spec}"));
}

#[test]
fn custom_types_follow_their_id_format_item_ref_fields_and_location() {
    let dir = fixture("check");
    add_types_without_location(dir.path());
    let event = id("EVT", 1).replace("-4000-", "-7000-");
    let memo = format!("MEMO-{:08}", 1);
    let refs = format!("about: {event}\nrefs: [{}, {event}]\n", id("REQ", 3));
    let write = |path: &str, item_id: &str, type_id: &str, lines: &str, body: &str| {
        let parent = relation("derives_from", "UC", 2);
        let content = format!(
            "---\nid: {item_id}\ntype: {type_id}\nname: {type_id}\nstatus: stable\n{GENERATED}{parent}{lines}---\n{body}\n"
        );
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    };
    // 連番の ID は、本文に書いても ID の置き場所の違反にならない。
    write(
        "docs/notes/event.md",
        &event,
        "event",
        "",
        &format!("# {memo}"),
    );
    write(
        "docs/notes/memo.md",
        &memo,
        "memo",
        &refs,
        &format!("# {memo}"),
    );

    assert_eq!(found(&check(dir.path(), 0)), []);

    let body = format!("{event} {}", short("EVT"));
    write("docs/notes/event.md", &event, "event", "", &body);
    fs::remove_file(dir.path().join("docs/notes/memo.md")).unwrap();
    write("docs/requirements/sub/memo.md", &memo, "memo", &refs, "");

    let v = check(dir.path(), 1);

    assert_eq!(
        found(&v),
        [
            ("misplaced_id", "event", "failed"),
            ("misplaced_item", "memo", "failed"),
        ]
    );
    let error = &items(&v)[0]["error"];
    let full = format!("has the full ID {event} outside id, the relations and the item_ref fields");
    assert_eq!(error["message"], full);
    let short = format!("has the short ID {}", short("EVT"));
    assert!(
        error["detail"]["additional"].to_string().contains(&short),
        "{v}"
    );
    assert_eq!(
        items(&v)[1]["error"]["message"],
        "is under the location of requirement"
    );
}

#[test]
fn contracts_without_builtin_names_apply_to_custom_types() {
    let dir = fixture("check");
    let path = dir.path();
    let parent = relation("derives_from", "UC", 2);
    for (n, lines) in [
        (20, "covers: 5\n"),
        (21, &format!("# {}\n", short("SPEC"))),
        (22, "risk_exempt: x\n"),
        (23, "stale_after: x\n"),
        (24, "verified: {}\n"),
    ] {
        add(path, "SPEC", n, &(lines.to_string() + &parent));
    }
    let misplaced = add(path, "SPEC", 25, &parent);
    move_to_sub(path, &misplaced);
    add(path, "SPEC", 26, "");
    index(path);
    let spec_index = "docs/specs/index.md";
    fs::remove_file(path.join(spec_index)).unwrap();

    let v = check(path, 1);

    let labels = [20, 21, 22, 23, 24, 25, 26].map(|n| name("SPEC", n));
    let expected = [
        ("orphan_item", labels[6].as_str()),
        ("malformed_frontmatter", &labels[0]),
        ("misplaced_id", &labels[1]),
        ("outdated_file", spec_index),
        ("undeclared_frontmatter_key", &labels[2]),
        ("invalid_okf_key", &labels[3]),
        ("okf_constraint_violation", &labels[4]),
        ("misplaced_item", &labels[5]),
    ];
    assert_eq!(found(&v), expected.map(|(c, l)| (c, l, "failed")));
}

#[test]
fn contracts_with_builtin_names_do_not_apply_to_custom_types() {
    let dir = fixture("check");
    let path = dir.path();
    // 組み込みの型と同じ名前のフィールドと relation を、独自の型に持たせる。
    let field = |name| {
        format!("        - {{name: {name}, display_name: X, field_type: text, required: false}}\n")
    };
    let fields = ["likelihood", "impact", "level", "technique"].map(field);
    let fields = format!("      fields:\n{}", fields.concat());
    replace(path, "mitodoke.yaml", "      fields: []\n", &fields);
    let derives = "        - {relation: derives_from, targets: [use_case]}\n";
    let supersedes = "        - {relation: supersedes, targets: [spec]}\n";
    let targets = format!("{derives}{supersedes}");
    replace(path, "mitodoke.yaml", derives, &targets);
    // risk なら level の導出、test_condition なら対の JSON、ADR なら supersedes の先、
    // test_case なら follows の無いことが違反になる。
    let lines = [
        "likelihood: low\nimpact: low\nlevel: high\ntechnique: cfd\n".to_string(),
        relation("supersedes", "SPEC", 13),
        relation("covers", "TC", 7),
        relation("derives_from", "UC", 2),
    ];
    add(path, "SPEC", 20, &lines.concat());
    index(path);

    assert_eq!(found(&check(path, 0)), []);
}

/// つながりの欠けとテスト資産の 2 つを除く、構造の契約の item。1:1 は有効な test_case だけを数え、
/// 重複は `status` を持たない資産の違反なので、`deprecated` の item の比較に使わない。
fn structural(v: &Value) -> Vec<&Value> {
    let is_structural = |i: &&Value| {
        let kind = i["kind"].as_str().unwrap();
        !CONTRACTS[CONNECTION..].contains(&kind) && !ASSET.contains(&kind)
    };
    items(v).iter().filter(is_structural).collect()
}

#[test]
fn structural_contracts_apply_to_deprecated_items() {
    let later = graph_violating_every_later_contract();
    let path = later.path();
    let lines = "technique: cfd\n".to_string() + &relation("mitigates", "RISK", 6);
    add(path, "TC", 90, &lines);
    // 生成し直した index.md のうち 1 つを消し、差分の違反を保つ。
    let index_without_adr = || {
        index(path);
        fs::remove_file(path.join(ADR_INDEX)).unwrap();
    };
    index_without_adr();
    let before = check(path, 1);
    let before = structural(&before);
    // 文書を対象にする item だけが info を持つ。
    let documents = before.iter().filter(|i| i.get("info").is_some());
    let mut kinds: Vec<_> = documents.clone().map(|i| &i["kind"]).collect();
    kinds.dedup();
    let expected = CONTRACTS[EARLY..CONNECTION].iter();
    let expected = expected.filter(|c| **c != "outdated_file" && !ASSET.contains(c));
    let expected: Vec<_> = expected.collect();
    assert_eq!(kinds, expected);
    let files: BTreeSet<_> = documents
        .map(|i| i["info"]["file"].as_str().unwrap())
        .collect();
    for file in files {
        replace(path, file, "status: stable", "status: deprecated");
    }
    index_without_adr();

    let after = check(path, 1);

    let summary = |i: &&Value| ["kind", "label", "status"].map(|key| i[key].clone());
    let summaries = |found: &[&Value]| found.iter().map(summary).collect::<Vec<_>>();
    assert_eq!(summaries(&structural(&after)), summaries(&before));

    let early = fixture("check");
    replace(early.path(), SOL, STALE_AFTER, "\"\"");
    let copied = copy(early.path(), REQ);
    for file in [SOL, REQ, &copied] {
        replace(early.path(), file, "status: stable", "status: deprecated");
    }
    assert_eq!(
        found(&check(early.path(), 1)),
        [
            ("duplicate_identifier", copied.as_str(), "failed"),
            ("duplicate_identifier", REQ, "failed"),
            ("invalid_metadata", "解決策", "failed"),
        ]
    );
}

#[test]
fn risk_section_is_checked_against_the_test_categories() {
    let categories = "test_categories: [general]";
    let dir = fixture("check");
    let path = dir.path();
    replace(path, RISK, "section: general", "section: extra");

    let v = check(path, 1);

    assert_eq!(found(&v), [("unreadable_file", RISK, "failed")]);
    let error = &items(&v)[0]["error"];
    assert_eq!(error["code"], "E_MITODOKE_UNREADABLE_FILE");
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("extra"), "{message}");
    assert_eq!(mitodoke(path, &["gap"]).code, Some(2));

    let extended = "test_categories: [general, extra]";
    replace(path, "mitodoke.yaml", categories, extended);
    index(path);
    assert_eq!(found(&check(path, 0)), []);

    for broken in ["[]", "[general, general]", "[a/b]", "[.]", "[..]"] {
        let dir = fixture("check");
        let list = format!("test_categories: {broken}");
        replace(dir.path(), "mitodoke.yaml", categories, &list);
        let before = snapshot(dir.path());

        let v = check(dir.path(), 2);

        assert_eq!(v["results"], json!([]), "{broken}: {v}");
        let message = v["errors"][0]["message"].as_str().unwrap();
        assert!(message.contains("test_categories"), "{message}");
        assert_eq!(snapshot(dir.path()), before, "{broken}");
    }
}

#[test]
fn generated_by_rejects_only_empty_quote_backslash_and_line_breaks() {
    let forbidden = "has a double quote, a backslash or a line break";
    // 値は、YAML の二重引用符の中の綴りで書く。
    for (by, reason) in [
        ("", Some("is empty")),
        (r#"a\"b"#, Some(forbidden)),
        (r"a\\b", Some(forbidden)),
        (r"a\nb", Some(forbidden)),
        (r"a\rb", Some(forbidden)),
        ("human:alice", None),
        ("claude-code/claude-opus-5-5", None),
        ("a/b", None),
        ("a b", None),
        (" ", None),
        (r"a\tb", None),
        ("{{ x }} {% y %}", None),
        ("なんでも 1.0", None),
    ] {
        let dir = fixture("check");
        replace(dir.path(), REQ, "\"human:a\"", &format!("\"{by}\""));

        let v = check(dir.path(), i32::from(reason.is_some()));

        let Some(reason) = reason else {
            assert_eq!(found(&v), [], "{by}");
            continue;
        };
        let kind = "okf_constraint_violation";
        assert_eq!(found(&v), [(kind, "要件", "failed")], "{by}");
        let message = format!("has a generated.by that {reason}");
        assert_eq!(items(&v)[0]["error"]["message"], message, "{by}");
    }
}

/// `dir` の `check` が、契約名と `label` の組の列だけを失敗の item にすることを確かめる。
fn assert_failed(dir: &Path, expected: &[(&str, &str)]) {
    let v = check(dir, 1);
    let expected = expected
        .iter()
        .map(|(kind, label)| (*kind, *label, "failed"));
    assert_eq!(found(&v), expected.collect::<Vec<_>>());
}

// 次の 4 つは、sara の挙動を確かめた入力で、check の結果を固定する。

#[test]
fn test_case_without_covers_fails_though_sara_accepts_it() {
    let dir = fixture("check");
    add(dir.path(), "CASE", 20, &relation("follows", "TP", 9));
    index(dir.path());

    let case = name("CASE", 20);
    let contract = "test_case_without_covers_or_follows";
    assert_failed(dir.path(), &[(contract, &case)]);
}

#[test]
fn undeclared_keys_and_malformed_okf_values_fail_though_sara_accepts_them() {
    for (from, to, contract) in [
        (
            "status: stable\n",
            "status: stable\nfoo_unknown: x\n",
            "undeclared_frontmatter_key",
        ),
        (
            "status: stable\n",
            "status: stable\nstale_after: \"not-a-date\"\n",
            "invalid_okf_key",
        ),
        (
            "status: stable\n",
            "status: stable\nverified: \"garbage\"\n",
            "okf_constraint_violation",
        ),
        (GENERATED, "generated: 42\n", "malformed_frontmatter"),
    ] {
        let dir = fixture("check");
        replace(dir.path(), REQ, from, to);
        assert_failed(dir.path(), &[(contract, "要件")]);
    }
}

#[test]
fn items_with_only_inverse_relations_are_orphans_but_not_unconnected() {
    // sara の接続漏れは、張り先の側に書いた逆向きの relation を数えない。辺の契約とつながりの欠けは数える。
    let dir = fixture("check");
    let path = dir.path();
    add(path, "RISK", 20, &relation("is_mitigated_by", "TC", 21));
    add(path, "TC", 21, &relation("is_covered_by", "CASE", 20));
    add(path, "CASE", 20, "");
    let plan = "docs/test-plan/tp.md";
    add_lines(path, plan, &relation("is_followed_by", "CASE", 20));
    index(path);

    let labels = [name("CASE", 20), name("RISK", 20), name("TC", 21)];
    let expected = labels.each_ref().map(|l| ("orphan_item", l.as_str()));
    assert_failed(path, &expected);
}

#[test]
fn mutual_references_are_a_cycle() {
    let dir = fixture("check");
    for (n, to) in [(20, 21), (21, 20)] {
        let lines = relation("justifies", "REQ", 3) + &relation("references", "ADR", to);
        add(dir.path(), "ADR", n, &lines);
    }
    index(dir.path());
    let adrs = [20, 21].map(|n| name("ADR", n));
    let expected = adrs.each_ref().map(|a| ("circular_reference", a.as_str()));
    assert_failed(dir.path(), &expected);
}

#[test]
fn only_files_returned_by_the_loader_are_items() {
    let dir = fixture("check");
    let path = dir.path();
    // body.md と fence.md は、item として数えれば宣言の無いキーと ID の置き場所の違反になる。
    let lines = format!("type: requirement\nfoo: x\n{}\n", short("REQ"));
    for (file, content) in [
        ("plain.md", "# frontmatter の無い文書\n".to_string()),
        ("body.md", format!("# 本文だけの type\n\n{lines}")),
        ("fence.md", format!("# 後ろの区切り\n\n---\n{lines}---\n")),
    ] {
        fs::write(path.join("docs/requirements").join(file), content).unwrap();
    }
    assert_eq!(found(&check(path, 0)), []);

    // リポジトリの形にして、.gitignore が効く実装なら外れる item を置く。
    let ignored = add(
        path,
        "REQ",
        20,
        &("foo: x\n".to_string() + &exempt_requirement()),
    );
    index(path);
    fs::create_dir_all(path.join(".git/objects")).unwrap();
    fs::create_dir_all(path.join(".git/refs")).unwrap();
    fs::write(path.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(path.join(".gitignore"), format!("/{ignored}\n")).unwrap();

    let label = name("REQ", 20);
    assert_failed(path, &[("undeclared_frontmatter_key", &label)]);
}

/// 一覧を、呼ばれるたびに 1 行を記録するコマンドで列挙する設定にする。
fn set_counted_listing(dir: &Path) {
    let script = "echo run >> calls; cat test-assets.tsv";
    let command = format!("[{{command: sh, args: [-c, '{script}']}}]");
    set_sources(dir, &format!("test_asset_commands: [{command}]"));
}

/// 列挙のコマンドが呼ばれた回数。
fn listing_calls(dir: &Path) -> usize {
    let calls = fs::read_to_string(dir.join("calls")).unwrap();
    calls.lines().count()
}

/// 列挙のコマンドを呼ぶ回数は、item の数に依らず 1 回になる。
/// 所要時間は合否に使わず、伸び方を人が見て判断する。成功したテストの出力を隠されないよう、標準エラーに直接書く。
#[test]
fn listing_command_runs_once_and_elapsed_time_is_recorded_for_two_graph_sizes() {
    for count in [10, 1000] {
        let dir = fixture("check");
        set_counted_listing(dir.path());
        // 辺の突き合わせも伸びるよう、requirement と、それを覆い軽減される risk を半分ずつ加える。
        for n in 100..100 + count / 2 {
            add(dir.path(), "REQ", n, &relation("derives_from", "UC", 2));
            let threatens = relation("threatens", "REQ", n);
            let mitigated = relation("is_mitigated_by", "TC", 7);
            add(dir.path(), "RISK", n, &(threatens + &mitigated));
        }
        index(dir.path());

        let started = Instant::now();
        let v = check(dir.path(), 0);
        let elapsed = started.elapsed().as_millis();

        assert_eq!(found(&v), []);
        assert_eq!(listing_calls(dir.path()), 1, "{count} added items");
        writeln!(io::stderr(), "check with {count} added items: {elapsed} ms").unwrap();
    }
}

/// git と列挙のコマンドを呼ぶ回数は、本文か対の JSON を変えた item と改名した item の数に依らない。
/// 所要時間は合否に使わず、標準エラーに直接書く。
#[test]
fn git_calls_are_the_same_and_elapsed_time_is_recorded_for_two_graph_sizes() {
    let git = CountingGit::new();
    let changed_design = DECISION_TABLE.replace("\"a\"", "\"b\"");
    let calls = [10, 1000].map(|count| {
        let dir = fixture("check");
        let path = dir.path();
        set_counted_listing(path);
        // requirement と、対の JSON を持つ test_condition を半分ずつ加える。
        let added: Vec<_> = (100..100 + count / 2)
            .map(|n| {
                let requirement = add(path, "REQ", n, &exempt_requirement());
                let mitigates = relation("mitigates", "RISK", 6);
                let covered = relation("is_covered_by", "CASE", 8);
                let lines = format!("technique: decision_table\n{mitigates}{covered}");
                let condition = add(path, "TC", n, &lines);
                let design = condition.replace(".md", ".test-design.json");
                fs::write(path.join(&design), DECISION_TABLE).unwrap();
                (requirement, condition, design)
            })
            .collect();
        git_repository(path);
        for (requirement, condition, design) in &added {
            append(path, requirement);
            let renamed = requirement.replace(".md", "-renamed.md");
            fs::rename(path.join(requirement), path.join(renamed)).unwrap();
            append(path, condition);
            fs::write(path.join(design), &changed_design).unwrap();
        }
        index(path);

        let started = Instant::now();
        let (run, calls) = git.mitodoke(path, &[&["--json", "check"], WITH_BASE].concat());
        let elapsed = started.elapsed().as_millis();

        assert_eq!(run.code, Some(0), "{run:?}");
        let v = envelope(&run);
        let contracts: Vec<_> = found(&v).into_iter().map(|(c, _, _)| c).collect();
        assert_eq!(contracts, vec![NOT_UPDATED; added.len() * 2]);
        assert_eq!(listing_calls(path), 1, "{count} added items");
        writeln!(
            io::stderr(),
            "check --base with {count} added items: {elapsed} ms"
        )
        .unwrap();
        // 基準のリビジョンを渡さない実行は git を呼ばない。
        let (run, without_base) = git.mitodoke(path, &["check"]);
        assert_eq!((run.code, without_base), (Some(0), 0), "{run:?}");
        calls
    });

    assert!(calls[0] > 0, "git was not called");
    assert_eq!(calls[0], calls[1]);
}

#[test]
fn time_in_the_second_of_the_run_is_not_later_than_now() {
    let dir = fixture("check");
    // 下流のある item の時刻を進めると、下流が再確認待ちになる。
    let original = fs::read_to_string(dir.path().join(EXEMPT)).unwrap();
    let started = |v: &Value| v["startedAt"].as_str().unwrap().to_string();
    let mut now = started(&check(dir.path(), 0));
    // 前の実行の開始時刻を書き、同じ秒に始まった実行になるまで繰り返す。
    for _ in 0..20 {
        fs::write(dir.path().join(EXEMPT), &original).unwrap();
        replace(dir.path(), EXEMPT, AT, &now);
        let verified = format!("verified:\n  - {{by: \"human:a\", at: \"{now}\"}}\n");
        add_lines(dir.path(), EXEMPT, &verified);

        let v = check(dir.path(), 0);

        assert_eq!(found(&v), []);
        if started(&v) == now {
            return;
        }
        now = started(&v);
    }
    panic!("no run started in the same second as the written timestamp");
}

#[test]
fn single_item_violation_of_a_duplicated_id_is_reported_on_the_file() {
    let dir = fixture("check");
    let copied = copy(dir.path(), REQ);
    add_lines(dir.path(), &copied, "foo: x\n");

    let v = check(dir.path(), 1);

    assert_eq!(
        found(&v),
        [
            ("duplicate_identifier", copied.as_str(), "failed"),
            ("duplicate_identifier", REQ, "failed"),
            ("undeclared_frontmatter_key", &copied, "failed"),
        ]
    );

    let dir = fixture("check");
    let copied = copy(dir.path(), UC);
    replace(dir.path(), &copied, VERIFIED, "");
    let v = check(dir.path(), 1);
    let expected = ("unverified_validation", copied.as_str(), "success");
    assert_eq!(found(&v)[2..], [expected]);
}

#[test]
fn empty_required_value_is_reported_on_the_document() {
    let dir = fixture("check");
    replace(dir.path(), SOL, STALE_AFTER, "\"\"");

    let v = check(dir.path(), 1);

    assert_eq!(found(&v), [("invalid_metadata", "解決策", "failed")]);
    assert_eq!(items(&v)[0]["info"]["file"], SOL);
}

#[test]
fn index_differences_are_failed_items() {
    let dir = fixture("check");
    fs::remove_file(dir.path().join(ADR_INDEX)).unwrap();
    fs::write(dir.path().join("docs/design/index.md"), "# x\n").unwrap();
    let leftover = "docs/adr/old/index.md";
    fs::create_dir(dir.path().join("docs/adr/old")).unwrap();
    fs::write(dir.path().join(leftover), "# old\n").unwrap();

    let v = check(dir.path(), 1);

    let messages: Vec<_> = items(&v)
        .iter()
        .map(|i| (i["label"].as_str().unwrap(), &i["error"]["message"]))
        .collect();
    assert_eq!(
        messages,
        [
            (ADR_INDEX, &json!("does not exist")),
            (leftover, &json!("is not a generated file")),
            (
                "docs/design/index.md",
                &json!("differs from the generated content")
            ),
        ]
    );
}

#[test]
fn index_that_cannot_be_read_exits_two() {
    let dir = fixture("check");
    fs::remove_file(dir.path().join(ADR_INDEX)).unwrap();
    fs::create_dir(dir.path().join(ADR_INDEX)).unwrap();

    let v = check(dir.path(), 2);

    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["errors"][0]["code"], "E_IO", "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    let text = mitodoke(dir.path(), &["check"]);
    assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
    let index = absolute(dir.path(), ADR_INDEX);
    assert!(text.stderr.contains(&index), "{text:?}");
}

#[test]
fn check_reads_model_built_from_config_and_writes_nothing() {
    let complete = fixture("check");
    // コミットした model.yaml を読めば、独自の型の item は違反でなく読み飛ばしになる。
    let violated = fixture("check");
    let broken = relation("derives_from", "UC", 99);
    add(violated.path(), "SPEC", 20, &broken);
    index(violated.path());

    let repository = repository_violating_every_later_contract();
    for (dir, args, code) in [
        (&complete, WITHOUT_BASE, 0),
        (&violated, WITHOUT_BASE, 1),
        (&repository, WITH_BASE, 1),
    ] {
        let before = snapshot(dir.path());
        check_with(dir.path(), args, code);
        assert_eq!(snapshot(dir.path()), before);
    }
    let label = name("SPEC", 20);
    let v = check(violated.path(), 1);
    assert_eq!(found(&v), [("broken_reference", label.as_str(), "failed")]);
}

#[test]
fn graph_without_items_exits_zero() {
    let dir = fixture("check");
    fs::remove_dir_all(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join(ASSETS), "").unwrap();
    index(dir.path());

    let v = check(dir.path(), 0);

    let kind = "quality_characteristic_without_risk";
    assert_eq!(found(&v), [(kind, "reliability", "success")]);
}

#[test]
fn config_option_resolves_paths_from_config_directory() {
    let dir = fixture("check");
    replace(dir.path(), REQ, &id("UC", 2), &id("UC", 99));
    fs::remove_file(dir.path().join(ADR_INDEX)).unwrap();
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    // 作業ディレクトリの設定を読めば誤りになる。
    fs::write(work.join("mitodoke.yaml"), "unknown: 1\n").unwrap();

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "check"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let v = envelope(&run);
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    let failed: Vec<_> = items(&v)
        .iter()
        .filter(|i| i["status"] == "failed")
        .collect();
    assert_eq!(failed.len(), 2, "{v}");
    assert_eq!(failed[0]["label"], "要件");
    assert_eq!(failed[0]["info"]["file"], REQ);
    assert_eq!(failed[1]["label"], ADR_INDEX);

    let own = mitodoke(&work, &["--json", "check"]);

    assert_eq!(own.code, Some(2), "{own:?}");
    let config = absolute(&work, "mitodoke.yaml");
    assert_eq!(envelope(&own)["info"]["configFile"], config);
}

#[test]
fn base_revision_is_read_from_the_repository_of_the_config() {
    let (dir, _) = repository_breaking_review(NOT_UPDATED, [20]);
    // 作業ディレクトリは git リポジトリの外にある。
    let work = tempfile::tempdir().unwrap();
    let config = absolute(dir.path(), "mitodoke.yaml");
    let args = [&["--json", "--config", &config, "check"], WITH_BASE].concat();

    let run = mitodoke(work.path(), &args);

    assert_eq!(run.code, Some(0), "{run:?}");
    let label = review_name(NOT_UPDATED, 20);
    let expected = [(NOT_UPDATED, label.as_str(), "success")];
    assert_eq!(found(&envelope(&run)), expected);
}

#[test]
fn missing_config_exits_two_and_parent_is_not_read() {
    let dir = fixture("check");
    let empty = tempfile::tempdir().unwrap();
    let sub = dir.path().join("docs");
    for (dir, args, path) in [
        (sub.as_path(), &["check"][..], "mitodoke.yaml"),
        (empty.path(), &["check"], "mitodoke.yaml"),
        (
            dir.path(),
            &["--config", "other.yaml", "check"],
            "other.yaml",
        ),
    ] {
        let text = mitodoke(dir, args);
        let json = mitodoke(dir, &[args, &["--json"]].concat());

        assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
        assert!(text.stderr.contains(&absolute(dir, path)), "{text:?}");
        assert_eq!(json.code, Some(2), "{json:?}");
        let v = envelope(&json);
        assert_eq!(v["errors"][0]["code"], "E_NOTFOUND");
        assert_eq!(v["results"], json!([]));
        assert!(v.get("info").is_none(), "{v}");
    }
}

#[test]
fn help_and_argument_errors() {
    let empty = tempfile::tempdir().unwrap();
    for args in [
        &["check", "--help"][..],
        &["check", "-h"],
        &["--json", "check", "--help"],
        &["check", "--help", "--nope"],
        &["--json", "check", "--help", "--nope"],
    ] {
        let run = mitodoke(empty.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke check"), "{run:?}");
        assert!(!run.stdout.contains("specVersion"), "{run:?}");
        assert!(run.stderr.is_empty(), "{run:?}");
        assert!(
            run.stdout.replace('\n', " ").contains(
                "Check the items, their connections and the generated index.md files against every contract"
            ),
            "{run:?}"
        );
    }

    let dir = fixture("check");
    for (args, cause) in [
        (&["check", "--nope"][..], "--nope"),
        (&["check", "--nope", "--help"], "--nope"),
        (&["check", "extra"], "extra"),
        (&["check", "--config"], "--config"),
        (&["check", "--base"], "--base"),
    ] {
        let run = mitodoke(dir.path(), args);
        let json = mitodoke(dir.path(), &[&["--json"], args].concat());

        assert_eq!((run.code, run.stdout.as_str()), (Some(2), ""), "{args:?}");
        let first = run.stderr.lines().next().unwrap();
        assert!(first.contains(cause), "{args:?}: {run:?}");
        assert_eq!(json.code, Some(2), "{args:?}: {json:?}");
        let error = &envelope(&json)["errors"][0];
        assert_eq!(error["code"], "E_INPUT", "{args:?}");
        assert_eq!(error["detail"]["argument"], cause, "{args:?}");
    }
}

#[test]
fn text_output_and_diagnostics_stay_english_under_other_locales() {
    let violated = graph_violating_every_later_contract();
    let complete = fixture("check");
    let skipped = fixture("check");
    replace(skipped.path(), TC, "status: stable", "status: bogus");
    let invalid = fixture("check");
    set_strengths(invalid.path(), &[("nosuch", "report")]);
    for (dir, args, code) in [
        (&violated, &["check"][..], 1),
        (&complete, &["check"], 0),
        (&skipped, &["check"], 1),
        (&invalid, &["check"], 2),
        (&complete, &["check", "--help"], 0),
    ] {
        let run_in = |locale| {
            let env = ["LC_ALL", "LANG", "LANGUAGE"].map(|key| (key, locale));
            let run = mitodoke_env(dir.path(), args, &env);
            (run.code, run.stdout, run.stderr)
        };
        let c = run_in("C");
        let japanese = run_in("ja_JP.UTF-8");
        // sara-core は循環の ID を並べる順を決めないので、循環の行を除いて比べる。
        let stable = |text: &str| -> Vec<String> {
            let lines = text.lines().map(str::to_string);
            lines
                .filter(|l| !l.contains("CIRCULAR_REFERENCE"))
                .collect()
        };
        assert_eq!((c.0, japanese.0), (Some(code), Some(code)), "{args:?}");
        assert_eq!(stable(&japanese.1), stable(&c.1), "{args:?}");
        assert_eq!(japanese.2, c.2, "{args:?}");
        for text in [c.1 + &c.2, japanese.1 + &japanese.2] {
            let text = ["追加", "要求"].iter().fold(text, |t, n| t.replace(n, ""));
            assert!(text.is_ascii(), "{args:?}: {text}");
        }
    }
}

/// 見直しの義務の契約 1 つだけに反する item を番号ごとに加え、更新漏れの item の本文は最初のコミットのあとに変える。
/// 加えた item の相対パスを、渡した番号の順に返す。
fn repository_breaking_review<const N: usize>(
    contract: &str,
    numbers: [u32; N],
) -> (TempDir, [String; N]) {
    let dir = fixture("check");
    let paths = numbers.map(|n| break_review(dir.path(), contract, n));
    index(dir.path());
    git_repository(dir.path());
    if contract == NOT_UPDATED {
        for path in &paths {
            append(dir.path(), path);
        }
    }
    (dir, paths)
}

#[test]
fn review_obligation_follows_its_strength_in_check_and_always_fails_fresh() {
    for contract in &CONTRACTS[REVIEW..] {
        let (dir, [path]) = repository_breaking_review(contract, [20]);
        let label = review_name(contract, 20);
        let code = contract.to_uppercase();
        for (strength, status, exit) in [
            (None, "success", 0),
            (Some("report"), "success", 0),
            (Some("failure"), "failed", 1),
        ] {
            let strengths: Vec<_> = strength.iter().map(|s| (*contract, *s)).collect();
            set_strengths(dir.path(), &strengths);

            let v = check_with(dir.path(), WITH_BASE, exit);
            let run = mitodoke(dir.path(), &[&["--json", "fresh"], WITH_BASE].concat());

            assert_eq!(found(&v), [(*contract, label.as_str(), status)]);
            assert_eq!(run.code, Some(1), "{run:?}");
            let fresh = envelope(&run);
            assert_eq!(found(&fresh), [(*contract, label.as_str(), "failed")]);
            let (item, failure) = (&items(&v)[0], &items(&fresh)[0]["error"]);
            assert_eq!(failure["code"], format!("E_MITODOKE_{code}"));
            let message = &failure["message"];
            if strength == Some("failure") {
                assert_eq!(item["error"], *failure);
                assert!(item.get("warnings").is_none(), "{item}");
            } else {
                let warning = json!({"code": format!("W_MITODOKE_{code}"), "message": message});
                assert_eq!(item["warnings"], json!([warning]));
                assert!(item.get("error").is_none(), "{item}");
            }
            assert_eq!(item["info"], items(&fresh)[0]["info"]);
            assert_eq!(item["info"]["file"], path);
        }
    }
}

#[test]
fn review_obligations_are_ordered_by_contract_and_id() {
    let dir = fixture("check");
    let numbers = || CONTRACTS[REVIEW..].iter().zip((110..).step_by(4));
    for (contract, n) in numbers() {
        for n in [n, n + 2] {
            break_review(dir.path(), contract, n);
        }
    }
    index(dir.path());
    git_repository(dir.path());
    for (_, n) in numbers().filter(|(c, _)| **c == NOT_UPDATED) {
        for n in [n, n + 2] {
            append(dir.path(), &added_path("requirements", n));
        }
    }

    let v = check_with(dir.path(), WITH_BASE, 0);

    let expected: Vec<_> = numbers()
        .flat_map(|(contract, n)| [n, n + 2].map(|n| (*contract, review_name(contract, n))))
        .collect();
    let expected = expected
        .iter()
        .map(|(c, label)| (*c, label.as_str(), "success"));
    assert_eq!(found(&v), expected.collect::<Vec<_>>());
    let upstream = json!({
        "id": id("UC", 111),
        "relation": "derives_from",
        "at": "2026-12-02T00:00:00+09:00",
    });
    assert_eq!(items(&v)[0]["info"]["upstreams"], json!([upstream]));
}

#[test]
fn items_with_unreadable_timestamps_are_left_out_of_review_obligations() {
    let verified_at = "verified:\n  - {by: \"human:a\", at: \"x\"}\n";
    let at = format!("  at: \"{AT}\"\n");
    let (missing, unreadable_at) = (format!("status: stable\n{GENERATED}"), "  at: \"x\"\n");
    let add_to = |lines: &str| {
        (
            "status: stable\n".to_string(),
            format!("status: stable\n{lines}"),
        )
    };
    // 契約、読めない値を持たせる item、書き換え、その値が反する構造の契約。
    for (contract, prefix, n, (from, to), structural) in [
        (
            "stale_item",
            "REQ",
            22,
            add_to("verified: x\n"),
            "okf_constraint_violation",
        ),
        // 上流の端の item。下流の番号 22 の item も再確認待ちに出ない。
        (
            "stale_item",
            "UC",
            23,
            add_to("stale_after: x\n"),
            "invalid_okf_key",
        ),
        (
            NOT_UPDATED,
            "REQ",
            22,
            add_to(verified_at),
            "invalid_okf_key",
        ),
        (
            "unverified_high_risk",
            "RISK",
            22,
            add_to("stale_after: x\n"),
            "invalid_okf_key",
        ),
        (
            "unverified_validation",
            "UC",
            22,
            (missing, "status: draft\n".to_string()),
            "okf_constraint_violation",
        ),
        (
            "expired_item",
            "REQ",
            22,
            (at, unreadable_at.to_string()),
            "invalid_okf_key",
        ),
        (
            "stale_after_beyond_interval",
            "REQ",
            22,
            add_to(verified_at),
            "invalid_okf_key",
        ),
    ] {
        let (dir, [_, path]) = repository_breaking_review(contract, [20, 22]);
        let both = [20, 22].map(|n| review_name(contract, n));
        let v = check_with(dir.path(), WITH_BASE, 0);
        let expected = both.each_ref().map(|l| (contract, l.as_str(), "success"));
        assert_eq!(found(&v), expected);
        let path = if n == 22 {
            path
        } else {
            added_path("use-cases", n)
        };
        replace(dir.path(), &path, &from, &to);

        let v = check_with(dir.path(), WITH_BASE, 1);

        let label = name(prefix, n);
        let expected = [(structural, label.as_str(), "failed"), expected[0]];
        assert_eq!(found(&v), expected, "{contract} {prefix}");
    }
}

/// 対の JSON を持つ条件の item があるリポジトリ。
fn repository_with_design(design: &str) -> TempDir {
    let dir = fixture("check");
    add_technique(dir.path(), "decision_table");
    fs::write(dir.path().join(TC_DESIGN), design).unwrap();
    git_repository(dir.path());
    dir
}

#[test]
fn items_changed_since_the_base_without_a_new_generated_at_are_reported() {
    let changed_design = DECISION_TABLE.replace("\"a\"", "\"b\"");
    let renamed = "docs/requirements/renamed.md";
    type Change<'a> = &'a dyn Fn(&Path);
    let cases: [(&str, Change, &[&str]); 8] = [
        ("nothing", &|_| {}, &[]),
        ("body", &|dir| append(dir, EXEMPT), &["免除の要件"]),
        (
            "paired JSON",
            &|dir| fs::write(dir.join(TC_DESIGN), &changed_design).unwrap(),
            &["条件"],
        ),
        (
            "body and generated.at",
            &|dir| {
                append(dir, EXEMPT);
                replace(dir, EXEMPT, AT, "2026-12-02T00:00:00+09:00");
            },
            &[],
        ),
        (
            "excluded line and frontmatter",
            &|dir| {
                replace(dir, EXEMPT, "# 免除の要件", "# 別の題");
                add_lines(dir, EXEMPT, "description: x\n");
            },
            &[],
        ),
        (
            "renamed",
            &|dir| {
                append(dir, EXEMPT);
                fs::rename(dir.join(EXEMPT), dir.join(renamed)).unwrap();
            },
            &["免除の要件"],
        ),
        (
            "added",
            &|dir| {
                add(dir, "REQ", 20, &exempt_requirement());
            },
            &[],
        ),
        (
            "removed",
            &|dir| fs::remove_file(dir.join(EXEMPT)).unwrap(),
            &[],
        ),
    ];
    for (case, change, labels) in cases {
        let dir = repository_with_design(DECISION_TABLE);
        change(dir.path());
        index(dir.path());

        let v = check_with(dir.path(), WITH_BASE, 0);

        let expected = labels.iter().map(|label| (NOT_UPDATED, *label, "success"));
        assert_eq!(found(&v), expected.collect::<Vec<_>>(), "{case}");
        assert_eq!(*info(&v), Value::Null, "{case}");
    }
}

#[test]
fn unreadable_paired_json_in_the_working_tree_is_only_a_structural_violation() {
    let write_broken = |dir: &Path| fs::write(dir.join(TC_DESIGN), "{").unwrap();
    let changed = repository_with_design(DECISION_TABLE);
    append(changed.path(), TC);
    write_broken(changed.path());

    let renamed = repository_with_design(DECISION_TABLE);
    append(renamed.path(), TC);
    write_broken(renamed.path());
    for (from, to) in [(TC, "renamed.md"), (TC_DESIGN, "renamed.test-design.json")] {
        let to = Path::new(from).with_file_name(to);
        fs::rename(renamed.path().join(from), renamed.path().join(to)).unwrap();
    }

    let added = fixture("check");
    git_repository(added.path());
    append(added.path(), TC);
    write_broken(added.path());

    for dir in [changed, renamed, added] {
        append(dir.path(), EXEMPT);
        index(dir.path());

        let v = check_with(dir.path(), WITH_BASE, 1);

        assert_eq!(
            found(&v),
            [
                ("inconsistent_test_design_json", "条件", "failed"),
                (NOT_UPDATED, "免除の要件", "success"),
            ]
        );
        assert_eq!(*info(&v), Value::Null);
    }
}

/// 基準のリビジョンと比べられずに exit code 2 で終わることを確かめ、誤り 1 つのコードと文を返す。
fn base_error(dir: &Path, args: &[&str]) -> (String, String) {
    let v = check_with(dir, args, 2);
    assert_eq!(v["results"], json!([]), "{v}");
    let config = absolute(dir, "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}), "{v}");
    let errors = v["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{v}");
    let text = |key: &str| errors[0][key].as_str().unwrap().to_string();
    (text("code"), text("message"))
}

#[test]
fn unreadable_base_side_exits_two_even_when_the_contract_is_reported() {
    let write =
        |content: &'static str| move |dir: &Path| fs::write(dir.join(TC_DESIGN), content).unwrap();
    let (broken, still_broken, fixed) = (write("{"), write("["), write(DECISION_TABLE));
    let status = ("status: stable", "status: [");
    let json_message = format!("{TC_DESIGN} at the merge base is not JSON: ");
    let duplicate = format!(
        "{} is in more than one file at the merge base: {EXEMPT}, notes/copy.md",
        id("REQ", 4)
    );
    // 基準のコミットの前にすること、後にすること、誤りの文の先頭。
    type Step<'a> = &'a dyn Fn(&Path);
    let cases: [(Step, Step, &str); 5] = [
        (&broken, &fixed, &json_message),
        (&broken, &still_broken, &json_message),
        (
            &|dir| replace(dir, EXEMPT, status.0, status.1),
            &|dir| replace(dir, EXEMPT, status.1, status.0),
            "cannot read docs/requirements/exempt.md at the merge base: ",
        ),
        (
            &|dir| replace(dir, EXEMPT, GENERATED, ""),
            &|dir| {
                add_lines(dir, EXEMPT, GENERATED);
                append(dir, EXEMPT);
            },
            "docs/requirements/exempt.md at the merge base has no generated",
        ),
        (
            &|dir| {
                fs::create_dir(dir.join("notes")).unwrap();
                fs::copy(dir.join(EXEMPT), dir.join("notes/copy.md")).unwrap();
            },
            &|dir| {
                let renamed = dir.join("docs/requirements/renamed.md");
                fs::rename(dir.join(EXEMPT), renamed).unwrap();
            },
            &duplicate,
        ),
    ];
    for (before, after, start) in cases {
        let dir = fixture("check");
        add_technique(dir.path(), "decision_table");
        fs::write(dir.path().join(TC_DESIGN), DECISION_TABLE).unwrap();
        set_strengths(dir.path(), &[(NOT_UPDATED, "report")]);
        before(dir.path());
        git_repository(dir.path());
        after(dir.path());

        let (code, message) = base_error(dir.path(), WITH_BASE);

        assert_eq!(code, "E_INPUT", "{message}");
        assert!(message.starts_with(start), "{message}");
    }
}

#[test]
fn base_revision_is_resolved_on_complete_and_partial_graphs() {
    for (path, from, to) in [
        (RISK, "# リスク", "# リスク"),
        (RISK, "level: low\n", ""),
        (SOL, STALE_AFTER, "\"\""),
    ] {
        let dir = fixture("check");
        replace(dir.path(), path, from, to);
        let (code, message) = base_error(dir.path(), WITH_BASE);
        assert_eq!(code, "E_IO", "{message}");
        let start = "git rev-parse failed: not a git repository";
        assert!(message.starts_with(start), "{message}");

        git_repository(dir.path());
        git(dir.path(), &["checkout", "-q", "--orphan", "other"]);
        git(dir.path(), &["commit", "-q", "-m", "other"]);
        for (revision, message) in [
            (
                "nosuch",
                "cannot resolve the base revision `nosuch` to a commit",
            ),
            (
                "main",
                "the base revision `main` has no merge base with HEAD",
            ),
        ] {
            let error = base_error(dir.path(), &["--base", revision]);
            assert_eq!(error, ("E_NOTFOUND".to_string(), message.to_string()));
        }
    }
}

#[test]
fn base_given_twice_is_an_argument_error() {
    let dir = fixture("check");
    git_repository(dir.path());
    for second in ["HEAD", "main"] {
        let args = ["check", "--base", "HEAD", "--base", second];
        let text = mitodoke(dir.path(), &args);
        let json = mitodoke(dir.path(), &[&["--json"], &args[..]].concat());

        assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
        assert_eq!(text.stderr, "error: --base is given more than once\n");
        assert_eq!(json.code, Some(2), "{json:?}");
        let v = envelope(&json);
        assert_eq!(v["results"], json!([]));
        let error = json!({
            "code": "E_INPUT",
            "message": "--base is given more than once",
            "detail": {"argument": "--base"},
        });
        assert_eq!(v["errors"], json!([error]));
    }
}

#[test]
fn timestamps_of_review_obligations_are_compared_as_instants() {
    // 上流の時刻と、下流の generated.at か verified の時刻。文字列の順と時刻の順が逆になる組を含む。
    let verified = ["2026-12-02T09:00:00+09:00", "2026-12-02T03:00:00Z"];
    for (upstream, generated, verified, stale) in [
        (
            "2026-12-02T09:00:01+09:00",
            "2026-12-02T09:00:00+09:00",
            None,
            true,
        ),
        (
            "2026-12-02T01:00:00Z",
            "2026-12-02T09:00:00+09:00",
            None,
            true,
        ),
        (
            "2026-12-02T09:00:00+09:00",
            "2026-12-02T01:00:00Z",
            None,
            false,
        ),
        (
            "2026-12-02T09:00:00+09:00",
            "2026-12-02T00:00:00Z",
            None,
            false,
        ),
        ("2026-12-02T10:00:00+09:00", AT, Some(verified), false),
        ("2026-12-02T12:00:01+09:00", AT, Some(verified), true),
    ] {
        let (dir, [path]) = repository_breaking_review("stale_item", [20]);
        let use_case = added_path("use-cases", 21);
        replace(dir.path(), &use_case, "2026-12-02T00:00:00+09:00", upstream);
        replace(dir.path(), &path, AT, generated);
        if let Some(times) = verified {
            let entries = times.map(|at| format!("  - {{by: \"human:a\", at: \"{at}\"}}\n"));
            let lines = format!("verified:\n{}", entries.concat());
            add_lines(dir.path(), &path, &lines);
        }

        let v = check(dir.path(), 0);

        let label = review_name("stale_item", 20);
        let expected = stale.then_some(("stale_item", label.as_str(), "success"));
        let expected: Vec<_> = expected.into_iter().collect();
        assert_eq!(found(&v), expected, "{upstream} {generated} {verified:?}");
    }

    // 基準の側の時刻は 2026-12-01T00:00:00+09:00 である。
    for (at, listed) in [
        ("2026-11-30T15:00:00Z", true),
        ("2026-11-30T15:00:01Z", false),
        ("2026-12-01T00:00:01+09:00", false),
        ("2026-12-01T00:00:00Z", false),
    ] {
        let (dir, [path]) = repository_breaking_review(NOT_UPDATED, [20]);
        replace(dir.path(), &path, AT, at);

        let v = check_with(dir.path(), WITH_BASE, 0);

        let label = review_name(NOT_UPDATED, 20);
        let expected = listed.then_some((NOT_UPDATED, label.as_str(), "success"));
        let expected: Vec<_> = expected.into_iter().collect();
        assert_eq!(found(&v), expected, "{at}");
    }
}
