//! サブコマンド `matrix` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。
//! 列挙のコマンドには `printf`・`cat`・`sh` などだけを使う。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use common::{Run, fixture, mitodoke, mitodoke_env};
use serde_json::{Value, json};

const ASSETS: &str = "test-assets.tsv";
const REQ: &str = "docs/requirements/req.md";
const RISK: &str = "docs/risks/risk.md";
const SOL: &str = "docs/solution/sol.md";
const TC: &str = "docs/test/general/tc.md";
const CASE: &str = "docs/test/general/case.md";

fn id(prefix: &str, n: u32) -> String {
    format!("{prefix}-00000000-0000-4000-8000-{n:012}")
}

/// `add` で加えた item の name。
fn name(prefix: &str, n: u32) -> String {
    format!("追加 {prefix} {n}")
}

/// frontmatter の relation 1 つ。先は `ids` に書いた順に並べる。
fn relation(name: &str, prefix: &str, ids: &[u32]) -> String {
    let ids = ids.iter().map(|n| format!("  - \"{}\"\n", id(prefix, *n)));
    format!("{name}:\n{}", ids.collect::<String>())
}

/// `add` で加えた item の相対パス。番号の大きいものほど前に並ぶ名前にして、ID の順と食い違わせる。
fn path_of(prefix: &str, n: u32) -> String {
    let location = match prefix {
        "RISK" => "risks",
        "TC" | "CASE" => "test/general",
        "SPEC" => "specs",
        _ => panic!("{prefix}"),
    };
    format!("docs/{location}/{:03}.md", 999 - n)
}

/// item を加え、相対パスを返す。
fn add(dir: &Path, prefix: &str, n: u32, lines: &str) -> String {
    let (type_id, fields) = match prefix {
        "RISK" => (
            "risk",
            "section: general\nlikelihood: low\nimpact: low\nlevel: low\nquality_characteristic: reliability\n",
        ),
        "TC" => ("test_condition", ""),
        "CASE" => ("test_case", ""),
        "SPEC" => ("spec", ""),
        _ => panic!("{prefix}"),
    };
    let path = path_of(prefix, n);
    let content = format!(
        "---\nid: \"{}\"\ntype: {type_id}\nname: \"{}\"\nstatus: stable\n{fields}{lines}---\n",
        id(prefix, n),
        name(prefix, n)
    );
    fs::write(dir.join(&path), content).unwrap();
    path
}

/// `resource` を指す test_case を加え、相対パスを返す。`covers` は指す test_condition の番号。
fn add_case_covering(dir: &Path, n: u32, resource: &str, covers: &[u32]) -> String {
    let covers = relation("covers", "TC", covers);
    let follows = relation("follows", "TP", &[9]);
    let lines = format!("resource: \"{resource}\"\n{covers}{follows}");
    add(dir, "CASE", n, &lines)
}

/// fixture の test_condition を覆い、`resource` を指す test_case を加える。
fn add_case(dir: &Path, n: u32, resource: &str) -> String {
    add_case_covering(dir, n, resource, &[7])
}

fn replace(dir: &Path, path: &str, from: &str, to: &str) {
    let content = fs::read_to_string(dir.join(path)).unwrap();
    assert!(content.contains(from), "{path} does not contain {from}");
    fs::write(dir.join(path), content.replace(from, to)).unwrap();
}

fn write_list(dir: &Path, content: &str) {
    fs::write(dir.join(ASSETS), content).unwrap();
}

/// 設定の一覧の出どころを、`keys` の行に置き換える。
fn set_sources(dir: &Path, keys: &str) {
    let files = "test_asset_files: [test-assets.tsv]\n";
    replace(dir, "mitodoke.yaml", files, &format!("{keys}\n"));
}

/// 設定で外すテスト資産を、資産識別子と理由の組で書く。
fn exclude(dir: &Path, exclusions: &[(&str, &str)]) {
    let entry = |(r, reason): &(&str, &str)| format!("  - {{resource: {r}, reason: {reason}}}\n");
    let entries: String = exclusions.iter().map(entry).collect();
    let keys = format!("test_asset_exclusions:\n{entries}test_asset_files:");
    replace(dir, "mitodoke.yaml", "test_asset_files:", &keys);
}

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// `matrix --json` を実行し、exit code を確かめてエンベロープを返す。
fn matrix(dir: &Path, code: i32) -> Value {
    let run = mitodoke(dir, &["--json", "matrix"]);
    assert_eq!(run.code, Some(code), "{run:?}");
    envelope(&run)
}

/// exit code 0 の実行の対応表。item が無いことも確かめる。
fn table(dir: &Path) -> Value {
    let v = matrix(dir, 0);
    let result = &v["results"][0]["result"];
    assert_eq!(result["items"], json!([]), "{v}");
    result["info"].clone()
}

/// 要素ごとの `key` の値の列。
fn column(rows: &Value, key: &str) -> Vec<String> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| row[key].as_str().unwrap().to_string())
        .collect()
}

/// 資産識別子ごとの、その行の test_case の ID。
fn cases_of(rows: &Value) -> Vec<(String, Vec<String>)> {
    let resources = column(rows, "resource").into_iter();
    let rows = rows.as_array().unwrap().iter();
    let ids = rows.map(|row| column(&row["test_cases"], "id"));
    resources.zip(ids).collect()
}

/// `cases_of` の期待。
fn row(resource: &str, cases: &[u32]) -> (String, Vec<String>) {
    let cases = cases.iter().map(|n| id("CASE", *n)).collect();
    (resource.to_string(), cases)
}

/// 実行した mitodoke が名指す絶対パス。作業ディレクトリのシンボリックリンクは解決された形になる。
fn absolute(dir: &Path, name: &str) -> String {
    format!("{}/{name}", dir.canonicalize().unwrap().display())
}

/// exit code 2 の結果が結果を持たず、読んだ設定ファイルを記録することを確かめ、誤りのコードと文の組を返す。
/// text の診断が同じ誤りを 1 行ずつ標準エラーに出すことも確かめる。
fn errors(dir: &Path) -> Vec<(String, String)> {
    let v = matrix(dir, 2);
    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], true, "{v}");
    let config = absolute(dir, "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}), "{v}");
    let errors = v["errors"].as_array().unwrap();
    let codes = errors.iter().map(|e| e["code"].as_str().unwrap());
    let messages = errors.iter().map(|e| e["message"].as_str().unwrap());
    let text = mitodoke(dir, &["matrix"]);
    let expected: String = messages.clone().map(|m| format!("error: {m}\n")).collect();
    assert_eq!(
        (text.code, text.stdout.as_str(), text.stderr),
        (Some(2), "", expected)
    );
    let pairs = codes.zip(messages);
    pairs.map(|(c, m)| (c.to_string(), m.to_string())).collect()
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

/// fixture の test_condition と、それが軽減する risk。
fn fixture_conditions() -> Value {
    json!([{
        "id": id("TC", 7), "name": "条件", "file": TC,
        "risks": [{"id": id("RISK", 6), "name": "リスク", "file": RISK}],
    }])
}

/// `add` で加えた test_case の要素。
fn added_case(n: u32, conditions: &Value) -> Value {
    json!({
        "id": id("CASE", n), "name": name("CASE", n), "file": path_of("CASE", n),
        "test_conditions": conditions,
    })
}

#[test]
fn linked_asset_exits_zero_with_the_table_in_result_info() {
    let dir = fixture("matrix");

    let v = matrix(dir.path(), 0);

    assert_eq!(v["command"], "matrix");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["status"], "success");
    assert!(v.get("errors").is_none(), "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    let result = &v["results"][0]["result"];
    assert!(result.get("changes").is_none(), "{v}");
    assert_eq!(result["items"], json!([]));
    assert_eq!(
        result["info"],
        json!({
            "assets": [{
                "resource": "tests/x.rs", "kind": "acceptance", "tests": ["x"],
                "test_cases": [{
                    "id": id("CASE", 8), "name": "ケース", "file": CASE,
                    "test_conditions": fixture_conditions(),
                }],
            }],
            "excluded_assets": [],
            "test_cases_without_asset": [],
        })
    );
}

#[test]
fn unlinked_assets_exclusions_and_test_cases_are_all_listed_in_order() {
    let dir = fixture("matrix");
    let list =
        "tests/x.rs\tacceptance\tx\nsrc/b.rs\tunit\tx\nsrc/a.rs\tunit\tx\nsrc/c.rs\tunit\tx\n";
    write_list(dir.path(), list);
    exclude(
        dir.path(),
        &[
            ("src/z.rs", "一覧に無い"),
            ("src/b.rs", "指す test_case が無い"),
            ("src/c.rs", "指す test_case がある"),
        ],
    );
    let unlisted = [(23, "tests/old.rs"), (24, "./tests/x.rs"), (25, "")];
    let listed = [
        (20, "tests/x.rs"),
        (21, "src/c.rs"),
        (22, "src/z.rs"),
        (26, "src/c.rs"),
    ];
    for (n, resource) in listed.into_iter().chain(unlisted) {
        add_case(dir.path(), n, resource);
    }

    let table = table(dir.path());

    assert_eq!(
        cases_of(&table["assets"]),
        [row("src/a.rs", &[]), row("tests/x.rs", &[8, 20])]
    );
    let excluded = &table["excluded_assets"];
    assert_eq!(
        cases_of(excluded),
        [
            row("src/b.rs", &[]),
            row("src/c.rs", &[21, 26]),
            row("src/z.rs", &[22])
        ]
    );
    assert_eq!(
        column(excluded, "reason"),
        [
            "指す test_case が無い",
            "指す test_case がある",
            "一覧に無い"
        ]
    );
    let unlisted = unlisted.map(|(n, resource)| {
        let mut case = added_case(n, &fixture_conditions());
        case["resource"] = json!(resource);
        case
    });
    assert_eq!(table["test_cases_without_asset"], json!(unlisted));
}

#[test]
fn deprecated_items_are_not_listed_and_draft_items_are() {
    let dir = fixture("matrix");
    let dir = dir.path();
    let list = "tests/x.rs\tacceptance\tx\ntests/y.rs\tacceptance\tx\ntests/z.rs\tunit\tx\n";
    write_list(dir, list);
    exclude(dir, &[("tests/z.rs", "理由")]);
    let threatens = relation("threatens", "REQ", &[3]);
    for (path, status) in [
        (CASE.to_string(), "deprecated"),
        (add_case(dir, 20, "tests/old.rs"), "deprecated"),
        (add_case(dir, 21, "tests/z.rs"), "deprecated"),
        (add(dir, "RISK", 22, &threatens), "deprecated"),
        (add(dir, "RISK", 23, &threatens), "draft"),
        (
            add(dir, "TC", 24, &relation("mitigates", "RISK", &[22, 23])),
            "draft",
        ),
        (
            add(dir, "TC", 25, &relation("mitigates", "RISK", &[6])),
            "deprecated",
        ),
        (
            add_case_covering(dir, 27, "tests/y.rs", &[24, 25, 26]),
            "draft",
        ),
    ] {
        replace(dir, &path, "status: stable", &format!("status: {status}"));
    }
    // 有効なまま、先に deprecated の文書だけを持つ test_condition と test_case。
    add(dir, "TC", 26, &relation("mitigates", "RISK", &[22]));
    add_case_covering(dir, 28, "tests/y.rs", &[25]);

    let table = table(dir);

    let assets = &table["assets"];
    assert_eq!(
        cases_of(assets),
        [row("tests/x.rs", &[]), row("tests/y.rs", &[27, 28])]
    );
    let conditions = &assets[1]["test_cases"][0]["test_conditions"];
    assert_eq!(column(conditions, "id"), [id("TC", 24), id("TC", 26)]);
    assert_eq!(column(&conditions[0]["risks"], "id"), [id("RISK", 23)]);
    assert_eq!(conditions[1]["risks"], json!([]));
    assert_eq!(assets[1]["test_cases"][1]["test_conditions"], json!([]));
    assert_eq!(
        cases_of(&table["excluded_assets"]),
        [row("tests/z.rs", &[])]
    );
    assert_eq!(table["test_cases_without_asset"], json!([]));
}

#[test]
fn several_test_conditions_and_risks_are_listed_in_id_order() {
    let dir = fixture("matrix");
    let dir = dir.path();
    for n in [20, 21] {
        add(dir, "RISK", n, &relation("threatens", "REQ", &[3]));
    }
    add(dir, "TC", 22, &relation("mitigates", "RISK", &[21, 6, 20]));
    add(dir, "TC", 23, &relation("mitigates", "RISK", &[20]));
    let covers = |ids: &[u32]| relation("covers", "TC", ids);
    replace(dir, CASE, &covers(&[7]), &covers(&[23, 7, 22]));

    let table = table(dir);

    let conditions = &table["assets"][0]["test_cases"][0]["test_conditions"];
    let expected = [7, 22, 23].map(|n| id("TC", n));
    assert_eq!(column(conditions, "id"), expected);
    let expected = [&[6][..], &[6, 20, 21], &[20]];
    for (condition, risks) in conditions.as_array().unwrap().iter().zip(expected) {
        let risks: Vec<_> = risks.iter().map(|n| id("RISK", *n)).collect();
        assert_eq!(column(&condition["risks"], "id"), risks, "{condition}");
    }
}

#[test]
fn covers_of_a_missing_item_leads_to_no_test_condition() {
    let dir = fixture("matrix");
    let mut expected = table(dir.path());
    add_case_covering(dir.path(), 20, "tests/x.rs", &[99]);

    let cases = &mut expected["assets"][0]["test_cases"];
    cases
        .as_array_mut()
        .unwrap()
        .push(added_case(20, &json!([])));
    assert_eq!(table(dir.path()), expected);
}

#[test]
fn edge_written_from_either_side_is_followed_once() {
    let covers = relation("covers", "TC", &[7]);
    let mitigates = relation("mitigates", "RISK", &[6]);
    let covered = relation("is_covered_by", "CASE", &[8]);
    let mitigated = relation("is_mitigated_by", "TC", &[7]);
    let one_side = fixture("matrix");
    let expected = table(one_side.path());
    for both_sides in [true, false] {
        let dir = fixture("matrix");
        let status = "status: stable\n";
        replace(dir.path(), TC, status, &format!("{status}{covered}"));
        replace(dir.path(), RISK, status, &format!("{status}{mitigated}"));
        if !both_sides {
            replace(dir.path(), CASE, &covers, "");
            replace(dir.path(), TC, &mitigates, "");
        }

        assert_eq!(table(dir.path()), expected, "both_sides: {both_sides}");
    }
}

#[test]
fn only_edges_between_the_builtin_types_are_followed() {
    let dir = fixture("matrix");
    let expected = table(dir.path());
    let covers = relation("covers", "TC", &[7]);
    let to_risk = format!("{covers}  - \"{}\"\n", id("RISK", 6));
    replace(dir.path(), CASE, &covers, &to_risk);
    let mitigates = relation("mitigates", "RISK", &[6]);
    let to_requirement = format!("{mitigates}  - \"{}\"\n", id("REQ", 3));
    replace(dir.path(), TC, &mitigates, &to_requirement);
    let parent = relation("derives_from", "UC", &[2]);
    add(dir.path(), "SPEC", 20, &(parent + &covers));

    assert_eq!(table(dir.path()), expected);
}

#[test]
fn documents_sharing_an_id_are_all_listed_in_path_order() {
    let dir = fixture("matrix");
    let copy = |from: &str, to: &'static str| {
        fs::copy(dir.path().join(from), dir.path().join(to)).unwrap();
        to
    };
    // 前に並ぶ test_case は、もう片方の test_case と違い covers を持たない。
    let first_case = copy(CASE, "docs/test/general/a-case.md");
    replace(dir.path(), first_case, &relation("covers", "TC", &[7]), "");
    let unlisted = copy(CASE, "docs/test/general/z-case.md");
    replace(dir.path(), unlisted, "tests/x.rs", "tests/old.rs");
    let first_condition = copy(TC, "docs/test/general/a-tc.md");
    let first_risk = copy(RISK, "docs/risks/a-risk.md");

    let table = table(dir.path());

    let cases = &table["assets"][0]["test_cases"];
    assert_eq!(column(cases, "file"), [first_case, CASE]);
    let others = &table["test_cases_without_asset"];
    assert_eq!(column(others, "file"), [unlisted]);
    for case in [&cases[0], &cases[1], &others[0]] {
        let conditions = &case["test_conditions"];
        assert_eq!(column(conditions, "file"), [first_condition, TC], "{case}");
        for condition in conditions.as_array().unwrap() {
            let risks = column(&condition["risks"], "file");
            assert_eq!(risks, [first_risk, RISK], "{case}");
        }
    }
}

#[test]
fn kind_and_test_names_are_shown_as_written() {
    let dir = fixture("matrix");
    write_list(
        dir.path(),
        "tests/x.rs\tacceptance\tb\n\ntests/x.rs\tacceptance\ta\r\n\
         docs/manual/p.md\tprocedure\t\ndocs/manual/c.md\tcharter\t\n",
    );

    let assets = &table(dir.path())["assets"];

    let rows = assets.as_array().unwrap().iter();
    let rows: Vec<_> = rows
        .map(|row| json!([row["resource"], row["kind"], row["tests"]]))
        .collect();
    assert_eq!(
        rows,
        [
            json!(["docs/manual/c.md", "charter", [""]]),
            json!(["docs/manual/p.md", "procedure", [""]]),
            json!(["tests/x.rs", "acceptance", ["b", "a\r"]]),
        ]
    );
}

#[test]
fn sources_are_merged_into_one_inventory() {
    let dir = fixture("matrix");
    fs::write(
        dir.path().join("more.tsv"),
        "src/b.rs\tunit\tx\nsrc/b.rs\tunit\ty\n",
    )
    .unwrap();
    let print = |r| format!(r"[{{command: printf, args: ['{r}\tunit\tx\n']}}]");
    let commands = [print("src/c.rs"), print("src/a.rs")].join(", ");
    set_sources(
        dir.path(),
        &format!(
            "test_asset_commands: [{commands}]\ntest_asset_files: [test-assets.tsv, more.tsv]"
        ),
    );

    let assets = &table(dir.path())["assets"];

    let expected = ["src/a.rs", "src/b.rs", "src/c.rs", "tests/x.rs"];
    assert_eq!(column(assets, "resource"), expected);
    assert_eq!(assets[1]["tests"], json!(["x", "y"]));
}

#[test]
fn inventory_without_sources_lists_every_test_case_without_an_asset() {
    let dir = fixture("matrix");
    add_case(dir.path(), 20, "tests/old.rs");
    set_sources(dir.path(), "");

    let table = table(dir.path());

    assert_eq!(table["assets"], json!([]));
    assert_eq!(table["excluded_assets"], json!([]));
    let expected = [8, 20].map(|n| id("CASE", n));
    assert_eq!(column(&table["test_cases_without_asset"], "id"), expected);
}

#[test]
fn graph_without_items_or_sources_exits_zero_with_empty_lists() {
    let empty = json!({"assets": [], "excluded_assets": [], "test_cases_without_asset": []});
    let dir = fixture("matrix");
    fs::remove_dir_all(dir.path().join("docs")).unwrap();
    write_list(dir.path(), "");
    assert_eq!(table(dir.path()), empty);

    set_sources(dir.path(), "");
    assert_eq!(table(dir.path()), empty);
    let text = mitodoke(dir.path(), &["matrix"]);
    assert_eq!((text.code, text.stdout.as_str()), (Some(0), "## assets\n"));
}

/// 3 つの一覧のどれにも、test_case から risk までつながる行があるグラフ。除外の理由は `reason` にする。
fn graph_with_every_section(reason: &str) -> tempfile::TempDir {
    let dir = fixture("matrix");
    let list = "tests/x.rs\tacceptance\tx\ntests/x.rs\tacceptance\ty\ndocs/c.md\tcharter\t\n";
    write_list(dir.path(), list);
    exclude(dir.path(), &[("src/z.rs", reason)]);
    add_case(dir.path(), 20, "tests/old.rs");
    add_case(dir.path(), 21, "src/z.rs");
    dir
}

#[test]
fn json_and_text_show_the_same_table_with_every_section() {
    let dir = graph_with_every_section("手で確かめる");

    let v = matrix(dir.path(), 0);
    let run = mitodoke(dir.path(), &["matrix"]);

    let conditions = fixture_conditions();
    let mut unlisted = added_case(20, &conditions);
    unlisted["resource"] = json!("tests/old.rs");
    let expected = json!({
        "items": [],
        "info": {
            "assets": [
                {"resource": "docs/c.md", "kind": "charter", "tests": [""], "test_cases": []},
                {
                    "resource": "tests/x.rs", "kind": "acceptance", "tests": ["x", "y"],
                    "test_cases": [{
                        "id": id("CASE", 8), "name": "ケース", "file": CASE,
                        "test_conditions": conditions,
                    }],
                },
            ],
            "excluded_assets": [{
                "resource": "src/z.rs", "reason": "手で確かめる",
                "test_cases": [added_case(21, &conditions)],
            }],
            "test_cases_without_asset": [unlisted],
        },
    });
    assert_eq!(v["status"], "success");
    assert_eq!(v["results"][0]["status"], "success");
    assert_eq!(v["results"][0]["result"], expected);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    let [case, unlisted, excluded] = [8, 20, 21].map(|n| id("CASE", n));
    let (condition, risk) = (id("TC", 7), id("RISK", 6));
    let expected = format!(
        "## assets\n\
         docs/c.md\tcharter\t1\n\
         tests/x.rs\tacceptance\t2\n\
         \t{case}\tケース\n\
         \t\t{condition}\t条件\n\
         \t\t\t{risk}\tリスク\n\
         ## excluded_assets\n\
         src/z.rs\t手で確かめる\n\
         \t{excluded}\t追加 CASE 21\n\
         \t\t{condition}\t条件\n\
         \t\t\t{risk}\tリスク\n\
         ## test_cases_without_asset\n\
         {unlisted}\t追加 CASE 20\ttests/old.rs\n\
         \t{condition}\t条件\n\
         \t\t{risk}\tリスク\n"
    );
    assert_eq!(run.stdout, expected);
}

#[test]
fn text_shows_tabs_and_newlines_as_written() {
    let dir = fixture("matrix");
    exclude(dir.path(), &[("src/z.rs", r#""1 行目\n2\t行目""#)]);
    replace(
        dir.path(),
        CASE,
        "name: \"ケース\"",
        r#"name: "前\t中\n後""#,
    );

    let run = mitodoke(dir.path(), &["matrix"]);

    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    let (case, condition, risk) = (id("CASE", 8), id("TC", 7), id("RISK", 6));
    let expected = format!(
        "## assets\n\
         tests/x.rs\tacceptance\t1\n\
         \t{case}\t前\t中\n後\n\
         \t\t{condition}\t条件\n\
         \t\t\t{risk}\tリスク\n\
         ## excluded_assets\n\
         src/z.rs\t1 行目\n2\t行目\n"
    );
    assert_eq!(run.stdout, expected);
}

#[test]
fn malformed_inventory_lines_exit_two_with_source_and_line_number() {
    for (line, problem) in [
        ("src/a.rs\tunit", "has 2 columns, not 3"),
        ("# comment", "has 1 columns, not 3"),
        ("src/a.rs\tunit\tx\ty", "has 4 columns, not 3"),
        ("\tunit", "has 2 columns, not 3"),
        ("\tunit\tx", "has an empty asset identifier"),
        ("\t\tx", "has an empty asset identifier"),
        ("src/a.rs\t\tx", "has an empty kind"),
    ] {
        let dir = fixture("matrix");
        write_list(
            dir.path(),
            &format!("tests/x.rs\tacceptance\tx\n\n{line}\n"),
        );

        let list = absolute(dir.path(), ASSETS);
        let message = format!("test_asset_files[0] ({list}) line 3: {problem}");
        assert_eq!(errors(dir.path()), [("E_INPUT".to_string(), message)]);
    }
}

#[test]
fn different_kinds_of_one_asset_exit_two_instead_of_a_duplicate() {
    let dir = fixture("matrix");
    let more = "tests/x.rs\tunit\ty\ntests/x.rs\tunit\tz\n";
    fs::write(dir.path().join("more.tsv"), more).unwrap();
    set_sources(dir.path(), "test_asset_files: [test-assets.tsv, more.tsv]");

    let [first, second] = [ASSETS, "more.tsv"].map(|name| absolute(dir.path(), name));
    let expected = [1, 2].map(|line| {
        let message = format!(
            "test_asset_files[1] ({second}) line {line}: gives `tests/x.rs` the kind `unit`, \
             but test_asset_files[0] ({first}) line 1 gives `acceptance`"
        );
        ("E_INPUT".to_string(), message)
    });
    assert_eq!(errors(dir.path()), expected);
}

#[test]
fn unreadable_inventory_sources_exit_two_with_the_code_of_the_cause() {
    for (keys, code, source) in [
        (
            "test_asset_commands: [[{command: sh, args: [-c, exit 3]}]]",
            "E_IO",
            "test_asset_commands[0] (`sh`)",
        ),
        (
            "test_asset_commands: [[{command: sh, args: [-c, kill -TERM $$]}, {command: cat}]]",
            "E_IO",
            "test_asset_commands[0] (`sh`)",
        ),
        (
            "test_asset_commands: [[{command: mitodoke-no-such-command}]]",
            "E_IO",
            "test_asset_commands[0] (`mitodoke-no-such-command`)",
        ),
        (
            r"test_asset_commands: [[{command: printf, args: ['\377']}]]",
            "E_INPUT",
            "test_asset_commands[0] (`printf`)",
        ),
        (
            "test_asset_files: [missing.tsv]",
            "E_NOTFOUND",
            "test_asset_files[0] ({dir}/missing.tsv)",
        ),
        (
            "test_asset_files: [docs]",
            "E_IO",
            "test_asset_files[0] ({dir}/docs)",
        ),
        (
            "test_asset_files: [bytes.tsv]",
            "E_INPUT",
            "test_asset_files[0] ({dir}/bytes.tsv)",
        ),
    ] {
        let dir = fixture("matrix");
        fs::write(dir.path().join("bytes.tsv"), b"a\tunit\t\xff\n").unwrap();
        set_sources(dir.path(), keys);

        let errors = errors(dir.path());

        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].0, code, "{errors:?}");
        let source = source.replace("{dir}/", &absolute(dir.path(), ""));
        assert!(
            errors[0].1.starts_with(&format!("{source}: ")),
            "{errors:?}"
        );
    }
}

#[test]
fn problems_of_every_inventory_source_are_reported_in_order() {
    let dir = fixture("matrix");
    write_list(
        dir.path(),
        "a\tunit\n\ta\tunit\tx\nb\tunit\tx\nb\tmanual\tx\n",
    );
    set_sources(
        dir.path(),
        "test_asset_files: [test-assets.tsv, missing.tsv]\n\
         test_asset_commands: [[{command: 'false'}]]",
    );

    let errors = errors(dir.path());

    let [list, missing] = [ASSETS, "missing.tsv"].map(|name| absolute(dir.path(), name));
    let starts = [
        ("E_IO", "test_asset_commands[0] (`false`): ".to_string()),
        ("E_INPUT", format!("test_asset_files[0] ({list}) line 1: ")),
        ("E_INPUT", format!("test_asset_files[0] ({list}) line 2: ")),
        ("E_NOTFOUND", format!("test_asset_files[1] ({missing}): ")),
        ("E_INPUT", format!("test_asset_files[0] ({list}) line 4: ")),
    ];
    assert_eq!(errors.len(), starts.len(), "{errors:?}");
    for ((code, message), (expected, start)) in errors.iter().zip(&starts) {
        assert_eq!(code, expected, "{errors:?}");
        assert!(message.starts_with(start), "{errors:?}");
    }
}

#[test]
fn every_asset_from_several_sources_exits_two_even_when_excluded() {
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
        let dir = fixture("matrix");
        write_list(dir.path(), "tests/x.rs\tacceptance\tx\nsrc/a.rs\tunit\tx\n");
        fs::copy(dir.path().join(ASSETS), dir.path().join(copied)).unwrap();
        exclude(dir.path(), &[("src/a.rs", "理由")]);
        set_sources(dir.path(), &keys);

        let expected = ["src/a.rs", "tests/x.rs"].map(|resource| {
            let message = format!("`{resource}` is listed by {first}, {second}");
            let message = message.replace("{dir}/", &absolute(dir.path(), ""));
            ("E_INPUT".to_string(), message)
        });
        assert_eq!(errors(dir.path()), expected, "{keys}");
    }
}

#[test]
fn every_unreadable_file_stops_matrix_before_reading_the_inventory() {
    let dir = fixture("matrix");
    let command = "[{command: sh, args: [-c, 'echo run >> calls; exit 1']}]";
    set_sources(dir.path(), &format!("test_asset_commands: [{command}]"));
    replace(dir.path(), CASE, "resource: \"tests/x.rs\"\n", "");
    replace(dir.path(), RISK, "section: general", "section: bogus");

    let errors = errors(dir.path());

    assert_eq!(errors.len(), 2, "{errors:?}");
    for ((code, message), (path, cause)) in errors.iter().zip([(RISK, "bogus"), (CASE, "resource")])
    {
        assert_eq!(code, "E_INPUT");
        let start = format!("cannot read {}: ", absolute(dir.path(), path));
        assert!(message.starts_with(&start), "{message}");
        assert!(message.contains(cause), "{message}");
    }
    assert!(!dir.path().join("calls").exists());
}

#[test]
fn sara_check_violations_do_not_stop_matrix() {
    let sound = fixture("matrix");
    let expected = table(sound.path());
    let gap = mitodoke(sound.path(), &["gap"]);
    assert_ne!(gap.code, Some(2), "{gap:?}");

    let broken = fixture("matrix");
    let mitigates = relation("mitigates", "RISK", &[6]);
    let to_missing = format!("{mitigates}  - \"{}\"\n", id("RISK", 99));
    replace(broken.path(), TC, &mitigates, &to_missing);
    let orphan = fixture("matrix");
    add(orphan.path(), "RISK", 20, "");
    let empty_value = fixture("matrix");
    let stale_after = "\"2099-01-01T00:00:00+09:00\"";
    replace(empty_value.path(), SOL, stale_after, "\"\"");
    let duplicate = fixture("matrix");
    let requirement = duplicate.path().join(REQ);
    fs::copy(&requirement, requirement.with_file_name("copy.md")).unwrap();
    for dir in [&broken, &orphan, &empty_value, &duplicate] {
        assert_eq!(table(dir.path()), expected);
        let gap = mitodoke(dir.path(), &["gap"]);
        assert_eq!(gap.code, Some(2), "{gap:?}");
    }
}

#[test]
fn matrix_reads_model_built_from_config_and_writes_nothing() {
    let dir = fixture("matrix");
    let before = snapshot(dir.path());

    // コミットした model.yaml を読めば、item がすべて読み飛ばしになる。
    matrix(dir.path(), 0);

    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn paths_and_commands_are_based_on_the_config_directory() {
    let dir = fixture("matrix");
    let command = "test_asset_commands: [[{command: cat, args: [more.tsv]}]]";
    let files = "test_asset_files: [test-assets.tsv]";
    set_sources(dir.path(), &format!("{command}\n{files}"));
    fs::write(dir.path().join("more.tsv"), "src/a.rs\tunit\tx\n").unwrap();
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    // 作業ディレクトリの設定か一覧を読めば、誤りになる。
    for (name, content) in [
        ("mitodoke.yaml", "unknown: 1\n"),
        (ASSETS, "broken\n"),
        ("more.tsv", "broken\n"),
    ] {
        fs::write(work.join(name), content).unwrap();
    }

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "matrix"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let v = envelope(&run);
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_eq!(v["info"], json!({"configFile": config}));
    assert_eq!(v["workingDirectory"], json!(work.canonicalize().unwrap()));
    let assets = &v["results"][0]["result"]["info"]["assets"];
    assert_eq!(column(assets, "resource"), ["src/a.rs", "tests/x.rs"]);
    let case = &assets[1]["test_cases"][0];
    assert_eq!(case["file"], CASE);
    assert_eq!(case["test_conditions"], fixture_conditions());

    let own = mitodoke(&work, &["--json", "matrix"]);

    assert_eq!(own.code, Some(2), "{own:?}");
    let config = absolute(&work, "mitodoke.yaml");
    assert_eq!(envelope(&own)["info"]["configFile"], config);
}

#[test]
fn missing_config_exits_two_and_parent_is_not_read() {
    let dir = fixture("matrix");
    let empty = tempfile::tempdir().unwrap();
    let sub = dir.path().join("docs");
    for (dir, args, path) in [
        (sub.as_path(), &["matrix"][..], "mitodoke.yaml"),
        (empty.path(), &["matrix"], "mitodoke.yaml"),
        (
            dir.path(),
            &["--config", "other.yaml", "matrix"],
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
        &["matrix", "--help"][..],
        &["matrix", "-h"],
        &["--json", "matrix", "--help"],
        &["matrix", "--help", "--nope"],
        &["--json", "matrix", "--help", "--nope"],
    ] {
        let run = mitodoke(empty.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke matrix"), "{run:?}");
        assert!(!run.stdout.contains("specVersion"), "{run:?}");
        assert!(run.stderr.is_empty(), "{run:?}");
        assert!(
            run.stdout
                .contains("List the test cases, test conditions and risks behind each test asset"),
            "{run:?}"
        );
    }

    let dir = fixture("matrix");
    for (args, cause) in [
        (&["matrix", "--nope"][..], "--nope"),
        (&["matrix", "--nope", "--help"], "--nope"),
        (&["matrix", "extra"], "extra"),
        (&["matrix", "--config"], "--config"),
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
    let every = graph_with_every_section("checked by hand");
    let skipped = fixture("matrix");
    replace(skipped.path(), TC, "status: stable", "status: bogus");
    let duplicated = fixture("matrix");
    let files = "test_asset_files: [test-assets.tsv, test-assets.tsv]";
    set_sources(duplicated.path(), files);
    for (dir, args, code) in [
        (&every, &["matrix"][..], 0),
        (&skipped, &["matrix"], 2),
        (&duplicated, &["matrix"], 2),
        (&every, &["matrix", "--help"], 0),
    ] {
        let run_in = |locale| {
            let env = ["LC_ALL", "LANG", "LANGUAGE"].map(|key| (key, locale));
            let run = mitodoke_env(dir.path(), args, &env);
            (run.code, run.stdout, run.stderr)
        };
        let c = run_in("C");
        assert_eq!(c.0, Some(code), "{args:?}");
        assert_eq!(run_in("ja_JP.UTF-8"), c, "{args:?}");
        let mut text = c.1 + &c.2;
        for name in ["ケース", "条件", "リスク", "追加"] {
            text = text.replace(name, "");
        }
        assert!(text.is_ascii(), "{args:?}: {text}");
    }
}
