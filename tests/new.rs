//! サブコマンド `new` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。
//! 端末からの実行は疑似端末で作り、識別子のコマンドには、どの実行環境にもある `printf`・`sort`・`sh` などだけを使う。

#[allow(
    dead_code,
    reason = "of the pseudo-terminal helpers, this file uses only the one that passes environment variables"
)]
mod common;

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::{BIN, GENERATED_BY_ENV, Run, fixture, in_pty_env, mitodoke, mitodoke_env, sh};
use serde_json::Value;

const FIXTURE: &str = "new";
const CONFIG: &str = "mitodoke.yaml";

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// `dir` の中の `name` の絶対パス。一時ディレクトリの途中のシンボリックリンクは解いた形にする。
fn absolute(dir: &Path, name: &str) -> String {
    dir.canonicalize().unwrap().join(name).display().to_string()
}

/// 共通の補助で渡せない引数や上限を持つコマンドを実行する。標準入力は空にする。
fn run_command(command: &mut Command) -> Run {
    let output = command.stdin(Stdio::null()).output().unwrap();
    Run {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// 作業ディレクトリの下のファイルとディレクトリを、相対パスの順に並べる。
fn tree(dir: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            out.push(path.strip_prefix(root).unwrap().to_path_buf());
            if path.is_dir() && !path.is_symlink() {
                walk(root, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// `<prefix>-<UUIDv4>` の形の ID か。
fn is_uuid_id(id: &str, prefix: &str) -> bool {
    let Some(uuid) = id.strip_prefix(prefix).and_then(|r| r.strip_prefix('-')) else {
        return false;
    };
    let b = uuid.as_bytes();
    b.len() == 36
        && [8, 13, 18, 23].iter().all(|&i| b[i] == b'-')
        && b.iter()
            .enumerate()
            .all(|(i, c)| [8, 13, 18, 23].contains(&i) || matches!(c, b'0'..=b'9' | b'a'..=b'f'))
        && b[14] == b'4'
        && matches!(b[19], b'8' | b'9' | b'a' | b'b')
}

/// 成功した text 出力の 2 行から ID とパスを取り出す。2 行のほかに何も無いことも確かめる。
fn printed(run: &Run) -> (String, String) {
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(run.stderr, "", "{run:?}");
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{run:?}");
    let id = lines[0].strip_prefix("id: ").expect("line 1 is id:");
    let file = lines[1].strip_prefix("file: ").expect("line 2 is file:");
    (id.to_string(), file.to_string())
}

/// 書いた item の `generated.at` を取り除いた内容と、`at` の値を返す。
fn written(dir: &Path, file: &str) -> (String, String) {
    let content = fs::read_to_string(dir.join(file)).unwrap();
    let at_line = content
        .lines()
        .find(|l| l.starts_with("  at: "))
        .expect("generated.at exists")
        .to_string();
    let at = at_line
        .trim_start_matches("  at: ")
        .trim_matches('"')
        .to_string();
    (content.replace(&at_line, "  at: <at>"), at)
}

/// 拒んだ起票を確かめる。exit code 2、`E_PRECONDITION` の文、作業ディレクトリは変わらない。
fn assert_refused(dir: &Path, args: &[&str], env: &[(&str, &str)], needle: &str) {
    let before = tree(dir);
    let mut json_args = vec!["--json"];
    json_args.extend_from_slice(args);

    let text = mitodoke_env(dir, args, env);
    let json = mitodoke_env(dir, &json_args, env);

    assert_eq!(text.code, Some(2), "{args:?}: {text:?}");
    assert_eq!(text.stdout, "", "{args:?}");
    assert!(text.stderr.starts_with("error: "), "{args:?}: {text:?}");
    assert!(text.stderr.contains(needle), "{args:?}: {}", text.stderr);
    let v = envelope(&json);
    assert_eq!(json.code, Some(2), "{args:?}");
    assert_eq!(v["errors"][0]["code"], "E_PRECONDITION", "{args:?}: {v}");
    assert_eq!(v["command"], "new");
    assert!(v["results"].as_array().unwrap().is_empty());
    assert_eq!(tree(dir), before, "{args:?}");
}

fn by(args: &[&'static str]) -> Vec<&'static str> {
    let at = args.iter().position(|a| *a == "--").unwrap_or(args.len());
    let mut with = args[..at].to_vec();
    with.extend(["--by", "me"]);
    with.extend_from_slice(&args[at..]);
    with
}

#[test]
fn new_writes_item_from_options_and_prints_id_and_file() {
    let dir = fixture(FIXTURE);

    let run = mitodoke(
        dir.path(),
        &[
            "new",
            "requirement",
            "first",
            "docs/requirements",
            "--by",
            "claude-code/x",
            "--",
            "--section",
            "scope",
            "-d",
            "説明: \"q\" \\",
            "--owner=o",
            "--tier",
            "gold",
        ],
    );

    let (id, file) = printed(&run);
    assert!(is_uuid_id(&id, "REQ"), "{id}");
    assert_eq!(file, "docs/requirements/first.md");
    let (content, _) = written(dir.path(), &file);
    assert_eq!(
        content,
        format!(
            "---\nid: \"{id}\"\ntype: requirement\nname: \"first\"\ndescription: \"説明: \\\"q\\\" \\\\\"\n\
             owner: \"o\"\ntier: \"gold\"\nsection: \"scope\"\nstatus: \"stable\"\n\
             generated:\n  by: \"claude-code/x\"\n  at: <at>\n---\n# first\n"
        )
    );
}

#[test]
fn name_option_and_both_value_spellings_set_the_frontmatter() {
    let dir = fixture(FIXTURE);

    let run = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "requirement",
            "named",
            "docs/requirements",
            "--",
            "--name=名前 [a]",
            "--description",
            "説明",
            "--section=123",
            "--status",
            "draft",
        ]),
    );

    let (_, file) = printed(&run);
    let (content, _) = written(dir.path(), &file);
    for line in [
        "name: \"名前 [a]\"\n",
        "description: \"説明\"\n",
        "section: \"123\"\n",
        "status: \"draft\"\n",
        "---\n# 名前 [a]\n",
    ] {
        assert!(content.contains(line), "{line}: {content}");
    }
}

#[test]
fn every_type_including_adr_gets_a_uuid_id_and_the_printed_values_match_the_file() {
    for (type_id, location, prefix, extra) in [
        ("adr", "docs/adr", "ADR", &[][..]),
        (
            "solution",
            "docs/solution",
            "SOL",
            &["--stale-after", "2027-01-01T00:00:00Z"],
        ),
        ("use_case", "docs/use-cases", "UC", &[]),
        (
            "requirement",
            "docs/requirements",
            "REQ",
            &["--section", "scope"],
        ),
        ("design", "docs/design", "DSG", &[]),
        ("quality", "docs/quality", "QA", &[]),
        ("test_plan", "docs/test-plan", "TP", &[]),
        ("infrastructure", "docs/infrastructure", "INF", &[]),
        ("ubiquitous_term", "docs/ubiquitous-language", "UBQ", &[]),
        ("test_condition", "docs/test/cli", "TC", &[]),
        ("test_case", "docs/test/cli", "CASE", &[]),
        (
            "risk",
            "docs/risks",
            "RISK",
            &["--section", "cli", "--quality-characteristic", "security"],
        ),
        ("spec", "docs/specs", "SPEC", &["--reviewer", "r"]),
    ] {
        let dir = fixture(FIXTURE);
        let mut args = vec![
            "new", type_id, "item", location, "--by", "me", "--", "-d", "x",
        ];
        args.extend_from_slice(extra);

        let (id, file) = printed(&mitodoke(dir.path(), &args));

        assert!(is_uuid_id(&id, prefix), "{type_id}: {id}");
        assert_eq!(file, format!("{location}/item.md"));
        let content = fs::read_to_string(dir.path().join(&file)).unwrap();
        assert!(
            content.starts_with(&format!("---\nid: \"{id}\"\ntype: {type_id}\n")),
            "{content}"
        );
    }
}

/// 連番の書式の型 memo を 1 つ起票し、採番した ID を返す。
fn new_memo(dir: &Path, slug: &str) -> String {
    let args = [
        "new",
        "memo",
        slug,
        "docs/memos",
        "--by",
        "me",
        "--",
        "-d",
        "x",
    ];
    printed(&mitodoke(dir, &args)).0
}

fn write_memo(dir: &Path, file: &str, id: &str) {
    let memos = dir.join("docs/memos");
    fs::create_dir_all(&memos).unwrap();
    let content =
        format!("---\nid: \"{id}\"\ntype: memo\nname: \"{file}\"\nstatus: \"stable\"\n---\n");
    fs::write(memos.join(file), content).unwrap();
}

#[test]
fn sequence_format_continues_after_the_largest_existing_number() {
    let empty = fixture(FIXTURE);
    let first = new_memo(empty.path(), "first");
    let second = new_memo(empty.path(), "second");
    let gap = fixture(FIXTURE);
    write_memo(gap.path(), "a.md", "MEMO-001");
    write_memo(gap.path(), "b.md", "MEMO-007");
    let duplicated = fixture(FIXTURE);
    write_memo(duplicated.path(), "a.md", "MEMO-007");
    write_memo(duplicated.path(), "b.md", "MEMO-007");

    assert_eq!((first.as_str(), second.as_str()), ("MEMO-001", "MEMO-002"));
    assert_eq!(new_memo(gap.path(), "next"), "MEMO-008");
    assert_eq!(new_memo(duplicated.path(), "next"), "MEMO-008");
}

#[test]
fn json_result_lists_the_written_file_and_records_the_id_and_config() {
    let dir = fixture(FIXTURE);

    let run = mitodoke(
        dir.path(),
        &[
            "--json",
            "new",
            "adr",
            "decision",
            "docs/adr/",
            "--by",
            "me",
            "--",
            "-d",
            "x",
        ],
    );

    assert_eq!(run.code, Some(0), "{run:?}");
    let v = envelope(&run);
    let result = &v["results"][0]["result"];
    assert_eq!(v["results"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    assert_eq!(v["command"], "new");
    assert_eq!(v["dryRun"], false);
    assert_eq!(
        v["workingDirectory"],
        dir.path().canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(
        v["info"],
        serde_json::json!({"configFile": absolute(dir.path(), CONFIG)})
    );
    assert_eq!(result["items"].as_array().unwrap().len(), 1);
    assert_eq!(result["items"][0]["kind"], "file");
    assert_eq!(result["items"][0]["label"], "docs/adr/decision.md");
    assert_eq!(result["items"][0]["status"], "success");
    assert_eq!(result["changes"][0]["kind"], "add");
    assert_eq!(result["changes"][0]["itemId"], result["items"][0]["id"]);
    let id = result["info"]["id"].as_str().unwrap();
    let content = fs::read_to_string(dir.path().join("docs/adr/decision.md")).unwrap();
    assert!(content.contains(&format!("id: \"{id}\"\n")), "{content}");
}

#[test]
fn location_is_folded_and_compared_by_components_from_the_config_directory() {
    let dir = fixture(FIXTURE);
    for (location, slug) in [("./docs//requirements/", "a"), ("docs/requirements", "b")] {
        let run = mitodoke(
            dir.path(),
            &by(&[
                "new",
                "requirement",
                slug,
                location,
                "--",
                "-d",
                "x",
                "--section",
                "scope",
            ]),
        );
        assert_eq!(printed(&run).1, format!("docs/requirements/{slug}.md"));
    }
    for (location, needle) in [
        (
            "docs/design",
            "is not the location of requirement, docs/requirements",
        ),
        (
            "docs/requirements/sub",
            "is not the location of requirement",
        ),
        ("docs/Requirements", "is not the location of requirement"),
        (
            "docs/../docs/requirements",
            "is not a relative path inside the config directory",
        ),
        (
            "/docs/requirements",
            "is not a relative path inside the config directory",
        ),
        (".", "is not the location of requirement"),
    ] {
        assert_refused(
            dir.path(),
            &by(&[
                "new",
                "requirement",
                "c",
                location,
                "--",
                "-d",
                "x",
                "--section",
                "scope",
            ]),
            &[],
            needle,
        );
    }
}

#[test]
fn location_and_description_decide_acceptance_and_directory_creation() {
    let dir = fixture(FIXTURE);
    let refused = [
        // 置き場所が合わず、ディレクトリも無い。
        (
            &[
                "new",
                "solution",
                "s",
                "docs/nowhere",
                "--",
                "-d",
                "x",
                "--stale-after",
                "2027-01-01T00:00:00Z",
            ][..],
            "is not the location of solution",
        ),
        // 置き場所は合うが description が無く、ディレクトリも無い。
        (
            &[
                "new",
                "solution",
                "s",
                "docs/solution",
                "--",
                "--stale-after",
                "2027-01-01T00:00:00Z",
            ],
            "solution needs `--description`",
        ),
        // テストの型で description が無い。
        (
            &["new", "test_condition", "c", "docs/test/general"],
            "test_condition needs `--description`",
        ),
        // テストの型で docs/test/<区分> の形でない。
        (
            &[
                "new",
                "test_condition",
                "c",
                "docs/requirements",
                "--",
                "-d",
                "x",
            ],
            "is not docs/test/<category>",
        ),
        (
            &["new", "test_case", "c", "docs/test", "--", "-d", "x"],
            "is not docs/test/<category>",
        ),
        (
            &[
                "new",
                "test_case",
                "c",
                "docs/test/cli/sub",
                "--",
                "-d",
                "x",
            ],
            "is not docs/test/<category>",
        ),
        // 区分が設定に無い。
        (
            &[
                "new",
                "test_case",
                "c",
                "docs/test/unknown",
                "--",
                "-d",
                "x",
            ],
            "is not docs/test/<category>",
        ),
    ];
    for (args, needle) in refused {
        assert!(!dir.path().join("docs/solution").exists());
        assert_refused(dir.path(), &by(args), &[], needle);
    }
    fs::create_dir_all(dir.path().join("docs/test/general")).unwrap();
    for (args, file) in [
        // ディレクトリがあり、合う。
        (
            &[
                "new",
                "test_condition",
                "c",
                "docs/test/general",
                "--",
                "-d",
                "x",
            ][..],
            "docs/test/general/c.md",
        ),
        (
            &[
                "new",
                "requirement",
                "r",
                "docs/requirements",
                "--",
                "-d",
                "x",
                "--section",
                "scope",
            ],
            "docs/requirements/r.md",
        ),
        // ディレクトリを作って起票する。
        (
            &["new", "test_case", "c", "docs/test/cli", "--", "-d", "x"],
            "docs/test/cli/c.md",
        ),
        (
            &[
                "new",
                "solution",
                "s",
                "docs/solution",
                "--",
                "-d",
                "x",
                "--stale-after",
                "2027-01-01T00:00:00Z",
            ],
            "docs/solution/s.md",
        ),
    ] {
        assert_eq!(
            printed(&mitodoke(dir.path(), &by(args))).1,
            file,
            "{args:?}"
        );
        assert!(dir.path().join(file).is_file());
    }
}

#[test]
fn type_without_location_is_placed_inside_the_scan_root_outside_other_locations() {
    let dir = fixture(FIXTURE);

    for (slug, location, file) in [
        ("n1", "docs/notes", "docs/notes/n1.md"),
        ("n2", "./docs/notes/deep/", "docs/notes/deep/n2.md"),
        ("n3", "docs", "docs/n3.md"),
    ] {
        let run = mitodoke(
            dir.path(),
            &by(&["new", "note", slug, location, "--", "-d", "x"]),
        );
        let (id, printed_file) = printed(&run);
        assert!(is_uuid_id(&id, "NOTE"), "{id}");
        assert_eq!(printed_file, file);
        assert!(written(dir.path(), file).0.contains("type: note\n"));
    }
    for (location, needle) in [
        (
            "notes",
            "location `notes` is outside the scanned directory docs",
        ),
        (
            "docs/requirements",
            "location `docs/requirements` is inside the location of requirement",
        ),
        (
            "docs/requirements/sub",
            "location `docs/requirements/sub` is inside the location of requirement",
        ),
        (
            "docs/test",
            "location `docs/test` is inside docs/test, which holds only test items",
        ),
        (
            "docs/test/cli",
            "location `docs/test/cli` is inside docs/test",
        ),
    ] {
        assert_refused(
            dir.path(),
            &by(&["new", "note", "n", location, "--", "-d", "x"]),
            &[],
            needle,
        );
    }
}

#[test]
fn type_name_takes_the_hyphenated_id_and_the_lowercase_prefix() {
    let dir = fixture(FIXTURE);

    for (type_name, slug, location, prefix, type_id, extra) in [
        (
            "test-case",
            "c1",
            "docs/test/cli",
            "CASE",
            "test_case",
            &[][..],
        ),
        ("case", "c2", "docs/test/cli", "CASE", "test_case", &[]),
        ("test_case", "c3", "docs/test/cli", "CASE", "test_case", &[]),
        ("tc", "t1", "docs/test/cli", "TC", "test_condition", &[]),
        (
            "req",
            "r1",
            "docs/requirements",
            "REQ",
            "requirement",
            &["--section", "scope"],
        ),
        ("use-case", "u1", "docs/use-cases", "UC", "use_case", &[]),
    ] {
        let mut args = by(&["new", type_name, slug, location, "--", "-d", "x"]);
        args.extend_from_slice(extra);
        let run = mitodoke(dir.path(), &args);
        let (id, file) = printed(&run);
        assert!(is_uuid_id(&id, prefix), "{type_name}: {id}");
        assert_eq!(file, format!("{location}/{slug}.md"));
        let (content, _) = written(dir.path(), &file);
        assert!(content.contains(&format!("type: {type_id}\n")), "{content}");
    }
    assert_refused(
        dir.path(),
        &by(&["new", "req", "r", "docs/design", "--", "-d", "x"]),
        &[],
        "location `docs/design` is not the location of requirement, docs/requirements",
    );
    for type_name in ["REQ", "Requirement", "testcase", "nosuch"] {
        assert_refused(
            dir.path(),
            &by(&["new", type_name, "n", "docs/x", "--", "-d", "x"]),
            &[],
            &format!("`{type_name}` is not a type of the model"),
        );
    }
}

#[test]
fn lists_and_relations_are_written_as_block_sequences() {
    let dir = fixture(FIXTURE);
    let upstream = "REQ-00000000-0000-4000-8000-000000000001";

    let requirement = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "requirement",
            "listed",
            "docs/requirements",
            "--",
            "-d",
            "x",
            "--tags",
            "a",
            "b c",
            "--section",
            "scope",
            "--tags=-d",
            "--tier",
            "q\"x\\y",
        ]),
    );
    let spec = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "spec",
            "linked",
            "docs/specs",
            "--",
            "-d",
            "x",
            "--reviewer",
            "r",
            "--specifies",
            upstream,
            "--specifies",
            "REQ-missing",
        ]),
    );
    let checklist = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "checklist",
            "steps",
            "docs/checklists",
            "--",
            "-d",
            "x",
            "--steps",
            "one",
            "two",
        ]),
    );

    let (id, file) = printed(&requirement);
    assert_eq!(
        written(dir.path(), &file).0,
        format!(
            "---\nid: \"{id}\"\ntype: requirement\nname: \"listed\"\ndescription: \"x\"\n\
             tier: \"q\\\"x\\\\y\"\ntags:\n  - \"a\"\n  - \"b c\"\n  - \"-d\"\nsection: \"scope\"\n\
             status: \"stable\"\ngenerated:\n  by: \"me\"\n  at: <at>\n---\n# listed\n"
        )
    );
    let (id, file) = printed(&spec);
    assert_eq!(
        written(dir.path(), &file).0,
        format!(
            "---\nid: \"{id}\"\ntype: spec\nname: \"linked\"\ndescription: \"x\"\nreviewer: \"r\"\n\
             status: \"stable\"\nspecifies:\n  - \"{upstream}\"\n  - \"REQ-missing\"\n\
             generated:\n  by: \"me\"\n  at: <at>\n---\n# linked\n"
        )
    );
    let (_, file) = printed(&checklist);
    assert!(
        written(dir.path(), &file)
            .0
            .contains("steps:\n  - \"one\"\n  - \"two\"\n"),
    );
    assert_refused(
        dir.path(),
        &by(&[
            "new",
            "checklist",
            "none",
            "docs/checklists",
            "--",
            "-d",
            "x",
        ]),
        &[],
        "checklist needs `--steps`",
    );
}

#[test]
fn id_option_sets_the_id_and_taken_or_invalid_ids_are_refused() {
    let dir = fixture(FIXTURE);

    let run = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "requirement",
            "given",
            "docs/requirements",
            "--",
            "-d",
            "x",
            "--section",
            "scope",
            "--id",
            "REQ-given",
        ]),
    );

    assert_eq!(
        printed(&run),
        (
            "REQ-given".to_string(),
            "docs/requirements/given.md".to_string()
        )
    );
    for (id, needle) in [
        ("a b", "Invalid item ID 'a b'".to_string()),
        (
            "REQ-given",
            format!(
                "identifier REQ-given is already used by {}",
                absolute(dir.path(), "docs/requirements/given.md")
            ),
        ),
        (
            "REQ-00000000-0000-4000-8000-000000000001",
            format!(
                "identifier REQ-00000000-0000-4000-8000-000000000001 is already used by {}",
                absolute(dir.path(), "docs/requirements/existing.md")
            ),
        ),
    ] {
        assert_refused(
            dir.path(),
            &by(&[
                "new",
                "requirement",
                "other",
                "docs/requirements",
                "--",
                "-d",
                "x",
                "--section",
                "scope",
                "--id",
                id,
            ]),
            &[],
            &needle,
        );
    }
}

#[test]
fn numbered_id_taken_by_an_item_of_another_type_is_refused() {
    let dir = fixture(FIXTURE);
    fs::write(
        dir.path().join("docs/requirements/fake.md"),
        "---\nid: \"MEMO-001\"\ntype: requirement\nname: \"f\"\ndescription: \"d\"\n\
         section: scope\nstatus: stable\n---\n# f\n",
    )
    .unwrap();

    assert_refused(
        dir.path(),
        &by(&["new", "memo", "m1", "docs/memos", "--", "-d", "x"]),
        &[],
        &format!(
            "identifier MEMO-001 is already used by {}",
            absolute(dir.path(), "docs/requirements/fake.md")
        ),
    );
    assert!(!dir.path().join("docs/memos").exists());
}

#[test]
fn template_syntax_in_values_is_written_as_typed_and_reads_back() {
    let dir = fixture(FIXTURE);
    let tricky = "a {% raw %}{{ x }}{# y #}{%- endraw -%} \"q\" \\ } {";

    let run = mitodoke(
        dir.path(),
        &[
            "new",
            "requirement",
            "tricky",
            "docs/requirements",
            "--by",
            "human:{% endraw %}{{ id }}",
            "--",
            "--name",
            tricky,
            "-d",
            &format!("d {tricky}"),
            "--owner",
            tricky,
            "--tags",
            tricky,
            "{%",
            "--section",
            "scope",
        ],
    );

    let (_, file) = printed(&run);
    let content = fs::read_to_string(dir.path().join(&file)).unwrap();
    let yaml = content
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(front, body)| {
            assert_eq!(body, format!("# {tricky}\n"));
            front
        })
        .unwrap();
    let front: serde_yaml::Value = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(front["name"].as_str(), Some(tricky));
    assert_eq!(
        front["description"].as_str(),
        Some(format!("d {tricky}").as_str())
    );
    assert_eq!(front["owner"].as_str(), Some(tricky));
    assert_eq!(front["tags"][0].as_str(), Some(tricky));
    assert_eq!(front["tags"][1].as_str(), Some("{%"));
    assert_eq!(
        front["generated"]["by"].as_str(),
        Some("human:{% endraw %}{{ id }}")
    );
    assert_refused(
        dir.path(),
        &by(&[
            "new",
            "spec",
            "s",
            "docs/specs",
            "--",
            "-d",
            "x",
            "--reviewer",
            "r",
            "--specifies",
            "{% raw %}",
        ]),
        &[],
        "`--specifies` has `{% raw %}`, which is not an item ID",
    );
}

#[test]
fn slug_classes_and_existing_output_decide_the_file_name() {
    let dir = fixture(FIXTURE);
    let mut expected = tree(dir.path());
    for slug in ["plain-1", "edge-", "index-of"] {
        let run = mitodoke(
            dir.path(),
            &by(&["new", "design", slug, "docs/design", "--", "-d", "x"]),
        );
        assert_eq!(printed(&run).1, format!("docs/design/{slug}.md"));
    }
    expected.extend(
        [
            "docs/design",
            "docs/design/edge-.md",
            "docs/design/index-of.md",
            "docs/design/plain-1.md",
        ]
        .map(PathBuf::from),
    );
    expected.sort();
    assert_eq!(tree(dir.path()), expected);
    for slug in ["", "a b", "a/b", "Upper", "under_score", "dot.md"] {
        assert_refused(
            dir.path(),
            &by(&["new", "design", slug, "docs/design", "--", "-d", "x"]),
            &[],
            "is not made of lowercase letters",
        );
    }
    assert_refused(
        dir.path(),
        &by(&["new", "design", "index", "docs/design", "--", "-d", "x"]),
        &[],
        "slug `index`",
    );
    let existing = dir.path().join("docs/requirements/existing.md");
    let before = fs::read_to_string(&existing).unwrap();
    assert_refused(
        dir.path(),
        &by(&[
            "new",
            "requirement",
            "existing",
            "docs/requirements",
            "--",
            "-d",
            "x",
            "--section",
            "scope",
        ]),
        &[],
        "existing.md already exists; new does not overwrite it",
    );
    assert_eq!(fs::read_to_string(&existing).unwrap(), before);
}

#[test]
fn missing_section_stale_after_and_quality_characteristic_follow_the_type() {
    let dir = fixture(FIXTURE);
    for (args, needle) in [
        (
            &[
                "new",
                "requirement",
                "a",
                "docs/requirements",
                "--",
                "-d",
                "x",
            ][..],
            "requirement needs `--section`",
        ),
        (
            &[
                "new",
                "risk",
                "a",
                "docs/risks",
                "--",
                "-d",
                "x",
                "--quality-characteristic",
                "security",
            ],
            "risk needs `--section`",
        ),
        (
            &["new", "solution", "a", "docs/solution", "--", "-d", "x"],
            "solution needs `--stale-after`",
        ),
        (
            &[
                "new",
                "risk",
                "a",
                "docs/risks",
                "--",
                "-d",
                "x",
                "--section",
                "cli",
            ],
            "risk needs `--quality-characteristic`",
        ),
        (
            &["new", "spec", "a", "docs/specs", "--", "-d", "x"],
            "spec needs `--reviewer`",
        ),
    ] {
        assert_refused(dir.path(), &by(args), &[], needle);
    }
    for args in [
        &[
            "new",
            "requirement",
            "b",
            "docs/requirements",
            "--",
            "-d",
            "x",
            "--section",
            "scope",
        ][..],
        &[
            "new",
            "solution",
            "b",
            "docs/solution",
            "--",
            "-d",
            "x",
            "--stale-after",
            "2027-01-01T00:00:00+09:00",
        ],
        &[
            "new",
            "risk",
            "b",
            "docs/risks",
            "--",
            "-d",
            "x",
            "--section",
            "cli",
            "--quality-characteristic",
            "security",
        ],
        &["new", "design", "b", "docs/design", "--", "-d", "x"],
    ] {
        printed(&mitodoke(dir.path(), &by(args)));
    }
}

#[test]
fn options_after_the_separator_are_refused_by_class() {
    let dir = fixture(FIXTURE);
    let base = [
        "new",
        "requirement",
        "a",
        "docs/requirements",
        "--by",
        "me",
        "--",
        "-d",
        "x",
        "--section",
        "scope",
    ];
    for (extra, needle) in [
        (
            &["--nosuch", "v"][..],
            "`--nosuch` is not a field of requirement",
        ),
        (&["--type", "v"], "`--type` is not a field"),
        (&["--generated", "v"], "`--generated` is not a field"),
        (&["--verified", "v"], "`--verified` is not a field"),
        (&["--json"], "`--json` is not a field"),
        (&["--help"], "`--help` is not a field"),
        (&["--by", "x"], "`--by` is not a field"),
        (&["--config", "x"], "`--config` is not a field"),
        (
            &["--section", "scope"],
            "`--section` is given more than once",
        ),
        (
            &["--description", "y"],
            "`--description` is given more than once",
        ),
        (
            &["--id", "a", "--id", "b"],
            "`--id` is given more than once",
        ),
        (&["--tags"], "`--tags` needs a value"),
        (&["--tags", "a", "--tags="], "`--tags` has an empty value"),
        (&["--tags=a", "b"], "`b` after -- is not an option"),
        (
            &["--derives-from", "UC-1", "UC 2"],
            "`--derives-from` has `UC 2`, which is not an item ID",
        ),
        (&["--owner"], "`--owner` needs a value"),
        (&["--owner="], "`--owner` has an empty value"),
        (
            &["--owner", "a\nb"],
            "`--owner` has a line break or a control character",
        ),
        (
            &["--owner", "a\rb"],
            "`--owner` has a line break or a control character",
        ),
        (
            &["--tags", "a", "b\u{2028}c"],
            "`--tags` has a line break or a control character",
        ),
        (
            &["--name", "a\u{feff}b"],
            "`--name` has a line break or a control character",
        ),
        (
            &["--tier", "bronze"],
            "`--tier` has `bronze`; use one of: gold, silver",
        ),
        (&["stray"], "`stray` after -- is not an option"),
    ] {
        let mut args = base.to_vec();
        args.extend_from_slice(extra);
        assert_refused(dir.path(), &args, &[], needle);
    }
    let mut stale = vec![
        "new",
        "solution",
        "s",
        "docs/solution",
        "--by",
        "me",
        "--",
        "-d",
        "x",
        "--stale-after",
    ];
    for value in ["2027-01-01", "tomorrow"] {
        stale.push(value);
        assert_refused(dir.path(), &stale, &[], "which is not a timestamp");
        stale.pop();
    }
    assert!(!dir.path().join("docs/solution").exists());
}

#[test]
fn argument_errors_before_the_separator_are_input_errors() {
    let dir = fixture(FIXTURE);
    for (args, cause) in [
        (
            &["new", "requirement", "a", "--", "-d", "x"][..],
            "<location>",
        ),
        (
            &[
                "new",
                "requirement",
                "a",
                "docs/requirements",
                "extra",
                "--",
                "-d",
                "x",
            ],
            "[-- options]",
        ),
        (
            &[
                "new",
                "requirement",
                "a",
                "docs/requirements",
                "--nope",
                "--",
                "-d",
                "x",
            ],
            "'--nope'",
        ),
        (
            &["new", "requirement", "a", "docs/requirements", "-d", "x"],
            "'-d'",
        ),
        (
            &["new", "design", "-edge", "docs/design", "--", "-d", "x"],
            "'-edge'",
        ),
        (
            &["new", "design", "a", "docs/design", "--by"],
            "'--by <by>'",
        ),
        (
            &[
                "new",
                "requirement",
                "a",
                "docs/requirements",
                "--by",
                "a",
                "--by",
                "b",
                "--",
                "-d",
                "x",
            ],
            "--by is given more than once",
        ),
    ] {
        let before = tree(dir.path());
        let text = mitodoke(dir.path(), args);
        let mut json_args = vec!["--json"];
        json_args.extend_from_slice(args);
        let json = mitodoke(dir.path(), &json_args);

        assert_eq!(text.code, Some(2), "{args:?}");
        assert!(
            text.stdout.is_empty() && text.stderr.starts_with("error: "),
            "{text:?}"
        );
        assert!(text.stderr.contains(cause), "{args:?}: {text:?}");
        let v = envelope(&json);
        assert_eq!(json.code, Some(2), "{args:?}");
        assert_eq!(v["errors"][0]["code"], "E_INPUT", "{args:?}");
        assert!(v["results"].as_array().unwrap().is_empty(), "{args:?}: {v}");
        assert_eq!(tree(dir.path()), before);
    }
    // `--` の後の --json はエンベロープを選ばない。
    let after = mitodoke(dir.path(), &["new", "requirement", "a", "--", "--json"]);
    assert_eq!(after.code, Some(2));
    assert!(
        after.stdout.is_empty() && after.stderr.starts_with("error: "),
        "{after:?}"
    );
}

#[test]
fn json_argument_errors_name_the_argument_in_detail() {
    let dir = fixture(FIXTURE);
    for (args, argument) in [
        (
            &[
                "--json",
                "new",
                "design",
                "a",
                "docs/design",
                "extra",
                "--",
                "-d",
                "x",
            ][..],
            "options",
        ),
        (
            &["--json", "new", "design", "a", "--", "-d", "x"],
            "location",
        ),
    ] {
        let v = envelope(&mitodoke(dir.path(), args));
        assert_eq!(
            v["errors"][0]["detail"]["argument"], argument,
            "{args:?}: {v}"
        );
    }
}

#[test]
fn written_items_conform_to_the_frontmatter_contracts_of_check() {
    let contracts = [
        "malformed_frontmatter",
        "invalid_okf_key",
        "okf_constraint_violation",
    ];
    let dir = fixture(FIXTURE);
    let mut files = Vec::new();
    for (type_id, location, by, extra) in [
        (
            "requirement",
            "docs/requirements",
            "me",
            &[
                "--section",
                "scope",
                "--owner",
                "a: b",
                "--tier",
                "gold",
                "--tags",
                "x",
                "y",
                "--derives-from",
                "UC-00000000-0000-4000-8000-000000000001",
            ][..],
        ),
        (
            "solution",
            "docs/solution",
            "human:alice",
            &["--stale-after", "2027-01-01T00:00:00Z"],
        ),
        (
            "risk",
            "docs/risks",
            "a\tb",
            &["--section", "cli", "--quality-characteristic", "security"],
        ),
        ("test_case", "docs/test/cli", " ", &[]),
        ("adr", "docs/adr", "{{ x }}", &[]),
        ("spec", "docs/specs", "a b", &["--reviewer", "r"]),
        ("memo", "docs/memos", "なんでも 1.0", &[]),
    ] {
        let mut args = vec![
            "new", type_id, "item", location, "--by", by, "--", "-d", "x",
        ];
        args.extend_from_slice(extra);
        files.push(printed(&mitodoke(dir.path(), &args)).1);
    }

    let run = mitodoke(dir.path(), &["--json", "check"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let v = envelope(&run);
    let items = v["results"][0]["result"]["items"].as_array().unwrap();
    let violated = |file: &str| -> Vec<&str> {
        let of_file = items.iter().filter(|i| i["info"]["file"] == file);
        let kinds = of_file.map(|i| i["kind"].as_str().unwrap());
        kinds.filter(|kind| contracts.contains(kind)).collect()
    };
    for file in &files {
        assert_eq!(violated(file), [""; 0], "{file}");
    }
    // item を調べた実行であることを、generated を持たない既存の item の違反で確かめる。
    let existing = "docs/requirements/existing.md";
    assert_eq!(violated(existing), ["okf_constraint_violation"]);
    assert!(!v.to_string().contains("unreadable_file"), "{v}");
}

#[test]
fn generated_by_source_is_chosen_by_presence_in_order() {
    let dir = fixture(FIXTURE);
    let args = |slug: &'static str, flag: Option<&'static str>| {
        let mut a = vec!["--json", "new", "design", slug, "docs/design"];
        if let Some(v) = flag {
            a.extend(["--by", v]);
        }
        a.extend(["--", "-d", "x"]);
        a
    };
    let by_of = |file: &str| {
        let content = fs::read_to_string(dir.path().join(file)).unwrap();
        content
            .lines()
            .find(|l| l.starts_with("  by: "))
            .unwrap()
            .to_string()
    };

    let flag = mitodoke_env(
        dir.path(),
        &args("flag", Some("flag")),
        &[(GENERATED_BY_ENV, "env")],
    );
    let env = mitodoke_env(dir.path(), &args("env", None), &[(GENERATED_BY_ENV, "env")]);
    let flag_over_empty_env = mitodoke_env(
        dir.path(),
        &args("over", Some("x")),
        &[(GENERATED_BY_ENV, "")],
    );

    assert_eq!(flag.code, Some(0), "{flag:?}");
    assert_eq!(by_of("docs/design/flag.md"), "  by: \"flag\"");
    assert!(envelope(&flag)["info"].get("generatedByEnv").is_none());
    assert_eq!(env.code, Some(0), "{env:?}");
    assert_eq!(by_of("docs/design/env.md"), "  by: \"env\"");
    assert_eq!(envelope(&env)["info"]["generatedByEnv"], "env");
    assert_eq!(flag_over_empty_env.code, Some(0));
    assert_eq!(by_of("docs/design/over.md"), "  by: \"x\"");
    assert_refused(
        dir.path(),
        &[
            "new",
            "design",
            "a",
            "docs/design",
            "--by",
            "",
            "--",
            "-d",
            "x",
        ],
        &[(GENERATED_BY_ENV, "env")],
        "generated.by from --by is empty",
    );
    assert_refused(
        dir.path(),
        &["new", "design", "a", "docs/design", "--", "-d", "x"],
        &[(GENERATED_BY_ENV, "")],
        "generated.by from MITODOKE_GENERATED_BY is empty",
    );
}

#[test]
fn generated_by_rejects_only_empty_quote_backslash_and_line_breaks() {
    let dir = fixture(FIXTURE);
    for (value, needle) in [
        ("", "is empty"),
        ("a\"b", "has a double quote"),
        ("a\\b", "has a double quote, a backslash"),
        ("a\nb", "a line break"),
        ("a\rb", "a line break"),
    ] {
        assert_refused(
            dir.path(),
            &[
                "new",
                "design",
                "a",
                "docs/design",
                "--by",
                value,
                "--",
                "-d",
                "x",
            ],
            &[],
            needle,
        );
    }
    for (slug, value) in [
        ("human", "human:alice"),
        ("agent", "claude-code/claude-opus-5-5"),
        ("slash", "a/b"),
        ("space", "a b"),
        ("blank", " "),
        ("free", "なんでも 1.0"),
    ] {
        let run = mitodoke(
            dir.path(),
            &[
                "new",
                "design",
                slug,
                "docs/design",
                "--by",
                value,
                "--",
                "-d",
                "x",
            ],
        );
        let (_, file) = printed(&run);
        let content = fs::read_to_string(dir.path().join(file)).unwrap();
        assert!(
            content.contains(&format!("generated:\n  by: \"{value}\"\n  at: \"")),
            "{content}"
        );
    }
    let run = mitodoke(
        dir.path(),
        &[
            "new",
            "design",
            "tab",
            "docs/design",
            "--by",
            "a\tb\u{1}c",
            "--",
            "-d",
            "x",
        ],
    );
    let (_, file) = printed(&run);
    let content = fs::read_to_string(dir.path().join(file)).unwrap();
    assert!(
        content.contains("generated:\n  by: \"a\\tb\\u0001c\"\n  at: \""),
        "{content}"
    );
}

#[test]
fn by_that_is_not_utf8_is_an_input_error() {
    let dir = fixture(FIXTURE);
    let before = tree(dir.path());
    for json in [false, true] {
        let mut command = Command::new(BIN);
        command.current_dir(dir.path());
        if json {
            command.arg("--json");
        }

        // 環境変数に使える値を置き、使えない --by を飛ばして環境変数を選ばないことも確かめる。
        let run = run_command(
            command
                .args(["new", "design", "a", "docs/design", "--by"])
                .arg(OsStr::from_bytes(b"a\xff"))
                .args(["--", "-d", "x"])
                .env(GENERATED_BY_ENV, "env"),
        );

        assert_eq!(run.code, Some(2), "{run:?}");
        let message = if json {
            let v = envelope(&run);
            assert_eq!(v["errors"][0]["code"], "E_INPUT", "{v}");
            assert_eq!(v["errors"][0]["detail"]["argument"], "by", "{v}");
            v["errors"][0]["message"].as_str().unwrap().to_string()
        } else {
            assert_eq!(run.stdout, "", "{run:?}");
            run.stderr
        };
        assert!(message.contains("--by"), "{message}");
        assert_eq!(tree(dir.path()), before);
    }
}

#[test]
fn environment_variable_that_is_not_utf8_is_refused_even_on_a_terminal() {
    let dir = fixture(FIXTURE);
    let before = tree(dir.path());
    // 補助が渡せる環境変数は UTF-8 だけなので、シェルの中で UTF-8 でない値を置く。
    let script = format!("{GENERATED_BY_ENV}=$(printf 'a\\377') exec \"$0\" \"$@\"");
    let args = ["new", "design", "a", "docs/design", "--", "-d", "x"];

    let text = in_pty_env(
        &sh(),
        &[&["-c", &script, BIN][..], &args].concat(),
        dir.path(),
        &[],
    );
    let json = in_pty_env(
        &sh(),
        &[&["-c", &script, BIN, "--json"][..], &args].concat(),
        dir.path(),
        &[],
    );

    assert_eq!(text.code, Some(2), "{text:?}");
    assert!(
        text.stderr.contains("MITODOKE_GENERATED_BY is not UTF-8"),
        "{text:?}"
    );
    let v = envelope(&json);
    assert_eq!(json.code, Some(2), "{json:?}");
    assert_eq!(v["errors"][0]["code"], "E_PRECONDITION", "{v}");
    assert!(v["info"].get("generatedByEnv").is_none(), "{v}");
    assert!(v["info"].get("humanId").is_none(), "{v}");
    assert_eq!(tree(dir.path()), before);
}

#[test]
fn without_by_or_env_a_run_outside_a_terminal_is_refused_even_with_override_variables() {
    let dir = fixture(FIXTURE);
    for env in [
        &[][..],
        &[("SARA_VERIFY_TTY", "1"), ("MITODOKE_VERIFY_TTY", "1")],
    ] {
        assert_refused(
            dir.path(),
            &["new", "design", "a", "docs/design", "--", "-d", "x"],
            env,
            "generated.by needs --by or MITODOKE_GENERATED_BY when stdin and stdout are not both a terminal",
        );
    }
}

#[test]
fn only_stdin_or_only_stdout_on_a_terminal_is_refused() {
    let dir = fixture(FIXTURE);
    let before = tree(dir.path());
    for redirect in ["</dev/null", ">/dev/null"] {
        let script =
            format!("\"$0\" new design a docs/design -- -d x {redirect}; echo \"exit=$?\"");

        let run = in_pty_env(&sh(), &["-c", &script, BIN], dir.path(), &[]);

        assert!(run.stdout.contains("exit=2"), "{redirect}: {run:?}");
        assert!(
            run.stderr.contains("generated.by needs --by or MITODOKE_GENERATED_BY when stdin and stdout are not both a terminal"),
            "{redirect}: {run:?}"
        );
        assert_eq!(tree(dir.path()), before, "{redirect}");
    }
}

#[test]
fn environment_variable_is_chosen_over_the_human_id_even_on_a_terminal() {
    let dir = fixture(FIXTURE);
    let args = [
        "--json",
        "new",
        "design",
        "env",
        "docs/design",
        "--",
        "-d",
        "x",
    ];

    let run = in_pty_env(
        Path::new(BIN),
        &args,
        dir.path(),
        &[(GENERATED_BY_ENV, "env")],
    );

    let v = envelope(&run);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(v["info"]["generatedByEnv"], "env");
    assert!(v["info"].get("humanId").is_none(), "{v}");
    let content = fs::read_to_string(dir.path().join("docs/design/env.md")).unwrap();
    assert!(content.contains("generated:\n  by: \"env\"\n"), "{content}");
    let before = tree(dir.path());
    let empty = in_pty_env(
        Path::new(BIN),
        &[
            "--json",
            "new",
            "design",
            "empty",
            "docs/design",
            "--",
            "-d",
            "x",
        ],
        dir.path(),
        &[(GENERATED_BY_ENV, "")],
    );
    let v = envelope(&empty);
    assert_eq!(empty.code, Some(2), "{empty:?}");
    assert_eq!(v["errors"][0]["code"], "E_PRECONDITION");
    assert!(
        v["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("from MITODOKE_GENERATED_BY is empty")
    );
    assert!(v["info"].get("humanId").is_none(), "{v}");
    assert_eq!(tree(dir.path()), before);
}

/// 疑似端末で `--json` の new を実行し、エンベロープを返す。
fn new_in_terminal(dir: &Path, slug: &str) -> (Run, Value) {
    let run = in_pty_env(
        Path::new(BIN),
        &[
            "--json",
            "new",
            "design",
            slug,
            "docs/design",
            "--",
            "-d",
            "x",
        ],
        dir,
        &[],
    );
    let v = envelope(&run);
    (run, v)
}

fn set_command(dir: &Path, stages: &str) {
    let path = dir.join(CONFIG);
    let config = fs::read_to_string(&path).unwrap();
    let at = config.find("human_id_command:").unwrap();
    fs::write(&path, format!("{}{stages}", &config[..at])).unwrap();
}

#[test]
fn terminal_run_without_by_or_env_writes_the_human_id_and_records_it() {
    let dir = fixture(FIXTURE);

    let (run, v) = new_in_terminal(dir.path(), "human");

    assert_eq!(run.code, Some(0), "{run:?}");
    let content = fs::read_to_string(dir.path().join("docs/design/human.md")).unwrap();
    assert!(
        content.contains("generated:\n  by: \"human:alice\"\n"),
        "{content}"
    );
    assert_eq!(v["info"]["humanId"], "human:alice");
    assert!(v["info"].get("generatedByEnv").is_none());
    let text = in_pty_env(
        Path::new(BIN),
        &["new", "design", "text", "docs/design", "--", "-d", "x"],
        dir.path(),
        &[],
    );
    let lines: Vec<&str> = text
        .stdout
        .split("\r\n")
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(lines.len(), 2, "{text:?}");
    assert!(
        lines[0].starts_with("id: DSG-") && lines[1] == "file: docs/design/text.md",
        "{text:?}"
    );
}

#[test]
fn rejected_or_failed_id_command_writes_nothing_and_records_no_id() {
    for (stages, code, needle) in [
        (
            "human_id_command:\n  - {command: printf, args: ['a\\n\\n']}\n",
            "E_PRECONDITION",
            "printed more than one line",
        ),
        (
            "human_id_command:\n  - {command: printf, args: ['']}\n",
            "E_PRECONDITION",
            "printed an empty ID",
        ),
        (
            "human_id_command:\n  - {command: printf, args: ['a\"b']}\n",
            "E_PRECONDITION",
            "a double quote or a backslash",
        ),
        (
            "human_id_command:\n  - {command: sh, args: [-c, 'echo alice; exit 3']}\n",
            "E_IO",
            "exited with status 3",
        ),
        (
            "human_id_command:\n  - {command: mitodoke-no-such-command}\n",
            "E_IO",
            "cannot run the human ID command",
        ),
        ("", "E_PRECONDITION", "does not set human_id_command"),
    ] {
        let dir = fixture(FIXTURE);
        set_command(dir.path(), stages);
        let before = tree(dir.path());

        let (run, v) = new_in_terminal(dir.path(), "a");

        assert_eq!(run.code, Some(2), "{stages}: {run:?}");
        assert_eq!(v["errors"][0]["code"], code, "{stages}: {v}");
        assert!(
            v["errors"][0]["message"].as_str().unwrap().contains(needle),
            "{v}"
        );
        assert!(v["info"].get("humanId").is_none(), "{v}");
        assert_eq!(tree(dir.path()), before, "{stages}");
    }
}

#[test]
fn id_command_stages_are_piped_in_the_working_directory() {
    let root = fixture(FIXTURE);
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("marker"), "").unwrap();
    set_command(
        root.path(),
        "human_id_command:\n  - {command: printf, args: ['%s\\n', bob, alice]}\n  - {command: sort}\n  - {command: sh, args: [-c, 'head -n 1; test -f marker']}\n",
    );
    let config = root.path().join(CONFIG);

    let run = in_pty_env(
        Path::new(BIN),
        &[
            "--json",
            "--config",
            config.to_str().unwrap(),
            "new",
            "design",
            "piped",
            "docs/design",
            "--",
            "-d",
            "x",
        ],
        work.path(),
        &[],
    );

    let v = envelope(&run);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(v["info"]["humanId"], "human:alice");
    assert!(root.path().join("docs/design/piped.md").is_file());
}

#[test]
fn generated_at_uses_the_local_offset_to_seconds() {
    for (tz, offset) in [("JST-9", "+09:00"), ("EST5", "-05:00"), ("UTC0", "+00:00")] {
        let dir = fixture(FIXTURE);

        let run = mitodoke_env(
            dir.path(),
            &[
                "new",
                "design",
                "a",
                "docs/design",
                "--by",
                "me",
                "--",
                "-d",
                "x",
            ],
            &[("TZ", tz)],
        );

        let (_, file) = printed(&run);
        let (_, at) = written(dir.path(), &file);
        assert_eq!(at.len(), 25, "{tz}: {at}");
        assert!(at.ends_with(offset), "{tz}: {at}");
        assert_eq!(at.as_bytes()[10], b'T');
    }
}

#[test]
fn config_option_reads_the_location_from_the_config_directory() {
    let root = fixture(FIXTURE);
    let work = tempfile::tempdir().unwrap();
    let name = root.path().file_name().unwrap().to_str().unwrap();
    let relative = format!("../{name}/{CONFIG}");
    assert_eq!(root.path().parent(), work.path().parent());

    let run = mitodoke(
        work.path(),
        &[
            "--json",
            "--config",
            &relative,
            "new",
            "design",
            "a",
            "docs/design",
            "--by",
            "me",
            "--",
            "-d",
            "x",
        ],
    );

    assert_eq!(run.code, Some(0), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["info"]["configFile"], absolute(root.path(), CONFIG));
    assert_eq!(
        v["results"][0]["result"]["items"][0]["label"],
        "docs/design/a.md"
    );
    assert!(root.path().join("docs/design/a.md").is_file());
    assert!(tree(work.path()).is_empty());
    for config in [&[][..], &["--config", "nosuch.yaml"]] {
        let args = by(&[
            "--json",
            "new",
            "design",
            "a",
            "docs/design",
            "--",
            "-d",
            "x",
        ]);
        let missing = mitodoke(work.path(), &[config, &args].concat());
        let v = envelope(&missing);
        assert_eq!(missing.code, Some(2), "{config:?}");
        assert_eq!(v["errors"][0]["code"], "E_NOTFOUND", "{config:?}");
        assert!(v.get("info").is_none(), "{config:?}: {v}");
        assert!(tree(work.path()).is_empty(), "{config:?}");
    }
}

#[test]
fn config_in_parent_directory_is_not_read() {
    let dir = fixture(FIXTURE);
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let before = tree(dir.path());
    let args = by(&["new", "design", "a", "docs/design", "--", "-d", "x"]);

    let run = mitodoke(&work, &args);
    let json = mitodoke(&work, &[&["--json"][..], &args].concat());

    assert_eq!(run.code, Some(2), "{run:?}");
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("config file not found"), "{run:?}");
    let v = envelope(&json);
    assert_eq!(json.code, Some(2), "{json:?}");
    assert_eq!(v["errors"][0]["code"], "E_NOTFOUND", "{v}");
    assert!(v.get("info").is_none(), "{v}");
    assert_eq!(tree(dir.path()), before);
}

#[test]
fn config_is_chosen_when_working_and_parent_directories_both_have_one() {
    let dir = fixture(FIXTURE);
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    fs::copy(dir.path().join(CONFIG), work.join(CONFIG)).unwrap();

    for (slug, config, chosen) in [
        ("omitted", &[][..], work.as_path()),
        ("given", &["--config", "../mitodoke.yaml"], dir.path()),
    ] {
        let mut expected = tree(dir.path());
        let args = by(&[
            "--json",
            "new",
            "design",
            slug,
            "docs/design",
            "--",
            "-d",
            "x",
        ]);
        let run = mitodoke(&work, &[config, &args].concat());

        assert_eq!(run.code, Some(0), "{slug}: {run:?}");
        assert_eq!(
            envelope(&run)["info"]["configFile"],
            absolute(chosen, CONFIG)
        );
        let base = chosen.strip_prefix(dir.path()).unwrap();
        for path in ["docs", "docs/design", &format!("docs/design/{slug}.md")] {
            expected.push(base.join(path));
        }
        expected.sort();
        expected.dedup();
        assert_eq!(tree(dir.path()), expected, "{slug}");
    }
}

#[test]
fn first_item_is_written_before_the_scan_root_exists() {
    let source = fixture(FIXTURE);
    let dir = tempfile::tempdir().unwrap();
    fs::copy(source.path().join(CONFIG), dir.path().join(CONFIG)).unwrap();

    let run = mitodoke(
        dir.path(),
        &by(&["new", "design", "first", "docs/design", "--", "-d", "x"]),
    );

    assert_eq!(printed(&run).1, "docs/design/first.md");
    assert_eq!(
        tree(dir.path()),
        ["docs", "docs/design", "docs/design/first.md", CONFIG].map(PathBuf::from)
    );
}

#[test]
fn committed_model_yaml_is_not_read_and_unreadable_items_stop_new() {
    let dir = fixture(FIXTURE);
    let read = |name: &str| fs::read_to_string(dir.path().join(name)).unwrap();
    let committed = ["model.yaml", "sara.toml"].map(read);

    let spec = mitodoke(
        dir.path(),
        &by(&[
            "new",
            "spec",
            "s",
            "docs/specs",
            "--",
            "-d",
            "x",
            "--reviewer",
            "r",
        ]),
    );

    printed(&spec);
    assert_eq!(["model.yaml", "sara.toml"].map(read), committed);
    fs::write(
        dir.path().join("docs/requirements/broken.md"),
        "---\nid: \"REQ-1\"\ntype: requirement\nname: \"b\"\nsection: nosuch\n---\n",
    )
    .unwrap();
    let before = tree(dir.path());
    let run = mitodoke(
        dir.path(),
        &by(&[
            "--json",
            "new",
            "design",
            "a",
            "docs/design",
            "--",
            "-d",
            "x",
        ]),
    );
    let v = envelope(&run);
    assert_eq!(run.code, Some(2), "{run:?}");
    assert_eq!(v["errors"][0]["code"], "E_INPUT");
    assert_eq!(
        v["errors"][0]["detail"]["path"],
        absolute(dir.path(), "docs/requirements/broken.md")
    );
    assert!(
        v["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("nosuch"),
        "{v}"
    );
    assert_eq!(tree(dir.path()), before);
}

#[test]
fn write_failing_midway_keeps_the_partial_file() {
    const LIMIT: libc::rlim_t = 64;
    let dir = fixture(FIXTURE);
    let mut command = Command::new(BIN);
    command
        .args(by(&[
            "--json",
            "new",
            "design",
            "part",
            "docs/design",
            "--",
            "-d",
            "x",
        ]))
        .current_dir(dir.path())
        // 計測付きのビルドが終わりに書くプロファイルも上限に当たるので、上限の効かない先へ捨てる。
        .env("LLVM_PROFILE_FILE", "/dev/null");
    // SAFETY: fork の後の子では、async-signal-safe な signal と setrlimit だけを呼ぶ。
    unsafe {
        command.pre_exec(|| {
            let limit = libc::rlimit {
                rlim_cur: LIMIT,
                rlim_max: LIMIT,
            };
            if libc::signal(libc::SIGXFSZ, libc::SIG_IGN) == libc::SIG_ERR
                || libc::setrlimit(libc::RLIMIT_FSIZE, &limit) != 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let run = run_command(&mut command);

    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["errors"][0]["code"], "E_IO", "{v}");
    let path = absolute(dir.path(), "docs/design/part.md");
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains(&path), "{message}");
    assert!(v["results"].as_array().unwrap().is_empty(), "{v}");
    assert!(fs::metadata(&path).unwrap().len() <= LIMIT);
}

#[test]
fn help_and_diagnostics_are_english_under_other_locales() {
    let dir = fixture(FIXTURE);
    for locale in ["C", "ja_JP.UTF-8"] {
        let env = [("LANG", locale), ("LC_ALL", locale)];
        let help = mitodoke_env(dir.path(), &["new", "--help"], &env);
        let refused = mitodoke_env(
            dir.path(),
            &[
                "new",
                "design",
                "A",
                "docs/design",
                "--by",
                "me",
                "--",
                "-d",
                "x",
            ],
            &env,
        );

        assert_eq!(help.code, Some(0));
        assert!(
            help.stdout.contains("<location>") && help.stdout.contains("--by"),
            "{help:?}"
        );
        // 使い方の表示は、続く引数の省略の記号に「…」を使う。
        assert!(help.stdout.replace('…', "").is_ascii(), "{help:?}");
        assert_eq!(help.stdout, mitodoke(dir.path(), &["new", "--help"]).stdout);
        assert_eq!(refused.code, Some(2));
        assert_eq!(
            refused.stderr,
            "error: slug `A` is not made of lowercase letters, digits and hyphens, or starts with a hyphen\n"
        );
    }
}

#[test]
fn help_is_decided_by_its_order_against_argument_errors() {
    let empty = tempfile::tempdir().unwrap();
    for args in [
        &["new", "--help"][..],
        &["new", "-h"],
        &["new", "design", "--help"],
        &["new", "--help", "--nope"],
        &["new", "design", "a", "docs/design", "--help", "extra"],
        &["new", "--help", "--by"],
    ] {
        for json in [&[][..], &["--json"]] {
            let args = [json, args].concat();
            let run = mitodoke(empty.path(), &args);

            assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
            assert!(
                run.stdout.contains("Usage: mitodoke new"),
                "{args:?}: {run:?}"
            );
            assert!(!run.stdout.contains("specVersion"), "{args:?}: {run:?}");
            assert_eq!(run.stderr, "", "{args:?}");
        }
    }
    for (args, cause) in [
        (&["new", "--nope", "--help"][..], "'--nope'"),
        (
            &["new", "design", "a", "docs/design", "extra", "--help"],
            "[-- options]",
        ),
        (&["new", "--by", "--help"], "'--by <by>'"),
    ] {
        let text = mitodoke(empty.path(), args);
        let json = mitodoke(empty.path(), &[&["--json"][..], args].concat());

        assert_eq!(text.code, Some(2), "{args:?}: {text:?}");
        assert_eq!(text.stdout, "", "{args:?}");
        assert!(text.stderr.contains(cause), "{args:?}: {text:?}");
        assert_eq!(json.code, Some(2), "{args:?}: {json:?}");
        assert_eq!(envelope(&json)["errors"][0]["code"], "E_INPUT", "{args:?}");
    }
}
