//! サブコマンド `fresh` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::time::{Instant, SystemTime};

use common::{CountingGit, Run, fixture, git, git_repository, mitodoke, mitodoke_env};
use serde_json::{Value, json};
use tempfile::TempDir;

/// fixture のすべての item の `generated.at` と、それより新しい時刻。
const OLD: &str = "2026-01-01T09:00:00+09:00";
const NEW: &str = "2026-02-01T09:00:00+09:00";

const UC: &str = "docs/use-cases/uc.md";
const SOL: &str = "docs/solution/sol.md";
const REQ: &str = "docs/requirements/req.md";
const SPEC: &str = "docs/specs/spec.md";
const QA: &str = "docs/quality/qa.md";
const TP: &str = "docs/test-plan/tp.md";
const DSG: &str = "docs/design/dsg.md";
const RISK: &str = "docs/risks/risk.md";
const TC: &str = "docs/test/general/tc.md";

fn id(prefix: &str, n: u32) -> String {
    format!("{prefix}-00000000-0000-4000-8000-{n:012}")
}

/// frontmatter の relation 1 つ。
fn relation(name: &str, prefix: &str, n: u32) -> String {
    format!("{name}:\n  - \"{}\"\n", id(prefix, n))
}

/// `generated.at` が渡した時刻の item を加え、相対パスを返す。
/// ファイル名は番号の大きいものほど前に並ぶ名前にして、ID の順と食い違わせる。
fn add(dir: &Path, prefix: &str, n: u32, at: &str, lines: &str) -> String {
    let (location, type_id) = match prefix {
        "ADR" => ("adr", "adr"),
        "DSG" => ("design", "design"),
        "REQ" => ("requirements", "requirement"),
        "RISK" => ("risks", "risk"),
        "SOL" => ("solution", "solution"),
        "SPEC" => ("specs", "spec"),
        "TC" => ("test/general", "test_condition"),
        "UC" => ("use-cases", "use_case"),
        _ => panic!("no location for {prefix}"),
    };
    let path = format!("docs/{location}/{:03}.md", 999 - n);
    let content = format!(
        "---\nid: \"{}\"\ntype: {type_id}\nname: \"追加 {prefix} {n}\"\nstatus: stable\n{lines}generated:\n  by: \"claude-code/x\"\n  at: \"{at}\"\n---\n",
        id(prefix, n),
    );
    let file = dir.join(&path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, content).unwrap();
    path
}

/// use_case につながる requirement を加える。
fn add_requirement(dir: &Path, n: u32, at: &str) -> String {
    add(dir, "REQ", n, at, &relation("derives_from", "UC", 2))
}

fn replace(dir: &Path, path: &str, from: &str, to: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    assert!(content.contains(from), "{path} does not contain {from}");
    fs::write(dir.join(path), content.replace(from, to)).unwrap();
}

/// frontmatter の status の後ろに行を足す。
fn add_lines(dir: &Path, path: &str, lines: &str) {
    let to = format!("status: stable\n{lines}");
    replace(dir, path, "status: stable\n", &to);
}

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// `fresh --json` を実行し、exit code を確かめてエンベロープを返す。
fn fresh(dir: &TempDir, code: i32) -> Value {
    fresh_with(dir.path(), &[], code)
}

/// `fresh` に引数を足して実行する。
fn fresh_with(dir: &Path, args: &[&str], code: i32) -> Value {
    let run = mitodoke(dir, &[&["--json", "fresh"], args].concat());
    assert_eq!(run.code, Some(code), "{run:?}");
    assert!(run.stderr.is_empty(), "{run:?}");
    envelope(&run)
}

fn items(v: &Value) -> &Vec<Value> {
    v["results"][0]["result"]["items"].as_array().unwrap()
}

/// 再確認待ちの item の name と、添えた上流の ID・relation・時刻。
type Stale = (String, Vec<(String, String, String)>);

/// 結果のすべての item を返す。どれも `stale_item` であることを確かめる。
fn stale(v: &Value) -> Vec<Stale> {
    let text = |v: &Value| v.as_str().unwrap().to_string();
    items(v)
        .iter()
        .map(|item| {
            assert_eq!(item["kind"], "stale_item", "{item}");
            let upstreams = item["info"]["upstreams"].as_array().unwrap();
            let upstream = |u: &Value| (text(&u["id"]), text(&u["relation"]), text(&u["at"]));
            (
                text(&item["label"]),
                upstreams.iter().map(upstream).collect(),
            )
        })
        .collect()
}

fn labels(v: &Value) -> Vec<String> {
    stale(v).into_iter().map(|(label, _)| label).collect()
}

/// 実行した mitodoke が名指す絶対パス。作業ディレクトリのシンボリックリンクは解決された形になる。
fn absolute(dir: &Path, name: &str) -> String {
    format!("{}/{name}", canonical(dir))
}

fn canonical(dir: &Path) -> String {
    dir.canonicalize().unwrap().display().to_string()
}

/// exit code 2 の結果が、結果を持たず、読んだ設定ファイルを記録することを確かめ、`errors[]` を返す。
/// text の診断が同じ誤りを 1 行ずつ標準エラーに出すことと、ファイルを書かないことも確かめる。
fn errors(dir: &TempDir) -> Vec<Value> {
    errors_with(dir, &[])
}

/// `fresh` に引数を足して `errors` と同じことを確かめる。
fn errors_with(dir: &TempDir, args: &[&str]) -> Vec<Value> {
    let before = snapshot(dir.path());
    let v = fresh_with(dir.path(), args, 2);
    assert_eq!(v["command"], "fresh", "{v}");
    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], true, "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}), "{v}");
    let errors = v["errors"].as_array().unwrap().clone();
    let text = mitodoke(dir.path(), &[&["fresh"], args].concat());
    let expected: String = errors
        .iter()
        .map(|e| format!("error: {}\n", e["message"].as_str().unwrap()))
        .collect();
    assert_eq!(
        (text.code, text.stdout.as_str(), text.stderr),
        (Some(2), "", expected)
    );
    assert_eq!(snapshot(dir.path()), before);
    errors
}

/// 読めない時刻の誤り 1 つ。
fn stamp_error(dir: &TempDir, id: &str, file: &str, reason: &str) -> Value {
    let path = absolute(dir.path(), file);
    json!({
        "code": "E_INPUT",
        "message": format!("{id} ({path}): {reason}"),
        "detail": {"path": path},
    })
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
fn graph_without_newer_upstream_exits_zero() {
    let dir = fixture("fresh");
    let before = snapshot(dir.path());

    let v = fresh(&dir, 0);

    assert_eq!(v["command"], "fresh");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["status"], "success");
    assert!(v.get("errors").is_none(), "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    let result = &v["results"][0]["result"];
    assert!(result.get("changes").is_none(), "{v}");
    assert_eq!(items(&v), &[] as &[Value]);
    assert_eq!(
        result["info"],
        json!({"generated_update_check_skipped": true})
    );
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn stale_item_is_failed_item_with_its_upstreams() {
    let dir = fixture("fresh");
    replace(dir.path(), RISK, OLD, NEW);
    let before = snapshot(dir.path());

    let v = fresh(&dir, 1);

    assert_eq!(v["status"], "error");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    let result = &v["results"][0]["result"];
    assert!(result.get("changes").is_none(), "{v}");
    assert_eq!(
        result["info"],
        json!({"generated_update_check_skipped": true})
    );
    assert_eq!(items(&v).len(), 1, "{v}");
    let item = &items(&v)[0];
    assert_eq!(item["kind"], "stale_item");
    assert_eq!(item["label"], "条件");
    assert_eq!(item["status"], "failed");
    assert_eq!(
        item["error"],
        json!({
            "code": "E_MITODOKE_STALE_ITEM",
            "message": "has upstream items with a newer generated.at",
        })
    );
    assert!(item.get("warnings").is_none(), "{v}");
    let upstream = json!({"id": id("RISK", 6), "relation": "mitigates", "at": NEW});
    assert_eq!(item["info"], json!({"file": TC, "upstreams": [upstream]}));
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn direct_edges_of_propagating_relations_are_followed() {
    for (path, upstream, expected) in [
        (
            SOL,
            id("SOL", 1),
            &[
                ("計画", "derives_from"),
                ("規範", "derives_from"),
                ("要求", "refines"),
            ][..],
        ),
        (
            UC,
            id("UC", 2),
            &[("要件", "derives_from"), ("仕様", "derives_from")],
        ),
        (
            REQ,
            id("REQ", 3),
            &[("設計", "satisfies"), ("リスク", "threatens")],
        ),
        (RISK, id("RISK", 6), &[("条件", "mitigates")]),
        (TC, id("TC", 7), &[("ケース", "covers")]),
        (TP, id("TP", 9), &[("ケース", "follows")]),
        (QA, id("QA", 10), &[("仕組み", "satisfies")]),
        (SPEC, id("SPEC", 13), &[("要件", "adopts")]),
        (DSG, id("DSG", 5), &[]),
    ] {
        let dir = fixture("fresh");
        replace(dir.path(), path, OLD, NEW);

        let v = fresh(&dir, i32::from(!expected.is_empty()));

        let mut got = stale(&v);
        got.sort();
        let mut expected: Vec<Stale> = expected
            .iter()
            .map(|(label, relation)| {
                let at = NEW.to_string();
                let edge = (upstream.clone(), relation.to_string(), at);
                (label.to_string(), vec![edge])
            })
            .collect();
        expected.sort();
        assert_eq!(got, expected, "{path}");
    }
}

#[test]
fn other_relations_are_not_followed() {
    let dir = fixture("fresh");
    let dir_path = dir.path();
    add_requirement(dir_path, 20, NEW);
    let justifies = relation("justifies", "REQ", 20);
    add(dir_path, "ADR", 21, NEW, &justifies);
    add(
        dir_path,
        "SPEC",
        22,
        NEW,
        &relation("derives_from", "UC", 2),
    );
    for (n, prefix, lines) in [
        (30, "ADR", String::new()),
        (31, "ADR", relation("supersedes", "ADR", 21)),
        (32, "ADR", relation("references", "ADR", 21)),
        (33, "REQ", relation("depends_on", "REQ", 20)),
        (34, "REQ", relation("traces", "SPEC", 22)),
    ] {
        // 接続漏れにしないための、上流の item への辺。
        let parent = match prefix {
            "REQ" => &relation("derives_from", "UC", 2),
            _ => &justifies,
        };
        add(dir_path, prefix, n, OLD, &(lines + parent));
    }

    assert_eq!(labels(&fresh(&dir, 0)), [""; 0]);
}

#[test]
fn edge_written_from_the_upstream_side_is_the_same_edge() {
    let dir = fixture("fresh");
    let inverse = relation("is_satisfied_by", "DSG", 21);
    let parent = relation("derives_from", "UC", 2);
    add(dir.path(), "REQ", 20, NEW, &(parent + &inverse));
    add(dir.path(), "DSG", 21, OLD, &relation("satisfies", "REQ", 3));

    let v = fresh(&dir, 1);

    let edge = (id("REQ", 20), "satisfies".to_string(), NEW.to_string());
    assert_eq!(stale(&v), [("追加 DSG 21".to_string(), vec![edge])]);
}

/// 渡した時刻の `verified` の entry。actor はどれも `by` にする。
fn verified(by: &str, times: &[&str]) -> String {
    let entries: String = times.iter().map(|at| verification(by, at)).collect();
    format!("verified:\n{entries}")
}

/// `verified` の要素 1 つ。
fn verification(by: &str, at: &str) -> String {
    format!("  - by: \"{by}\"\n    at: \"{at}\"\n")
}

#[test]
fn upstream_is_compared_with_the_reference_time() {
    // 下流の generated.at は 10 日。最も新しい確認は先頭にも末尾にも置かない。
    let days = |ns: &[u32]| ns.iter().map(|n| day(*n)).collect::<Vec<_>>();
    for by in ["human:alice", "claude-code/x"] {
        for (verified_days, upstream, expected) in [
            (&[][..], day(11), 1),
            (&[5], day(11), 1),
            (&[], day(10), 0),
            (&[], day(9), 0),
            (&[5], day(9), 0),
            (&[], "2026-01-10T00:00:00Z".to_string(), 0),
            (&[12, 16, 14], day(17), 1),
            (&[12, 16, 14], day(15), 0),
            (&[12, 16, 14], day(16), 0),
            (&[10], day(10), 0),
            (&[10], day(11), 1),
        ] {
            let dir = fixture("fresh");
            add_requirement(dir.path(), 20, &upstream);
            let times = days(verified_days);
            let times: Vec<_> = times.iter().map(String::as_str).collect();
            let mut lines = relation("satisfies", "REQ", 20);
            if !times.is_empty() {
                lines += &verified(by, &times);
            }
            add(dir.path(), "DSG", 21, &day(10), &lines);

            let v = fresh(&dir, expected);

            let expected: &[&str] = if expected == 1 {
                &["追加 DSG 21"]
            } else {
                &[]
            };
            assert_eq!(labels(&v), expected, "{by} {verified_days:?} {upstream}");
        }
    }
}

#[test]
fn deprecated_ends_are_left_out_and_draft_ends_count() {
    for (path, status, expected) in [
        (RISK, "deprecated", 0),
        (TC, "deprecated", 0),
        (RISK, "draft", 1),
        (TC, "draft", 1),
    ] {
        let dir = fixture("fresh");
        replace(dir.path(), RISK, OLD, NEW);
        let status = format!("status: {status}");
        replace(dir.path(), path, "status: stable", &status);

        let v = fresh(&dir, expected);

        let expected: &[&str] = if expected == 1 { &["条件"] } else { &[] };
        assert_eq!(labels(&v), expected, "{path} {status}");
    }
}

/// 3 つの再確認待ちの item を持つグラフ。frontmatter に書く順とファイル名の順を、並べる順と食い違わせる。
fn graph_with_stale_items() -> TempDir {
    let dir = fixture("fresh");
    replace(dir.path(), SOL, OLD, "2025-12-01T09:00:00+09:00");
    // 20 と 21 が新しく、22 は基準時刻と同じ時刻、23 は古い。
    for (n, at) in [
        (20, "2026-02-03T00:00:00.5-03:30"),
        (21, "2026-02-02T00:00:00Z"),
        (22, "2026-01-01T00:00:00Z"),
        (23, "2026-01-01T08:59:59+09:00"),
    ] {
        let lines = relation("refines", "SOL", 1) + &verified("human:alice", &[at]);
        add(dir.path(), "UC", n, at, &lines);
    }
    let edges = |name: &str, targets: &[u32]| {
        let targets = targets
            .iter()
            .map(|n| format!("  - \"{}\"\n", id("UC", *n)));
        format!("{name}:\n{}", targets.collect::<String>())
    };
    let both = edges("derives_from", &[23, 21, 22, 20]) + &edges("adopts", &[22, 21]);
    add(dir.path(), "SPEC", 30, OLD, &both);
    add(dir.path(), "REQ", 31, OLD, &edges("derives_from", &[21]));
    add(dir.path(), "SPEC", 32, OLD, &edges("adopts", &[20]));
    dir
}

#[test]
fn items_and_upstreams_are_ordered_and_upstream_times_are_kept_as_written() {
    let v = fresh(&graph_with_stale_items(), 1);

    let uc_20 = |relation: &str| {
        let at = "2026-02-03T00:00:00.5-03:30".to_string();
        (id("UC", 20), relation.to_string(), at)
    };
    let uc_21 = |relation: &str| {
        let at = "2026-02-02T00:00:00Z".to_string();
        (id("UC", 21), relation.to_string(), at)
    };
    assert_eq!(
        stale(&v),
        [
            ("追加 REQ 31".to_string(), vec![uc_21("derives_from")]),
            (
                "追加 SPEC 30".to_string(),
                vec![
                    uc_20("derives_from"),
                    uc_21("adopts"),
                    uc_21("derives_from")
                ]
            ),
            ("追加 SPEC 32".to_string(), vec![uc_20("adopts")]),
        ]
    );
}

#[test]
fn text_shows_upstreams_under_each_item_and_skipped_check_last() {
    let complete = mitodoke(fixture("fresh").path(), &["fresh"]);
    let run = mitodoke(graph_with_stale_items().path(), &["fresh"]);

    assert_eq!((complete.code, complete.stderr.as_str()), (Some(0), ""));
    assert_eq!(
        complete.stdout,
        "No findings.\ngenerated_update_check_skipped: true\n"
    );
    assert_eq!((run.code, run.stderr.as_str()), (Some(1), ""), "{run:?}");
    let [req, spec_30, spec_32] = [("REQ", 31), ("SPEC", 30), ("SPEC", 32)].map(|(p, n)| id(p, n));
    let [uc_20, uc_21] = [20, 21].map(|n| id("UC", n));
    let finding = "E_MITODOKE_STALE_ITEM\thas upstream items with a newer generated.at";
    let expected = format!(
        "## stale_item\n\
         {req}\t追加 REQ 31\tdocs/requirements/968.md\t{finding}\n\
         \t{uc_21}\tderives_from\t2026-02-02T00:00:00Z\n\
         {spec_30}\t追加 SPEC 30\tdocs/specs/969.md\t{finding}\n\
         \t{uc_20}\tderives_from\t2026-02-03T00:00:00.5-03:30\n\
         \t{uc_21}\tadopts\t2026-02-02T00:00:00Z\n\
         \t{uc_21}\tderives_from\t2026-02-02T00:00:00Z\n\
         {spec_32}\t追加 SPEC 32\tdocs/specs/967.md\t{finding}\n\
         \t{uc_20}\tadopts\t2026-02-03T00:00:00.5-03:30\n\
         generated_update_check_skipped: true\n"
    );
    assert_eq!(run.stdout, expected);
}

/// 1 月の `n` 日の時刻。
fn day(n: u32) -> String {
    format!("2026-01-{n:02}T09:00:00+09:00")
}

/// actor と 1 月の日の組の `verified` の entry。組が無ければ空にする。
fn verified_on(entries: &[(&str, u32)]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let entries = entries.iter().map(|(by, n)| verification(by, &day(*n)));
    format!("verified:\n{}", entries.collect::<String>())
}

fn stale_after(at: &str) -> String {
    format!("stale_after: \"{at}\"\n")
}

/// 渡した level の risk の行。
fn risk(level: &str) -> String {
    let edge = relation("threatens", "REQ", 3);
    format!(
        "section: general\nlikelihood: {level}\nimpact: {level}\nlevel: {level}\nquality_characteristic: reliability\n{edge}"
    )
}

/// 型ごとの `stale_after` の間隔を設定に足す。
fn set_intervals(dir: &Path, intervals: &str) {
    let path = dir.join("mitodoke.yaml");
    let config = fs::read_to_string(&path).unwrap();
    fs::write(path, format!("{config}stale_after_days: {intervals}\n")).unwrap();
}

/// 結果の item の `kind` と `label` の組。
fn found(v: &Value) -> Vec<(&str, &str)> {
    items(v)
        .iter()
        .map(|i| (i["kind"].as_str().unwrap(), i["label"].as_str().unwrap()))
        .collect()
}

/// 結果の item の `kind`。どれも同じ `label` の item であることを確かめる。
fn kinds<'a>(v: &'a Value, label: &str) -> Vec<&'a str> {
    let found = found(v).into_iter().map(|(kind, found)| {
        assert_eq!(found, label, "{v}");
        kind
    });
    found.collect()
}

const PAST: &str = "2000-01-01T00:00:00+09:00";
const FUTURE: &str = "2099-01-01T00:00:00+09:00";

#[test]
fn human_verification_is_counted_by_actor_and_time() {
    let derives = relation("derives_from", "UC", 2);
    let refines = relation("refines", "SOL", 1);
    for (prefix, lines, status, contract) in [
        ("RISK", risk("high"), "stable", Some("unverified_high_risk")),
        (
            "SOL",
            stale_after(FUTURE),
            "stable",
            Some("unverified_validation"),
        ),
        (
            "UC",
            refines.clone(),
            "stable",
            Some("unverified_validation"),
        ),
        ("RISK", risk("medium"), "stable", None),
        ("RISK", risk("low"), "stable", None),
        ("REQ", derives, "stable", None),
        ("RISK", risk("high"), "deprecated", None),
        ("UC", refines, "deprecated", None),
    ] {
        // generated.at は 10 日。
        for (entries, counted) in [
            (&[][..], false),
            (&[("human:alice", 9)], false),
            (&[("claude-code/x", 12)], false),
            (&[("human:alice", 9), ("claude-code/x", 12)], false),
            (&[("human:alice", 10)], true),
            (&[("human:alice", 12), ("claude-code/x", 14)], true),
        ] {
            let dir = fixture("fresh");
            let lines = format!("{lines}{}", verified_on(entries));
            let path = add(dir.path(), prefix, 20, &day(10), &lines);
            let status_line = format!("status: {status}");
            replace(dir.path(), &path, "status: stable", &status_line);
            let expected: Vec<_> = contract.filter(|_| !counted).into_iter().collect();

            let v = fresh(&dir, i32::from(!expected.is_empty()));

            let label = format!("追加 {prefix} 20");
            assert_eq!(kinds(&v, &label), expected, "{lines} {status}");
        }
    }
}

#[test]
fn expiry_is_reported_for_any_type_and_overrun_only_for_types_with_interval() {
    const EXPIRED: &str = "expired_item";
    const BEYOND: &str = "stale_after_beyond_interval";
    let design = relation("satisfies", "REQ", 3);
    let requirement = relation("derives_from", "UC", 2);
    for (prefix, edge, at, expected) in [
        // spec は間隔を持たず、design の間隔は 5 日、requirement の間隔は 100 年を超える。
        ("SPEC", &requirement, Some(PAST), &[EXPIRED][..]),
        ("SPEC", &requirement, Some(FUTURE), &[]),
        (
            "DSG",
            &design,
            Some("2026-01-20T09:00:00+09:00"),
            &[EXPIRED, BEYOND],
        ),
        ("DSG", &design, Some(PAST), &[EXPIRED]),
        ("DSG", &design, Some(FUTURE), &[BEYOND]),
        ("REQ", &requirement, Some(FUTURE), &[]),
        ("DSG", &design, None, &[]),
    ] {
        let dir = fixture("fresh");
        set_intervals(dir.path(), "{design: 5, requirement: 40000}");
        let lines = edge.clone() + &at.map(stale_after).unwrap_or_default();
        add(dir.path(), prefix, 20, &day(10), &lines);

        let v = fresh(&dir, i32::from(!expected.is_empty()));

        let label = format!("追加 {prefix} 20");
        assert_eq!(kinds(&v, &label), expected, "{prefix} {at:?}");
    }
}

#[test]
fn interval_starts_at_the_latest_counted_verification_or_generated() {
    // generated.at は 10 日、間隔は 5 日。数えない要素や最新でない要素を起点にすると、結果が逆になる日を選ぶ。
    for (entries, until, beyond) in [
        (&[][..], 15, false),
        (&[], 16, true),
        (&[("human:alice", 5)], 12, false),
        (&[("human:alice", 12), ("claude-code/x", 20)], 20, true),
        (
            &[("human:alice", 12), ("human:bob", 18), ("human:alice", 14)],
            21,
            false,
        ),
        (
            &[("human:alice", 12), ("human:bob", 18), ("human:alice", 14)],
            24,
            true,
        ),
    ] {
        let dir = fixture("fresh");
        set_intervals(dir.path(), "{design: 5}");
        let lines = [
            relation("satisfies", "REQ", 3),
            stale_after(&day(until)),
            verified_on(entries),
        ];
        add(dir.path(), "DSG", 20, &day(10), &lines.concat());

        let v = fresh(&dir, 1);

        let mut expected = vec!["expired_item"];
        if beyond {
            expected.push("stale_after_beyond_interval");
        }
        assert_eq!(kinds(&v, "追加 DSG 20"), expected, "{entries:?} {until}");
    }
}

#[test]
fn obligations_of_one_item_count_only_active_items() {
    let design = |at| relation("satisfies", "REQ", 3) + &stale_after(at);
    for (contract, prefix, lines) in [
        ("unverified_high_risk", "RISK", risk("high")),
        ("unverified_validation", "SOL", stale_after(FUTURE)),
        ("unverified_validation", "UC", relation("refines", "SOL", 1)),
        ("expired_item", "DSG", design(PAST)),
        ("stale_after_beyond_interval", "DSG", design(FUTURE)),
    ] {
        for (status, code) in [("draft", 1), ("stable", 1), ("deprecated", 0)] {
            let dir = fixture("fresh");
            set_intervals(dir.path(), "{design: 5}");
            let path = add(dir.path(), prefix, 20, OLD, &lines);
            let status_line = format!("status: {status}");
            replace(dir.path(), &path, "status: stable", &status_line);

            let v = fresh(&dir, code);

            let expected = if code == 1 { &[contract][..] } else { &[] };
            let label = format!("追加 {prefix} 20");
            assert_eq!(kinds(&v, &label), expected, "{contract} {status}");
        }
    }
}

/// 基準のリビジョンの要らない 5 つの節に、2 つずつの item が当たるグラフ。
fn graph_with_every_section() -> TempDir {
    let dir = fixture("fresh");
    set_intervals(dir.path(), "{design: 5}");
    add_requirement(dir.path(), 40, NEW);
    let design = relation("satisfies", "REQ", 3) + &stale_after(FUTURE);
    let spec = relation("derives_from", "UC", 2) + &stale_after(PAST);
    for (prefix, first, lines) in [
        ("DSG", 41, relation("satisfies", "REQ", 40)),
        ("RISK", 43, risk("high")),
        ("UC", 45, relation("refines", "SOL", 1)),
        ("SPEC", 47, spec),
        ("DSG", 49, design),
    ] {
        for n in [first, first + 1] {
            add(dir.path(), prefix, n, OLD, &lines);
        }
    }
    dir
}

/// 5 つの節の契約名と指摘の文と、`graph_with_every_section` で当たる item。節の順に並べる。
const SECTIONS: [(&str, &str, &str, [u32; 2]); 5] = [
    (
        "stale_item",
        "has upstream items with a newer generated.at",
        "DSG",
        [41, 42],
    ),
    (
        "unverified_high_risk",
        "is a high risk without a human verification since its generated.at",
        "RISK",
        [43, 44],
    ),
    (
        "unverified_validation",
        "has no human verification since its generated.at",
        "UC",
        [45, 46],
    ),
    (
        "expired_item",
        "has a stale_after earlier than the current time",
        "SPEC",
        [47, 48],
    ),
    (
        "stale_after_beyond_interval",
        "has a stale_after more than 5 days after its generated.at or latest human verification",
        "DSG",
        [49, 50],
    ),
];

#[test]
fn items_are_ordered_by_section_and_id_and_failed_with_their_contract() {
    let dir = graph_with_every_section();
    let before = snapshot(dir.path());

    let v = fresh(&dir, 1);

    assert_eq!(snapshot(dir.path()), before);
    let mut items = items(&v).iter();
    for (contract, message, prefix, numbers) in SECTIONS {
        for n in numbers {
            let item = items.next().unwrap();
            assert_eq!(item["kind"], contract, "{v}");
            assert_eq!(item["label"], format!("追加 {prefix} {n}"), "{v}");
            assert_eq!(item["status"], "failed", "{item}");
            let code = format!("E_MITODOKE_{}", contract.to_uppercase());
            assert_eq!(item["error"], json!({"code": code, "message": message}));
            assert!(item.get("warnings").is_none(), "{item}");
            let file = item["info"]["file"].as_str().unwrap();
            assert!(file.ends_with(&format!("/{}.md", 999 - n)), "{item}");
            let upstreams = item["info"].get("upstreams");
            assert_eq!(upstreams.is_some(), contract == "stale_item", "{item}");
        }
    }
    assert_eq!(items.next(), None);
}

#[test]
fn config_option_resolves_paths_from_config_directory() {
    let dir = fixture("fresh");
    let path = add(dir.path(), "RISK", 20, OLD, &risk("high"));
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    // 作業ディレクトリの設定を読めば誤りになる。
    fs::write(work.join("mitodoke.yaml"), "unknown: 1\n").unwrap();

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "fresh"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["workingDirectory"], canonical(&work));
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(found(&v), [("unverified_high_risk", "追加 RISK 20")]);
    assert_eq!(items(&v)[0]["info"], json!({"file": path}));

    let own = mitodoke(&work, &["--json", "fresh"]);

    assert_eq!(own.code, Some(2), "{own:?}");
    let v = envelope(&own);
    assert_eq!(v["info"]["configFile"], absolute(&work, "mitodoke.yaml"));
}

#[test]
fn missing_config_exits_two_and_parent_is_not_read() {
    let dir = fixture("fresh");
    let empty = tempfile::tempdir().unwrap();
    let sub = dir.path().join("docs");
    for dir in [sub.as_path(), empty.path()] {
        let text = mitodoke(dir, &["fresh"]);
        let json = mitodoke(dir, &["--json", "fresh"]);

        assert_eq!(text.code, Some(2), "{text:?}");
        assert!(text.stdout.is_empty(), "{text:?}");
        let path = absolute(dir, "mitodoke.yaml");
        assert!(text.stderr.contains(&path), "{text:?}");
        assert_eq!(json.code, Some(2), "{json:?}");
        let v = envelope(&json);
        assert_eq!(v["errors"][0]["code"], "E_NOTFOUND");
        assert_eq!(v["results"], json!([]));
        assert!(v.get("info").is_none(), "{v}");
    }
}

#[test]
fn text_output_and_diagnostics_stay_english_under_other_locales() {
    let failed = graph_with_every_section();
    let complete = fixture("fresh");
    let unreadable = fixture("fresh");
    replace(unreadable.path(), DSG, &generated(), "");
    for (dir, args) in [
        (&failed, &["fresh"][..]),
        (&complete, &["fresh"]),
        (&unreadable, &["fresh"]),
        (&complete, &["fresh", "--help"]),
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
        let text = (c.1 + &c.2).replace("追加", "");
        assert!(text.is_ascii(), "{args:?}: {text}");
    }
}

const NOT_TIMESTAMP: &str = "not a timestamp of the form YYYY-MM-DDTHH:MM:SS with an optional fraction and Z, +hh:mm or -hh:mm";

/// `generated` の entry の全体。
fn generated() -> String {
    format!("generated:\n  by: \"claude-code/x\"\n  at: \"{OLD}\"\n")
}

#[test]
fn each_unreadable_stamp_of_active_item_stops_fresh() {
    let not_timestamp = |key: &str| format!("has a {key} that is {NOT_TIMESTAMP}");
    let bad_at = verified("human:alice", &[OLD, "2026-01-01"]);
    for (from, to, reason) in [
        (generated(), "", "has no generated".to_string()),
        (generated(), "generated:\n", "has no generated".to_string()),
        (
            generated(),
            "generated:\n  by: \"claude-code/x\"\n",
            "has no generated.at".to_string(),
        ),
        (
            OLD.to_string(),
            "2026-02-30T00:00:00Z",
            "has a generated.at that is not an existing date and time".to_string(),
        ),
        (
            "status: stable\n".to_string(),
            "status: stable\nverified: \"human:alice\"\n",
            "has a verified that is not a list".to_string(),
        ),
        (
            "status: stable\n".to_string(),
            &format!("status: stable\n{bad_at}"),
            not_timestamp("verified[1].at"),
        ),
        (
            "status: stable\n".to_string(),
            "status: stable\nstale_after: \"2099-01-01\"\n",
            not_timestamp("stale_after"),
        ),
    ] {
        for status in ["stable", "draft"] {
            let dir = fixture("fresh");
            // 再確認待ちの item があっても、結果を出さない。
            replace(dir.path(), RISK, OLD, NEW);
            replace(dir.path(), DSG, &from, to);
            let status_line = format!("status: {status}");
            replace(dir.path(), DSG, "status: stable", &status_line);

            let expected = stamp_error(&dir, &id("DSG", 5), DSG, &reason);
            assert_eq!(errors(&dir), [expected], "{to:?} {status}");
        }
    }
}

#[test]
fn every_unreadable_stamp_is_reported_in_id_order() {
    let dir = fixture("fresh");
    // ファイル名は 21 が前に並ぶ。
    let second = add_requirement(dir.path(), 21, "yesterday");
    let first = add_requirement(dir.path(), 20, OLD);
    let lines = "stale_after: \"tomorrow\"\n".to_string() + &verified("human:alice", &["today"]);
    add_lines(dir.path(), &first, &lines);
    replace(dir.path(), DSG, &generated(), "");

    let not_timestamp = |key: &str| format!("has a {key} that is {NOT_TIMESTAMP}");
    let req_20 = |key| stamp_error(&dir, &id("REQ", 20), &first, &not_timestamp(key));
    let req_21 = |key| stamp_error(&dir, &id("REQ", 21), &second, &not_timestamp(key));
    assert_eq!(
        errors(&dir),
        [
            stamp_error(&dir, &id("DSG", 5), DSG, "has no generated"),
            req_20("verified[0].at"),
            req_20("stale_after"),
            req_21("generated.at"),
        ]
    );
}

#[test]
fn unreadable_stamps_of_deprecated_item_and_null_keys_do_not_stop_fresh() {
    let deprecated = fixture("fresh");
    replace(deprecated.path(), DSG, &generated(), "verified: 1\n");
    replace(deprecated.path(), DSG, "stable", "deprecated");
    let null = fixture("fresh");
    add_lines(null.path(), DSG, "verified: null\nstale_after:\n");
    for dir in [deprecated, null] {
        assert_eq!(labels(&fresh(&dir, 0)), [""; 0]);
    }
}

/// 「sara check」の項目を報告に下げる設定を足す。
fn report_sara_contracts(dir: &Path) {
    let path = dir.join("mitodoke.yaml");
    let strengths = "inspection_strengths:\n  broken_reference: report\n  orphan_item: report\n  invalid_metadata: report\n";
    let config = fs::read_to_string(&path).unwrap() + strengths;
    fs::write(path, config).unwrap();
}

#[test]
fn sara_check_violations_stop_fresh_whatever_their_strength() {
    let stale_after = "\"2099-01-01T00:00:00+09:00\"";
    for reported in [false, true] {
        for contract in ["broken_reference", "orphan_item", "invalid_metadata"] {
            let dir = fixture("fresh");
            if reported {
                report_sara_contracts(dir.path());
            }
            let path = match contract {
                "broken_reference" => {
                    let edge = relation("satisfies", "REQ", 99);
                    add(dir.path(), "DSG", 20, OLD, &edge)
                }
                "orphan_item" => add(dir.path(), "DSG", 20, OLD, ""),
                _ => {
                    replace(dir.path(), SOL, stale_after, "\"\"");
                    SOL.to_string()
                }
            };

            let errors = errors(&dir);

            assert_eq!(errors.len(), 1, "{errors:?}");
            assert_eq!(errors[0]["code"], "E_INPUT");
            let path = absolute(dir.path(), &path);
            assert_eq!(
                errors[0]["detail"],
                json!({"contract": contract, "path": path})
            );
        }
    }
}

#[test]
fn skipped_files_stop_fresh_before_violations_and_unreadable_stamps() {
    let dir = fixture("fresh");
    add(dir.path(), "DSG", 20, OLD, "");
    replace(dir.path(), DSG, &generated(), "");
    replace(dir.path(), RISK, "status: stable\n", "");
    replace(dir.path(), REQ, "status: stable", "status: bogus");

    let errors = errors(&dir);

    let mut paths: Vec<_> = errors
        .iter()
        .map(|e| {
            assert_eq!(e["code"], "E_INPUT", "{errors:?}");
            e["detail"]["path"].as_str().unwrap()
        })
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, [REQ, RISK].map(|path| absolute(dir.path(), path)));
}

#[test]
fn config_errors_exit_two_and_name_the_file() {
    let dir = fixture("fresh");
    let broken = "unknown: 1\n";
    fs::write(dir.path().join("broken.yaml"), broken).unwrap();
    for (name, code, read) in [
        ("missing.yaml", "E_NOTFOUND", false),
        ("broken.yaml", "E_INPUT", true),
    ] {
        let run = mitodoke(dir.path(), &["--json", "fresh", "--config", name]);

        assert_eq!(run.code, Some(2), "{run:?}");
        let v = envelope(&run);
        let path = absolute(dir.path(), name);
        assert_eq!(v["results"], json!([]));
        assert_eq!(v["errors"][0]["code"], code);
        let message = v["errors"][0]["message"].as_str().unwrap();
        assert!(message.contains(&path), "{message}");
        let info = read.then(|| json!({"configFile": path}));
        assert_eq!(v.get("info"), info.as_ref());
    }
}

#[test]
fn empty_graph_exits_zero() {
    let dir = fixture("fresh");
    fs::remove_dir_all(dir.path().join("docs")).unwrap();

    assert_eq!(labels(&fresh(&dir, 0)), [""; 0]);
}

#[test]
fn help_and_argument_errors() {
    let empty = tempfile::tempdir().unwrap();
    for args in [
        &["fresh", "--help"][..],
        &["fresh", "-h"],
        &["--json", "fresh", "--help"],
        &["fresh", "--help", "--nope"],
        &["--json", "fresh", "--help", "--nope"],
    ] {
        let run = mitodoke(empty.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke fresh"), "{run:?}");
        assert!(
            run.stdout.contains("Report items that need another review"),
            "{run:?}"
        );
        assert!(!run.stdout.contains("specVersion"), "{run:?}");
        assert!(run.stderr.is_empty(), "{run:?}");
    }

    let dir = fixture("fresh");
    for (args, cause) in [
        (&["fresh", "--nope"][..], "--nope"),
        (&["fresh", "--nope", "--help"], "--nope"),
        (&["fresh", "extra"], "extra"),
        (&["fresh", "--config"], "--config"),
        (&["fresh", "--base"], "--base"),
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

const TC_JSON: &str = "docs/test/general/tc.test-design.json";
const DESIGN: &str = r#"{"technique": "x", "factors": ["a", "b"]}"#;

/// 除く行と除かない行を、コードフェンスの内と外に持つ本文。
const BODY: &str = "
本文

~~~sh
# comment
- Status: fenced
~~~

# 節
- Status: open
  - Status: nested
";

fn append(dir: &Path, path: &str, text: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    fs::write(dir.join(path), content + text).unwrap();
}

/// 設計と test_condition が本文を、test_condition が対の JSON も持つ fixture。まだ git リポジトリにしない。
fn documents() -> TempDir {
    let dir = fixture("fresh");
    append(dir.path(), DSG, BODY);
    append(dir.path(), TC, BODY);
    fs::write(dir.path().join(TC_JSON), DESIGN).unwrap();
    dir
}

/// documents を最初のコミットにしたリポジトリ。
fn repository() -> TempDir {
    let dir = documents();
    git_repository(dir.path());
    dir
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "next"]);
}

/// ファイルを、ディレクトリを作って動かす。
fn rename(dir: &Path, from: &str, to: &str) {
    let to = dir.join(to);
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::rename(dir.join(from), to).unwrap();
}

/// リビジョンと比べた結果が、渡した name の item の更新漏れだけであることを確かめる。
fn assert_not_updated(dir: &Path, base: &str, labels: &[&str], case: &str) {
    let run = mitodoke(dir, &["--json", "fresh", "--base", base]);
    let expected: Vec<_> = labels
        .iter()
        .map(|l| ("generated_not_updated", *l))
        .collect();
    assert_eq!(found(&envelope(&run)), expected, "{case}: {run:?}");
    assert_eq!(run.code, Some(i32::from(!labels.is_empty())), "{case}");
}

#[test]
fn item_with_changed_body_and_same_generated_at_is_failed_item() {
    let dir = repository();
    replace(dir.path(), DSG, "本文", "書き換えた本文");
    let before = snapshot(dir.path());

    let v = fresh_with(dir.path(), &["--base", "HEAD"], 1);
    let text = mitodoke(dir.path(), &["fresh", "--base", "HEAD"]);
    replace(dir.path(), DSG, "書き換えた本文", "本文");
    let same = fresh_with(dir.path(), &["--base", "HEAD"], 0);
    let same_text = mitodoke(dir.path(), &["fresh", "--base", "HEAD"]);
    replace(dir.path(), DSG, "本文", "書き換えた本文");

    let message = "has a changed body but the same generated.at as the base revision";
    let code = "E_MITODOKE_GENERATED_NOT_UPDATED";
    assert_eq!(found(&v), [("generated_not_updated", "設計")]);
    let item = &items(&v)[0];
    assert_eq!(item["status"], "failed");
    assert_eq!(item["error"], json!({"code": code, "message": message}));
    assert_eq!(item["info"], json!({"file": DSG}));
    assert_eq!(text.code, Some(1), "{text:?}");
    assert_eq!(
        text.stdout,
        format!(
            "## generated_not_updated\n{}\t設計\t{DSG}\t{code}\t{message}\n",
            id("DSG", 5)
        )
    );
    assert_eq!(items(&same), &[] as &[Value]);
    assert_eq!(
        (same_text.code, same_text.stdout.as_str()),
        (Some(0), "No findings.\n")
    );
    for v in [&v, &same] {
        assert!(v["results"][0]["result"].get("info").is_none(), "{v}");
        assert_eq!(v["dryRun"], true);
    }
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn body_lines_other_than_excluded_ones_are_compared() {
    const STATUS: &str = "generated_update_excluded_prefixes: ['- Status:']\n";
    for (config, changes, listed) in [
        ("", &[("本文", "変えた")][..], true),
        ("", &[("- Status: open", "- Status: closed")], true),
        ("", &[("# comment", "# changed")], true),
        ("", &[("# 節", "# 変えた節"), ("本文", "変えた")], true),
        (STATUS, &[("  - Status: nested", "  - Status: x")], true),
        (STATUS, &[("- Status: open", "- State: open")], true),
        ("", &[("# 設計", "# 変えた題")], false),
        ("", &[("# 節", "# 変えた節")], false),
        ("", &[("本文\n", "\n本 文\u{3000}\n\n")], false),
        (STATUS, &[("- Status: open", "- Status: closed")], false),
        (STATUS, &[("- Status: fenced", "- Status: changed")], false),
        (
            "",
            &[("name: \"設計\"", "name: \"設計\"\ndescription: \"要約\"")],
            false,
        ),
        ("", &[("status: stable", "status: draft")], false),
        (
            "",
            &[(
                "satisfies:\n",
                "satisfies:\n  - \"REQ-00000000-0000-4000-8000-000000000020\"\n",
            )],
            false,
        ),
        (
            "",
            &[(
                "status: stable\n",
                "status: stable\nverified:\n  - by: \"human:alice\"\n    at: \"2026-01-02T09:00:00+09:00\"\n",
            )],
            false,
        ),
        ("", &[("本文", "変えた"), (OLD, NEW)], false),
    ] {
        let dir = documents();
        add_requirement(dir.path(), 20, OLD);
        append(dir.path(), "mitodoke.yaml", config);
        git_repository(dir.path());
        for (from, to) in changes {
            replace(dir.path(), DSG, from, to);
        }

        let expected: &[&str] = if listed { &["設計"] } else { &[] };
        assert_not_updated(
            dir.path(),
            "HEAD",
            expected,
            &format!("{config} {changes:?}"),
        );
    }
}

#[test]
fn paired_json_is_compared_by_content() {
    let write = |text: &'static str| move |dir: &Path| fs::write(dir.join(TC_JSON), text).unwrap();
    let remove = |dir: &Path| fs::remove_file(dir.join(TC_JSON)).unwrap();
    let nothing = |_: &Path| {};
    let changed = write(r#"{"technique": "x", "factors": ["a", "c"]}"#);
    let update = move |dir: &Path| {
        changed(dir);
        for path in [TC, "docs/test/general/case.md"] {
            replace(dir, path, OLD, NEW);
        }
    };
    // 基準のコミットの前にすること、後にすること、挙がるか。
    type Step<'a> = &'a dyn Fn(&Path);
    let cases: [(&str, Step, Step, bool); 7] = [
        ("content", &nothing, &changed, true),
        (
            "array order",
            &nothing,
            &write(r#"{"technique": "x", "factors": ["b", "a"]}"#),
            true,
        ),
        ("removed", &nothing, &remove, true),
        ("untracked", &remove, &write(DESIGN), true),
        (
            "key order and spaces",
            &nothing,
            &write("{\"factors\":[\"a\",\"b\"],\n\"technique\":\"x\"}"),
            false,
        ),
        ("generated.at changed", &nothing, &update, false),
        ("none on both sides", &remove, &nothing, false),
    ];
    for (case, before, after, listed) in cases {
        let dir = documents();
        before(dir.path());
        git_repository(dir.path());
        after(dir.path());

        let expected: &[&str] = if listed { &["条件"] } else { &[] };
        assert_not_updated(dir.path(), "HEAD", expected, case);
    }
}

#[test]
fn renamed_item_is_compared_with_the_old_path_of_the_same_id() {
    let rewritten = "まったく違う内容。\n".repeat(20);
    for committed in [false, true] {
        for (case, body, design, expected) in [
            ("same", BODY, DESIGN, &[][..]),
            (
                "rewritten body",
                rewritten.as_str(),
                DESIGN,
                &["設計", "条件"],
            ),
            ("changed JSON", BODY, "[]", &["条件"]),
        ] {
            let dir = repository();
            rename(dir.path(), DSG, "docs/design/sub/renamed.md");
            rename(dir.path(), TC, "docs/test/general/renamed.md");
            rename(
                dir.path(),
                TC_JSON,
                "docs/test/general/renamed.test-design.json",
            );
            for path in ["docs/design/sub/renamed.md", "docs/test/general/renamed.md"] {
                replace(dir.path(), path, BODY, body);
            }
            let json = dir
                .path()
                .join("docs/test/general/renamed.test-design.json");
            fs::write(json, design).unwrap();
            if committed {
                commit(dir.path());
            }

            let base = if committed { "HEAD~1" } else { "HEAD" };
            assert_not_updated(dir.path(), base, expected, &format!("{case} {committed}"));
        }
    }
}

#[test]
fn old_path_with_the_markdown_extension_is_read() {
    let dir = documents();
    rename(dir.path(), DSG, "docs/design/old.markdown");
    git_repository(dir.path());
    rename(dir.path(), "docs/design/old.markdown", DSG);
    replace(dir.path(), DSG, "本文", "変えた");

    assert_not_updated(dir.path(), "HEAD", &["設計"], "markdown");
}

#[test]
fn added_removed_and_deprecated_items_are_left_out() {
    let dir = documents();
    let removed = add(dir.path(), "DSG", 20, OLD, &relation("satisfies", "REQ", 3));
    git_repository(dir.path());
    fs::remove_file(dir.path().join(removed)).unwrap();
    let edge = relation("satisfies", "REQ", 3);
    add(dir.path(), "DSG", 21, OLD, &edge);
    assert_not_updated(dir.path(), "HEAD", &[], "untracked");
    commit(dir.path());
    assert_not_updated(dir.path(), "HEAD~1", &[], "committed");

    replace(dir.path(), DSG, "本文", "変えた");
    for (status, expected) in [("draft", &["設計"][..]), ("deprecated", &[])] {
        let content = fs::read_to_string(dir.path().join(DSG)).unwrap();
        replace(
            dir.path(),
            DSG,
            "status: stable",
            &format!("status: {status}"),
        );
        assert_not_updated(dir.path(), "HEAD", expected, status);
        fs::write(dir.path().join(DSG), content).unwrap();
    }
}

#[test]
fn working_tree_is_compared_with_the_merge_base() {
    let dir = documents();
    append(dir.path(), REQ, BODY);
    git_repository(dir.path());
    git(dir.path(), &["checkout", "-q", "-b", "work"]);
    replace(dir.path(), DSG, "本文", "変えた");
    commit(dir.path());
    // 分かれたあとの main の変更は、作業ツリーとの違いに数えない。
    git(dir.path(), &["checkout", "-q", "main"]);
    replace(dir.path(), REQ, "本文", "変えた");
    commit(dir.path());
    git(dir.path(), &["checkout", "-q", "work"]);

    assert_not_updated(dir.path(), "main", &["設計"], "committed");
    replace(dir.path(), TC, "本文", "変えた");
    git(dir.path(), &["add", "-A"]);
    assert_not_updated(dir.path(), "main", &["設計", "条件"], "staged");
    assert_not_updated(dir.path(), "HEAD", &["条件"], "staged only");
}

#[test]
fn config_directory_below_the_repository_root_is_compared() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("project");
    fs::rename(documents().keep(), &project).unwrap();
    git_repository(root.path());
    replace(&project, TC, "本文", "変えた");
    rename(&project, DSG, "docs/design/renamed.md");
    replace(&project, "docs/design/renamed.md", "本文", "変えた");

    assert_not_updated(&project, "HEAD", &["設計", "条件"], "project");
}

#[test]
fn timestamps_are_compared_as_instants() {
    const AFTER: bool = true;
    // 下流と上流の generated.at。文字列の順は、2 つ目と 3 つ目で時刻の順と逆になる。
    for (downstream, upstream, stale) in [
        (
            "2026-01-10T09:00:00+09:00",
            "2026-01-10T09:00:01+09:00",
            AFTER,
        ),
        ("2026-01-10T09:00:00+09:00", "2026-01-10T01:00:00Z", AFTER),
        ("2026-01-10T01:00:00Z", "2026-01-10T09:00:00+09:00", !AFTER),
        ("2026-01-10T00:00:00Z", "2026-01-10T09:00:00+09:00", !AFTER),
    ] {
        let dir = fixture("fresh");
        add_requirement(dir.path(), 20, upstream);
        add(
            dir.path(),
            "DSG",
            21,
            downstream,
            &relation("satisfies", "REQ", 20),
        );

        let v = fresh(&dir, i32::from(stale));

        let expected: &[&str] = if stale { &["追加 DSG 21"] } else { &[] };
        assert_eq!(labels(&v), expected, "{downstream} {upstream}");
    }

    // verified の 2 つの時刻は、文字列では 09:00 が、時刻では 03:00Z が後になる。上流はその間に置く。
    for times in [
        ["2026-01-10T09:00:00+09:00", "2026-01-10T03:00:00Z"],
        ["2026-01-10T03:00:00Z", "2026-01-10T09:00:00+09:00"],
    ] {
        for (upstream, stale) in [
            ("2026-01-10T10:00:00+09:00", !AFTER),
            ("2026-01-10T12:00:01+09:00", AFTER),
        ] {
            let dir = fixture("fresh");
            add_requirement(dir.path(), 20, upstream);
            let lines = relation("satisfies", "REQ", 20) + &verified("human:alice", &times);
            add(dir.path(), "DSG", 21, OLD, &lines);

            let v = fresh(&dir, i32::from(stale));

            let expected: &[&str] = if stale { &["追加 DSG 21"] } else { &[] };
            assert_eq!(labels(&v), expected, "{times:?} {upstream}");
        }
    }

    // fixture の generated.at は 2026-01-01T09:00:00+09:00 である。
    for (at, listed) in [
        ("2026-01-01T00:00:00Z", true),
        ("2025-12-31T20:30:00.000-03:30", true),
        ("2026-01-01T09:00:01+09:00", false),
        ("2026-01-01T01:00:00Z", false),
        ("2026-01-01T09:00:00Z", false),
    ] {
        let dir = repository();
        replace(dir.path(), DSG, "本文", "変えた");
        replace(dir.path(), DSG, OLD, at);

        let v = fresh_with(dir.path(), &["--base", "HEAD"], i32::from(listed));

        let expected: &[_] = if listed {
            &[("generated_not_updated", "設計")]
        } else {
            &[]
        };
        assert_eq!(found(&v), expected, "{at}");
    }
}

#[test]
fn not_updated_section_follows_the_stale_section() {
    let dir = graph_with_every_section();
    let paths = [52, 51].map(|n| add(dir.path(), "DSG", n, OLD, &relation("satisfies", "REQ", 3)));
    git_repository(dir.path());
    for path in paths {
        append(dir.path(), &path, "本文\n");
    }

    let v = fresh_with(dir.path(), &["--base", "main"], 1);

    let mut expected = SECTIONS
        .map(|(contract, _, prefix, ns)| (contract, prefix, ns))
        .to_vec();
    expected.insert(1, ("generated_not_updated", "DSG", [51, 52]));
    let expected: Vec<_> = expected
        .iter()
        .flat_map(|(contract, prefix, ns)| ns.map(|n| (*contract, format!("追加 {prefix} {n}"))))
        .collect();
    let found: Vec<_> = found(&v)
        .into_iter()
        .map(|(k, l)| (k, l.to_string()))
        .collect();
    assert_eq!(found, expected);
}

/// 共通コードと文だけを持つ誤り 1 つであることを確かめる。
fn assert_error(errors: &[Value], code: &str, message: &str) {
    assert_eq!(errors, [json!({"code": code, "message": message})]);
}

#[test]
fn revisions_that_cannot_be_compared_exit_two_and_are_named() {
    let dir = repository();
    // 見直しが要る item があっても、結果を出さない。
    replace(dir.path(), RISK, OLD, NEW);
    for revision in ["nosuch", "HEAD^{tree}", "", "--all"] {
        let message = format!("cannot resolve the base revision `{revision}` to a commit");
        let option = format!("--base={revision}");
        assert_error(&errors_with(&dir, &[&option]), "E_NOTFOUND", &message);
    }

    git(dir.path(), &["checkout", "-q", "--orphan", "other"]);
    commit(dir.path());
    let message = "the base revision `main` has no merge base with HEAD";
    assert_error(
        &errors_with(&dir, &["--base", "main"]),
        "E_NOTFOUND",
        message,
    );
}

#[test]
fn git_that_cannot_run_or_finds_no_repository_exits_two_as_io_error() {
    let outside = documents();
    let errors = errors_with(&outside, &["--base", "HEAD"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["code"], "E_IO");
    let message = errors[0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("git rev-parse failed: not a git repository"),
        "{message}"
    );

    let dir = repository();
    let empty = tempfile::tempdir().unwrap();
    let path = [("PATH", empty.path().to_str().unwrap())];
    let run = mitodoke_env(dir.path(), &["--json", "fresh", "--base", "HEAD"], &path);
    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["results"], json!([]));
    assert_eq!(v["errors"][0]["code"], "E_IO");
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(message.starts_with("cannot run git: "), "{message}");
    // 基準のリビジョンを渡さない実行は git を起動しない。
    let run = mitodoke_env(dir.path(), &["fresh"], &path);
    assert_eq!(run.code, Some(0), "{run:?}");
}

#[test]
fn base_given_twice_is_an_argument_error_before_the_config_is_searched() {
    let dir = repository();
    let empty = tempfile::tempdir().unwrap();
    for second in ["HEAD", "main"] {
        for dir in [dir.path(), empty.path()] {
            let args = ["fresh", "--base", "HEAD", "--base", second];
            let text = mitodoke(dir, &args);
            let json = mitodoke(dir, &[&["--json"], &args[..]].concat());

            assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
            assert_eq!(text.stderr, "error: --base is given more than once\n");
            assert_eq!(json.code, Some(2), "{json:?}");
            let v = envelope(&json);
            assert_eq!(v["results"], json!([]));
            assert!(v.get("info").is_none(), "{v}");
            assert_eq!(
                v["errors"],
                json!([{
                    "code": "E_INPUT",
                    "message": "--base is given more than once",
                    "detail": {"argument": "--base"},
                }])
            );
        }
    }
}

#[test]
fn unreadable_base_side_exits_two_and_names_the_file() {
    let broken_json = |dir: &Path| fs::write(dir.join(TC_JSON), "{").unwrap();
    let still_broken_json = |dir: &Path| fs::write(dir.join(TC_JSON), "[").unwrap();
    let fixed_json = |dir: &Path| fs::write(dir.join(TC_JSON), DESIGN).unwrap();
    let broken_yaml = |dir: &Path| replace(dir, DSG, "status: stable", "status: [");
    let fixed_yaml = |dir: &Path| replace(dir, DSG, "status: [", "status: stable");
    let no_time = |dir: &Path| replace(dir, DSG, &generated(), "");
    let timed = |dir: &Path| {
        replace(
            dir,
            DSG,
            "status: stable\n",
            &format!("status: stable\n{}", generated()),
        );
        replace(dir, DSG, "本文", "変えた");
    };
    let copied = |dir: &Path| {
        fs::create_dir(dir.join("notes")).unwrap();
        fs::copy(dir.join(DSG), dir.join("notes/copy.md")).unwrap();
    };
    let renamed = |dir: &Path| rename(dir, DSG, "docs/design/renamed.md");
    let json_message = format!("{TC_JSON} at the merge base is not JSON: ");
    let duplicate = format!(
        "{} is in more than one file at the merge base: {DSG}, notes/copy.md",
        id("DSG", 5)
    );
    // 基準のコミットの前にすること、後にすること、誤りの文の先頭。
    type Step<'a> = &'a dyn Fn(&Path);
    let cases: [(Step, Step, &str); 5] = [
        (&broken_json, &fixed_json, &json_message),
        (&broken_json, &still_broken_json, &json_message),
        (
            &broken_yaml,
            &fixed_yaml,
            "cannot read docs/design/dsg.md at the merge base: cannot read the frontmatter as YAML: ",
        ),
        (
            &no_time,
            &timed,
            "docs/design/dsg.md at the merge base has no generated",
        ),
        (&copied, &renamed, &duplicate),
    ];
    for (before, after, message) in cases {
        let dir = documents();
        before(dir.path());
        git_repository(dir.path());
        after(dir.path());

        let errors = errors_with(&dir, &["--base", "HEAD"]);

        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0]["code"], "E_INPUT");
        let got = errors[0]["message"].as_str().unwrap();
        assert!(got.starts_with(message), "{got}");
    }
}

#[test]
fn unreadable_base_json_with_the_same_content_is_not_compared() {
    let dir = documents();
    let json = dir.path().join(TC_JSON);
    fs::write(&json, "{").unwrap();
    git_repository(dir.path());
    // 中身は同じで、更新時刻だけが変わる。
    let file = fs::File::options().write(true).open(&json).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    let before = snapshot(dir.path());

    assert_not_updated(dir.path(), "HEAD", &[], "only the modification time");

    assert!(snapshot(dir.path()) == before, "a file was written");
}

#[test]
fn every_unreadable_working_tree_json_exits_two_in_id_order() {
    const RENAMED: &str = "docs/test/general/renamed.test-design.json";
    const FIRST: &str = "docs/test/general/z.test-design.json";
    let dir = documents();
    // z は、fixture の test_condition より ID が前で、対の JSON を基準の側に持たない。
    let content = fs::read_to_string(dir.path().join(TC)).unwrap();
    let content = content.replace(&id("TC", 7), &id("TC", 6));
    fs::write(dir.path().join("docs/test/general/z.md"), content).unwrap();
    git_repository(dir.path());
    fs::write(dir.path().join(TC_JSON), "{").unwrap();
    let message = |path: &str| format!("{} is not JSON: ", absolute(dir.path(), path));
    let assert_paths = |paths: &[&str]| {
        let errors = errors_with(&dir, &["--base", "HEAD"]);
        assert_eq!(errors.len(), paths.len(), "{errors:?}");
        for (error, path) in errors.iter().zip(paths) {
            assert_eq!(error["code"], "E_INPUT");
            let got = error["message"].as_str().unwrap();
            assert!(got.starts_with(&message(path)), "{got}");
            assert_eq!(error["detail"], json!({"path": absolute(dir.path(), path)}));
        }
    };

    assert_paths(&[TC_JSON]);
    fs::write(dir.path().join(FIRST), "").unwrap();
    assert_paths(&[FIRST, TC_JSON]);
    rename(dir.path(), TC, "docs/test/general/renamed.md");
    rename(dir.path(), TC_JSON, RENAMED);
    assert_paths(&[FIRST, RENAMED]);

    // 基準のリビジョンを渡さない実行は、対の JSON を読まない。
    assert_eq!(labels(&fresh(&dir, 0)), [""; 0]);
}

/// git を呼ぶ回数は、本文か対の JSON を変えた item と改名した item の数に依らない。
/// 所要時間は合否に使わず、伸び方を人が見て判断する。成功したテストの出力を隠されないよう、標準エラーに直接書く。
#[test]
fn git_calls_are_the_same_and_elapsed_time_is_recorded_for_two_graph_sizes() {
    let git = CountingGit::new();
    let calls = [10, 1000].map(|count| {
        let dir = fixture("fresh");
        let path = dir.path();
        // requirement と、対の JSON を持つ test_condition を半分ずつ加える。
        let added: Vec<_> = (100..100 + count / 2)
            .map(|n| {
                let requirement = add_requirement(path, n, OLD);
                let condition = add(path, "TC", n, OLD, &relation("mitigates", "RISK", 6));
                let design = condition.replace(".md", ".test-design.json");
                fs::write(path.join(&design), DESIGN).unwrap();
                (requirement, condition, design)
            })
            .collect();
        git_repository(path);
        for (requirement, condition, design) in &added {
            append(path, requirement, BODY);
            rename(
                path,
                requirement,
                &requirement.replace(".md", "-renamed.md"),
            );
            append(path, condition, BODY);
            fs::write(path.join(design), "[]").unwrap();
        }

        let started = Instant::now();
        let (run, calls) = git.mitodoke(path, &["--json", "fresh", "--base", "HEAD"]);
        let elapsed = started.elapsed().as_millis();

        assert_eq!(run.code, Some(1), "{run:?}");
        let v = envelope(&run);
        let kinds: Vec<_> = found(&v).into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, vec!["generated_not_updated"; added.len() * 2]);
        writeln!(
            io::stderr(),
            "fresh --base with {count} added items: {elapsed} ms"
        )
        .unwrap();
        calls
    });

    assert!(calls[0] > 0, "git was not called");
    assert_eq!(calls[0], calls[1]);
}
