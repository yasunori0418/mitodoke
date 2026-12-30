//! サブコマンド `fresh` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use common::{Run, fixture, mitodoke};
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
        "SPEC" => ("specs", "spec"),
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
    let run = mitodoke(dir.path(), &["--json", "fresh"]);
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
    let before = snapshot(dir.path());
    let v = fresh(dir, 2);
    assert_eq!(v["command"], "fresh", "{v}");
    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], true, "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}), "{v}");
    let errors = v["errors"].as_array().unwrap().clone();
    let text = mitodoke(dir.path(), &["fresh"]);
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
    let entries: String = times
        .iter()
        .map(|at| format!("  - by: \"{by}\"\n    at: \"{at}\"\n"))
        .collect();
    format!("verified:\n{entries}")
}

#[test]
fn upstream_is_compared_with_the_reference_time() {
    // 下流の generated.at は 10 日。最も新しい確認は先頭にも末尾にも置かない。
    let day = |n: u32| format!("2026-01-{n:02}T09:00:00+09:00");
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
