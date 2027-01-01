//! サブコマンド `verify` の受け入れテスト。ビルドしたバイナリを、git リポジトリにした fixture の写しで実行する。
//! 記録する実行は疑似端末で流す。

#[allow(dead_code, reason = "this file does not use every helper")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use chrono::{DateTime, Local, TimeDelta};
use common::{
    BIN, Run, fixture, git, git_output, git_repository, in_pty_env, mitodoke, mitodoke_env, sh,
};
use serde_json::{Value, json};
use tempfile::TempDir;

/// fixture のすべての item の `generated.at` と、それより前と後の時刻。
const MADE: &str = "2026-01-01T09:00:00+09:00";
const BEFORE: &str = "2025-12-01T09:00:00+09:00";
const AFTER: &str = "2026-02-01T09:00:00+09:00";

const CONFIG: &str = "mitodoke.yaml";
const DSG: &str = "docs/design/dsg.md";
const QA: &str = "docs/quality/qa.md";
const QA_UC: &str = "docs/quality/qa-uc.md";
const REQ: &str = "docs/requirements/req.md";
const RISK: &str = "docs/risks/risk.md";
const SOL: &str = "docs/solution/sol.md";
const UC: &str = "docs/use-cases/uc.md";

/// fixture の `quality` が持つ、`solution` の確認の問いの表示。
const SOL_QUESTIONS: &str = "Review questions: 解決策の問い\n\n- 解決策は課題に答えているか\n\n### 小節\n\n- 範囲は足りているか\n\n";

fn id(prefix: &str, n: u32) -> String {
    format!("{prefix}-00000000-0000-4000-8000-{n:012}")
}

/// git リポジトリにした fixture の写し。
fn repository() -> TempDir {
    let dir = fixture("verify");
    git_repository(dir.path());
    dir
}

/// 書き換えた fixture の写しを、書き換えたあとの内容で git リポジトリにする。
fn repository_with(change: impl Fn(&Path)) -> TempDir {
    let dir = fixture("verify");
    change(dir.path());
    git_repository(dir.path());
    dir
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn replace(dir: &Path, path: &str, from: &str, to: &str) {
    let content = read(dir, path);
    assert!(content.contains(from), "{path} does not contain {from}");
    fs::write(dir.join(path), content.replace(from, to)).unwrap();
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

fn append(dir: &Path, path: &str, text: &str) {
    fs::write(dir.join(path), read(dir, path) + text).unwrap();
}

fn set_command(dir: &Path, stages: &str) {
    let config = read(dir, CONFIG);
    let at = config.find("human_id_command:").unwrap();
    fs::write(dir.join(CONFIG), format!("{}{stages}", &config[..at])).unwrap();
}

/// 疑似端末で mitodoke を実行する。端末に出た CRLF は LF に戻す。
fn run_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    lf(in_pty_env(Path::new(BIN), args, dir, env))
}

fn run(dir: &Path, args: &[&str]) -> Run {
    run_env(dir, args, &[])
}

fn lf(run: Run) -> Run {
    Run {
        stdout: run.stdout.replace("\r\n", "\n"),
        ..run
    }
}

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// 疑似端末で `--json` の実行をし、exit code を確かめてエンベロープを返す。
fn json_run(dir: &Path, args: &[&str], code: i32) -> Value {
    let run = run(dir, &[&["--json"], args].concat());
    assert_eq!(run.code, Some(code), "{run:?}");
    assert!(run.stderr.is_empty(), "{run:?}");
    envelope(&run)
}

fn commits(dir: &Path) -> usize {
    git_output(dir, &["log", "--format=%H"]).lines().count()
}

fn absolute(dir: &Path, name: &str) -> String {
    format!("{}/{name}", dir.canonicalize().unwrap().display())
}

/// `.git` の外のファイルのすべての、相対パスと中身。
fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with(".git") {
                continue;
            }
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

/// 渡した実行が、何も書かずコミットもせずに exit code 2 で終わることを、`--json` と text の両方で確かめ、`errors[]` を返す。
/// `info` に人の識別子を記録したかは `human_id` と比べる。
fn refused(dir: &Path, args: &[&str], human_id: bool) -> Vec<Value> {
    let state = || {
        (
            snapshot(dir),
            dir.join(".git").exists().then(|| commits(dir)),
        )
    };
    let before = state();
    let v = json_run(dir, args, 2);
    let text = run(dir, args);
    assert_eq!(v["command"], "verify", "{v}");
    assert_eq!(v["results"], json!([]), "{v}");
    assert_eq!(v["dryRun"], false, "{v}");
    let mut info = json!({"configFile": absolute(dir, CONFIG)});
    if human_id {
        info["humanId"] = json!("human:alice");
    }
    assert_eq!(v["info"], info, "{v}");
    let errors = v["errors"].as_array().unwrap().clone();
    let line = |e: &Value| format!("error: {}\n", e["message"].as_str().unwrap());
    let expected: String = errors.iter().map(line).collect();
    assert_eq!(
        (text.code, text.stdout.as_str(), text.stderr),
        (Some(2), "", expected)
    );
    assert!(state() == before, "{args:?}: a file or a commit was added");
    errors
}

fn assert_error(errors: &[Value], code: &str, message: &str) {
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["code"], code, "{errors:?}");
    assert_eq!(errors[0]["message"], message);
}

/// 記録したファイルに書かれた `human:alice` の最後の確認の時刻。
fn recorded_at(content: &str) -> String {
    let yaml = content.split("---\n").nth(1).unwrap();
    let fm: serde_yaml::Value = serde_yaml::from_str(yaml).unwrap();
    let mut verified = fm["verified"].as_sequence().unwrap().iter().rev();
    let own = verified.find(|e| e["by"] == "human:alice").unwrap();
    own["at"].as_str().unwrap().to_string()
}

/// `human:alice` の確認の要素。
fn element(at: &str) -> String {
    format!("  - by: \"human:alice\"\n    at: \"{at}\"\n")
}

/// 確認を 1 度も受けていない item のファイルの、記録したあとの中身。
fn with_first_verification(before: &str, at: &str) -> String {
    let entry = format!("verified:\n{}---\n#", element(at));
    before.replacen("---\n#", &entry, 1)
}

/// `item` を記録し、`path` だけがコミットされて、中身が `expected` に記録の時刻を入れたものになることを確かめる。
fn assert_records(dir: &Path, item: &str, path: &str, expected: impl Fn(&str) -> String) {
    assert_records_after(dir, item, path, "", expected);
}

/// `assert_records` に加えて、標準エラーが `stderr` だけになることを確かめる。
fn assert_records_after(
    dir: &Path,
    item: &str,
    path: &str,
    stderr: &str,
    expected: impl Fn(&str) -> String,
) {
    let before = snapshot(dir);
    let count = commits(dir);

    let run = run(dir, &["verify", item]);

    assert_eq!(
        (run.code, run.stderr.as_str()),
        (Some(0), stderr),
        "{run:?}"
    );
    assert!(run.stdout.starts_with("## file\n"), "{run:?}");
    let content = read(dir, path);
    assert_eq!(content, expected(&recorded_at(&content)), "{item}");
    let mut after = snapshot(dir);
    after.insert(path.to_string(), before[path].clone());
    assert!(after == before, "{item}: another file was changed");
    assert_eq!(commits(dir), count + 1);
    let names = git_output(dir, &["show", "--format=", "--name-only", "HEAD"]);
    assert_eq!(names, format!("{path}\n"));
}

#[test]
fn item_is_recorded_and_committed_and_listed_as_modified() {
    let dir = repository();
    let before = read(dir.path(), DSG);
    let start = Local::now() - TimeDelta::seconds(1);

    let v = json_run(dir.path(), &["verify", &id("DSG", 5)], 0);

    let content = read(dir.path(), DSG);
    let at = recorded_at(&content);
    assert_eq!(content, with_first_verification(&before, &at));
    let written = DateTime::parse_from_rfc3339(&at).unwrap();
    assert!(start <= written && written <= Local::now(), "{at}");
    assert_eq!(
        (v["command"].as_str(), &v["dryRun"]),
        (Some("verify"), &json!(false))
    );
    assert_eq!(v["status"], "success");
    assert!(v.get("errors").is_none(), "{v}");
    let cwd = dir.path().canonicalize().unwrap();
    assert_eq!(v["workingDirectory"], cwd.to_str().unwrap());
    let config = absolute(dir.path(), CONFIG);
    assert_eq!(
        v["info"],
        json!({"configFile": config, "humanId": "human:alice"})
    );
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    assert_eq!(v["results"][0]["subject"]["name"], "documents");
    let result = &v["results"][0]["result"];
    assert!(result.get("info").is_none(), "{v}");
    let [item] = result["items"].as_array().unwrap().as_slice() else {
        panic!("not one item: {v}");
    };
    assert_eq!(
        (&item["kind"], &item["status"]),
        (&json!("file"), &json!("success"))
    );
    assert_eq!(item["label"], DSG);
    let [change] = result["changes"].as_array().unwrap().as_slice() else {
        panic!("not one change: {v}");
    };
    assert_eq!(
        (&change["kind"], &change["itemId"]),
        (&json!("modify"), &item["id"])
    );
}

#[test]
fn text_result_lists_the_file_and_the_change() {
    let dir = repository();

    let run = run(dir.path(), &["verify", DSG]);

    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    let expected = format!("## file\n{DSG}\t{DSG}\t\n## changes\nmodify\t{DSG}\n");
    assert_eq!(run.stdout, expected);
}

#[test]
fn verified_is_updated_in_place_or_appended_and_other_lines_are_kept() {
    let last = "generated:\n  by: \"claude-code/x\"\n  at: \"2026-01-01T09:00:00+09:00\"\n";
    // {} は記録で書き換わる時刻、{new} は足される要素の場所を表す。
    for verified in [
        "{new}",
        "verified:\n{new}",
        "verified: # まだ\n{new}",
        "verified:\n  - by: \"human:alice\"\n    at: \"{}\"\n",
        "verified:\n  - by: human:alice\n    at: '{}' # 行末\n    note: x\n  # 列\n  - by: \"human:bob\"\n    at: \"2026-01-02T09:00:00+09:00\"\n",
        "verified:\n- by: \"human:alice\"\n  at: \"2026-01-02T09:00:00+09:00\"\n- at: \"{}\"\n  by: \"human:alice\"\n- by: claude-code/x\n  at: \"2026-01-04T09:00:00+09:00\"\n",
        "verified:\n  - by: \"human:alice2\"\n    at: \"2026-01-02T09:00:00+09:00\"\n  - by: \"claude-code/x\"\n    at: \"2026-01-03T09:00:00+09:00\"\n{new}",
    ] {
        for is_last in [true, false] {
            // キーの無い entry は、frontmatter の最後に足す。
            if verified == "{new}" && !is_last {
                continue;
            }
            let block = if is_last {
                format!("{last}{verified}")
            } else {
                format!("{verified}{last}")
            };
            let old = block.replace("{}", BEFORE).replace("{new}", "");
            let dir = repository_with(|dir| replace(dir, DSG, last, &old));
            let template = read(dir.path(), DSG).replace(&old, &block);

            assert_records(dir.path(), DSG, DSG, |at| {
                let quoted = format!("\"{at}\"");
                let new = if verified == "{new}" {
                    format!("verified:\n{}", element(at))
                } else {
                    element(at)
                };
                template
                    .replace("'{}'", &quoted)
                    .replace("{}", at)
                    .replace("{new}", &new)
            });
        }
    }
    for empty in ["null", "[]"] {
        let line = format!("verified: {empty}\n");
        let dir = repository_with(|dir| add_lines(dir, DSG, &line));
        let before = read(dir.path(), DSG);

        assert_records(dir.path(), DSG, DSG, |at| {
            before.replace(&line, &format!("verified:\n{}", element(at)))
        });
    }
}

#[test]
fn crlf_line_endings_are_kept() {
    let dir = repository_with(|dir| replace(dir, DSG, "\n", "\r\n"));
    let before = read(dir.path(), DSG).replace("\r\n", "\n");

    let run = run(dir.path(), &["verify", DSG]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let content = read(dir.path(), DSG);
    let at = recorded_at(&content.replace("\r\n", "\n"));
    let expected = with_first_verification(&before, &at).replace('\n', "\r\n");
    assert_eq!(content, expected);
}

#[test]
fn verified_in_other_forms_is_refused() {
    let own = format!("{{by: \"human:alice\", at: \"{AFTER}\"}}");
    for (verified, code, reason) in [
        (
            format!("[{own}]"),
            "E_PRECONDITION",
            "has a verified written inline",
        ),
        (
            format!("\n  - {own}"),
            "E_PRECONDITION",
            "has a verified[0] written inline",
        ),
        (
            "human:alice".to_string(),
            "E_INPUT",
            "has a verified that is not a list",
        ),
    ] {
        let line = format!("verified: {verified}\n");
        let dir = repository_with(|dir| add_lines(dir, DSG, &line));

        let errors = refused(dir.path(), &["verify", DSG], true);

        let path = absolute(dir.path(), DSG);
        let message = format!("{} ({path}): {reason}", id("DSG", 5));
        assert_error(&errors, code, &message);
    }
}

#[test]
fn accepted_id_command_output_is_recorded() {
    for args in [
        "{command: printf, args: [alice]}",
        "{command: printf, args: ['alice\\n']}",
        "{command: printf, args: ['alice\\r\\n']}",
        "{command: sh, args: [-c, 'while echo alice; do :; done']}\n  - {command: head, args: [-n, '1']}",
    ] {
        let stages = format!("human_id_command:\n  - {args}\n");
        let dir = repository_with(|dir| set_command(dir, &stages));
        let before = read(dir.path(), DSG);

        assert_records(dir.path(), DSG, DSG, |at| {
            with_first_verification(&before, at)
        });
    }
}

#[test]
fn rejected_or_failed_id_command_writes_nothing() {
    const OUTPUT: &str = "E_PRECONDITION";
    for (stages, code, reason) in [
        ("{command: printf, args: ['\\n']}", OUTPUT, "an empty ID"),
        (
            "{command: printf, args: ['alice\\n\\n']}",
            OUTPUT,
            "more than one line",
        ),
        (
            "{command: printf, args: ['alice\\r']}",
            OUTPUT,
            "more than one line",
        ),
        (
            "{command: printf, args: ['ali\"ce']}",
            OUTPUT,
            "a double quote or a backslash",
        ),
        (
            "{command: printf, args: ['ali\\\\ce']}",
            OUTPUT,
            "a double quote or a backslash",
        ),
        (
            "{command: sh, args: [-c, 'echo alice; exit 3']}",
            "E_IO",
            "exited with status 3",
        ),
        (
            "{command: sh, args: [-c, 'echo alice; exit 3']}\n  - {command: cat}",
            "E_IO",
            "exited with status 3",
        ),
        ("{command: mitodoke-no-such-command}", "E_IO", "cannot run"),
    ] {
        let stages = format!("human_id_command:\n  - {stages}\n");
        let dir = repository_with(|dir| set_command(dir, &stages));

        let errors = refused(dir.path(), &["verify", DSG], false);

        assert_eq!(
            (errors.len(), &errors[0]["code"]),
            (1, &json!(code)),
            "{errors:?}"
        );
        let message = errors[0]["message"].as_str().unwrap();
        assert!(message.contains(reason), "{message}");
    }
}

/// 設定ファイルと別のディレクトリから、`--config` を渡して実行する。
fn run_below(dir: &Path, item: &str) -> Run {
    let args = ["--json", "--config", "../../mitodoke.yaml", "verify", item];
    run(&dir.join("docs/risks"), &args)
}

#[test]
fn item_is_resolved_by_id_then_by_path_from_the_working_directory() {
    let items: [fn(&Path) -> String; 5] = [
        |_| id("DSG", 5),
        // ID と同じ名前のファイルがあっても、ID を先に探す。
        |dir| {
            let decoy = dir.join("docs/risks").join(id("DSG", 5));
            fs::write(decoy, "# item でないファイル\n").unwrap();
            id("DSG", 5)
        },
        |_| "../design/dsg.md".to_string(),
        |dir| absolute(dir, DSG),
        // 途中にシンボリックリンクのある絶対パス。
        |dir| {
            symlink("docs", dir.join("link")).unwrap();
            absolute(dir, "link/design/dsg.md")
        },
    ];
    for item in items {
        let dir = repository();
        let item = item(dir.path());
        let before = read(dir.path(), DSG);

        let run = run_below(dir.path(), &item);

        assert_eq!(run.code, Some(0), "{item}: {run:?}");
        let content = read(dir.path(), DSG);
        let expected = with_first_verification(&before, &recorded_at(&content));
        assert_eq!(content, expected, "{item}");
        // パスは、設定ファイルのあるディレクトリからの相対になる。
        let v = envelope(&run);
        assert_eq!(v["results"][0]["result"]["items"][0]["label"], DSG);
        assert_eq!(v["info"]["configFile"], absolute(dir.path(), CONFIG));
        assert_eq!(v["workingDirectory"], absolute(dir.path(), "docs/risks"));
    }
}

#[test]
fn path_from_the_config_directory_is_not_an_item_elsewhere() {
    let dir = repository();
    let before = snapshot(dir.path());

    let run = run_below(dir.path(), DSG);

    assert_eq!(run.code, Some(2), "{run:?}");
    assert_eq!(envelope(&run)["errors"][0]["code"], "E_NOTFOUND");
    assert!(snapshot(dir.path()) == before);
}

#[test]
fn argument_that_names_no_item_is_refused() {
    let dir = repository();
    let partial = &id("DSG", 5)[..12];
    for item in [partial, CONFIG, "docs/design", "docs/design/none.md", ""] {
        let errors = refused(dir.path(), &["verify", item], true);

        let message = format!("`{item}` is not the ID or the file of an item");
        assert_error(&errors, "E_NOTFOUND", &message);
    }
}

#[test]
fn confirmed_item_is_recorded_and_deprecated_item_is_refused() {
    // sol は generated.at と同じ時刻の人の確認を持つ。
    let dir = repository();
    let before = read(dir.path(), SOL);
    assert_records_after(dir.path(), &id("SOL", 1), SOL, SOL_QUESTIONS, |at| {
        before.replace(
            "verified:\n  - by: \"human:alice\"\n    at: \"2026-01-01T09:00:00+09:00\"\n",
            &format!("verified:\n{}", element(at)),
        )
    });

    let dir = repository_with(|dir| replace(dir, DSG, "status: stable", "status: deprecated"));
    let errors = refused(dir.path(), &["verify", DSG], true);
    let path = absolute(dir.path(), DSG);
    let message = format!("{} ({path}) is deprecated", id("DSG", 5));
    assert_error(&errors, "E_PRECONDITION", &message);
}

#[test]
fn every_type_is_committed_with_its_type_and_file_name() {
    for (path, subject) in [
        ("docs/adr/adr.md", "docs(adr): adr"),
        (
            "docs/ubiquitous-language/term.md",
            "docs(ubiquitous_term): term",
        ),
        ("docs/test/general/tc.md", "docs(test_condition): tc"),
        ("docs/use-cases/uc.md", "docs(use_case): uc"),
        ("docs/specs/a.b.md", "docs(spec): a.b"),
    ] {
        let dir = repository_with(|dir| {
            fs::rename(
                dir.join("docs/specs/spec.md"),
                dir.join("docs/specs/a.b.md"),
            )
            .unwrap();
        });

        let run = run(dir.path(), &["verify", path]);

        assert_eq!(run.code, Some(0), "{run:?}");
        let message = git_output(dir.path(), &["log", "-1", "--format=%B"]);
        assert_eq!(message.trim_end_matches('\n'), subject);
        assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
    }
}

#[test]
fn comment_becomes_the_commit_body_without_outer_blank_lines() {
    const TEXT: &str = "\n \t\n# 見出し\n\n  本文  \n\n \n";
    const BODY: &str = "\n\n# 見出し\n\n  本文  ";
    let dir = fixture("verify");
    let below = dir.path().join("docs/risks");
    fs::write(below.join("comment.txt"), TEXT).unwrap();
    fs::write(below.join("empty.txt"), "").unwrap();
    git_repository(dir.path());
    let path = absolute(dir.path(), "docs/risks/comment.txt");
    let item = id("DSG", 5);
    for (options, body) in [
        (&["-m", TEXT][..], BODY),
        (&["--message", TEXT], BODY),
        (&["--message=-x"], "\n\n-x"),
        (&["-m=-x"], "\n\n-x"),
        // 相対パスは、設定ファイルのあるディレクトリでなく、実行したディレクトリから読む。
        (&["-f", "comment.txt"], BODY),
        (&["--file", "comment.txt"], BODY),
        (&["-f", &path], BODY),
        (&["-m", ""], ""),
        (&["-m", " \n\n"], ""),
        (&["-f", "empty.txt"], ""),
        (&[], ""),
    ] {
        // 同じ秒のうちに記録し直すとコミットする変更が無くなるので、毎回、記録の前の item に戻す。
        git(dir.path(), &["checkout", "-q", "-B", "work", "main"]);
        let args = ["--config", "../../mitodoke.yaml", "verify", &item];

        let run = run(&below, &[&args, options].concat());

        assert_eq!(
            (run.code, run.stderr.as_str()),
            (Some(0), ""),
            "{options:?}: {run:?}"
        );
        assert_eq!(commits(dir.path()), 2, "{options:?}");
        let message = git_output(dir.path(), &["log", "-1", "--format=%B"]);
        let expected = format!("docs(design): dsg{body}");
        assert_eq!(message.trim_end_matches('\n'), expected, "{options:?}");
    }
}

#[test]
fn unusable_comment_file_is_refused_before_the_questions() {
    let dir = repository_with(|dir| {
        fs::write(dir.join("latin1.txt"), b"caf\xe9").unwrap();
    });
    // 中身を比べる補助と git が読むので、読めないファイルはリポジトリの外に置く。
    let outside = tempfile::tempdir().unwrap();
    let denied = outside.path().join("denied.txt");
    fs::write(&denied, "x").unwrap();
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o200)).unwrap();
    let denied = denied.to_str().unwrap();
    for (file, code, message) in [
        (
            "none.txt",
            "E_NOTFOUND",
            format!(
                "cannot read the comment file {}: ",
                absolute(dir.path(), "none.txt")
            ),
        ),
        (
            denied,
            "E_PERMISSION",
            format!("cannot read the comment file {denied}: "),
        ),
        (
            "docs",
            "E_IO",
            format!(
                "cannot read the comment file {}: ",
                absolute(dir.path(), "docs")
            ),
        ),
        (
            "latin1.txt",
            "E_INPUT",
            format!(
                "the comment file {} is not UTF-8 text",
                absolute(dir.path(), "latin1.txt")
            ),
        ),
    ] {
        // 確認の問いを持つ型でも、標準エラーには誤りだけが出る。
        let errors = refused(dir.path(), &["verify", SOL, "-f", file], true);

        assert_eq!(
            (errors.len(), &errors[0]["code"]),
            (1, &json!(code)),
            "{errors:?}"
        );
        let got = errors[0]["message"].as_str().unwrap();
        assert!(got.starts_with(&message), "{got}");
    }
}

/// 順が ID の順と逆になる name。
fn question_name(n: u32) -> String {
    format!("問い {}", 99 - n)
}

/// 確認の問いを持つ `quality` を、fixture の `quality` から作って置く。
fn add_question(dir: &Path, path: &str, n: u32, item_type: &str, status: &str, body: &str) {
    let content = read(dir, QA)
        .replace(&id("QA", 10), &id("QA", n))
        .replace(
            "name: \"解決策の問い\"",
            &format!("name: \"{}\"", question_name(n)),
        )
        .replace("status: stable", &format!("status: {status}"))
        .replace("_for: solution", &format!("_for: {item_type}"));
    let frontmatter = content.split_inclusive("---\n").take(2);
    let content = frontmatter.collect::<String>() + body;
    fs::write(dir.join(path), content).unwrap();
}

/// 問いの `quality` の本文の形と、それを問い `q` で作ったときに表示する範囲。
const BODIES: [(&str, &str); 4] = [
    (
        "# H1\n\n## 仕様\n\n\n- {q}\n\n### 小節\n\n- 小\n \n\n## 出典\n\n- 出\n",
        "- {q}\n\n### 小節\n\n- 小",
    ),
    (
        "# H1\n\n## 仕様\n\n- {q}\n\n### 小節\n\n- 小\n\n## 仕様\n\n- 二つめ\n",
        "- {q}\n\n### 小節\n\n- 小",
    ),
    (
        "# H1\n\n## 仕様\n\n- {q}\n\n### 小節\n\n- 小\n\n",
        "- {q}\n\n### 小節\n\n- 小",
    ),
    (
        "\n# H1\n\n- {q}\n\n## 出典\n\n- 出\n\n",
        "# H1\n\n- {q}\n\n## 出典\n\n- 出",
    ),
];

#[test]
fn questions_of_the_type_are_shown_in_id_order_whatever_the_body_form() {
    for (form, (body, shown)) in BODIES.iter().enumerate() {
        for (item_type, path, several) in [
            ("solution", SOL, form % 2 == 0),
            ("use_case", UC, form % 2 == 1),
        ] {
            let body = |q: &str| body.replace("{q}", q);
            let question = |n: u32| {
                let shown = shown.replace("{q}", &format!("問 {n}"));
                format!("Review questions: {}\n\n{shown}\n\n", question_name(n))
            };
            let dir = repository_with(|dir| {
                add_question(dir, QA_UC, 11, "use_case", "stable", &body("問 11"));
                if several {
                    // ID の順は fixture の quality・b・a で、ファイル名の順と slug の順と name の順では a・b・fixture の quality になる。
                    let a = "docs/quality/a.md";
                    add_question(dir, a, 30, item_type, "draft", &body("問 30"));
                    let b = "docs/quality/b.md";
                    add_question(dir, b, 20, item_type, "stable", &body("問 20"));
                    let c = "docs/quality/c.md";
                    add_question(dir, c, 15, item_type, "deprecated", &body("問 15"));
                }
                add_question(dir, QA, 10, "solution", "stable", &body("問 10"));
            });
            let own = if path == SOL { 10 } else { 11 };
            let mut expected = question(own);
            if several {
                expected += &(question(20) + &question(30));
            }

            let run = run(dir.path(), &["--json", "verify", path]);

            assert_eq!(run.code, Some(0), "{run:?}");
            assert_eq!(run.stderr, expected, "{item_type}: {body}", body = body(""));
            // 標準出力はエンベロープだけで、問いは載らない。
            let v = envelope(&run);
            assert_eq!(v["results"][0]["result"]["items"][0]["label"], path);
            assert!(!run.stdout.contains('問'), "{run:?}");
        }
    }
}

#[test]
fn types_without_active_questions_are_recorded_silently() {
    let with_deprecated = |dir: &Path| {
        for path in [QA, QA_UC] {
            replace(dir, path, "status: stable", "status: deprecated");
        }
    };
    let without_field = |dir: &Path| {
        replace(dir, QA, "review_question_for: solution\n", "");
        replace(dir, QA_UC, "review_question_for: use_case\n", "");
    };
    let changes: [&dyn Fn(&Path); 2] = [&with_deprecated, &without_field];
    for change in changes {
        for path in [SOL, UC, DSG] {
            let dir = repository_with(change);

            let run = run(dir.path(), &["verify", path]);

            assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
            assert_eq!(commits(dir.path()), 2, "{path}");
        }
    }

    // ほかの型では、solution と use_case を指す問いがあっても出さない。
    let add = |dir: &Path| {
        for (n, item_type) in [(20, "solution"), (30, "use_case")] {
            let path = format!("docs/quality/a{n}.md");
            add_question(dir, &path, n, item_type, "stable", "# 問い\n");
        }
    };
    for dir in [repository(), repository_with(add)] {
        for path in [DSG, QA] {
            let run = run(dir.path(), &["verify", path]);

            assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
        }
    }
}

#[test]
fn field_of_the_same_name_on_another_type_is_not_a_question() {
    let dir = repository_with(|dir| {
        let field = "{name: review_question_for, display_name: X, field_type: text}";
        replace(dir, CONFIG, "fields: []", &format!("fields: [{field}]"));
        add_lines(dir, "docs/specs/spec.md", "review_question_for: solution\n");
    });

    let run = run(dir.path(), &["verify", SOL]);

    assert_eq!(
        (run.code, run.stderr.as_str()),
        (Some(0), SOL_QUESTIONS),
        "{run:?}"
    );
}

#[test]
fn refusals_come_before_the_comment_file_and_the_questions() {
    let changed = repository();
    append(changed.path(), SOL, "変更\n");
    let deprecated = |dir: &Path| replace(dir, SOL, "status: stable", "status: deprecated");
    let unreadable = |dir: &Path| replace(dir, REQ, MADE, "x");
    let inline = |dir: &Path| {
        let block = format!("verified:\n{}", element(MADE));
        let inline = format!("verified: [{{by: \"human:alice\", at: \"{MADE}\"}}]\n");
        replace(dir, SOL, &block, &inline);
    };
    for (dir, code) in [
        (changed, "E_PRECONDITION"),
        (repository_with(deprecated), "E_PRECONDITION"),
        (repository_with(unreadable), "E_INPUT"),
        (repository_with(inline), "E_PRECONDITION"),
    ] {
        // コメントのファイルを先に読めば E_NOTFOUND に、問いを先に出せば標準エラーに問いが出る。
        let errors = refused(dir.path(), &["verify", SOL, "-f", "none.txt"], true);

        assert_eq!(
            (errors.len(), &errors[0]["code"]),
            (1, &json!(code)),
            "{errors:?}"
        );
    }
}

#[test]
fn questions_come_before_the_record() {
    // 問いは、コミットの hook の出力より前に出る。
    let dir = repository();
    write_script(
        &dir.path().join(".git/hooks/pre-commit"),
        "echo from the hook >&2",
    );
    let stderr = format!("{SOL_QUESTIONS}from the hook\n");
    let before = read(dir.path(), SOL);
    assert_records_after(dir.path(), SOL, SOL, &stderr, |at| {
        before.replace(
            "verified:\n  - by: \"human:alice\"\n    at: \"2026-01-01T09:00:00+09:00\"\n",
            &format!("verified:\n{}", element(at)),
        )
    });

    // 問いを出せなければ、何も書かない。標準エラーのファイルに書ける大きさを 0 にする。
    let dir = repository();
    let before = snapshot(dir.path());
    let errors = tempfile::tempdir().unwrap();
    let errors = errors.path().join("stderr");
    let script =
        "trap '' XFSZ; ulimit -f 0; exec \"$0\" --json verify docs/solution/sol.md 2>\"$1\"";
    let args = ["-c", script, BIN, errors.to_str().unwrap()];
    let env = [("LLVM_PROFILE_FILE", "/dev/null")];

    let run = in_pty_env(&sh(), &args, dir.path(), &env);

    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["errors"][0]["code"], "E_IO", "{v}");
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("cannot show the review questions: "),
        "{message}"
    );
    assert!(snapshot(dir.path()) == before);
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn changes_of_other_files_are_neither_refused_nor_committed() {
    let dir = repository();
    append(dir.path(), REQ, "ステージ済み\n");
    git(dir.path(), &["add", REQ]);
    append(dir.path(), RISK, "作業ツリー\n");
    fs::write(dir.path().join("untracked.txt"), "").unwrap();
    let before = read(dir.path(), DSG);

    assert_records(dir.path(), DSG, DSG, |at| {
        with_first_verification(&before, at)
    });

    let status = git_output(dir.path(), &["status", "--porcelain"]);
    assert_eq!(status, format!("M  {REQ}\n M {RISK}\n?? untracked.txt\n"));
}

#[test]
fn uncommitted_change_of_the_item_is_refused_and_named_from_the_repository_root() {
    let cases: [fn(&Path); 4] = [
        |dir| append(dir, DSG, "変更\n"),
        |dir| {
            append(dir, DSG, "変更\n");
            git(dir, &["add", "-A"]);
        },
        // 追跡していないファイル。
        |dir| git(dir, &["rm", "-q", "--cached", DSG]),
        // ignore された、追跡していないファイル。
        |dir| {
            git(dir, &["rm", "-q", "--cached", DSG]);
            fs::write(dir.join(".gitignore"), "/docs/design/\n").unwrap();
            git(dir, &["add", ".gitignore"]);
            git(dir, &["commit", "-q", "-m", "ignore"]);
        },
    ];
    for change in cases {
        let dir = repository();
        change(dir.path());

        let errors = refused(dir.path(), &["verify", DSG], true);

        let message = format!("{DSG} has uncommitted changes");
        assert_error(&errors, "E_PRECONDITION", &message);
    }

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("project");
    fs::rename(fixture("verify").keep(), &project).unwrap();
    git_repository(root.path());
    append(&project, DSG, "変更\n");
    let v = json_run(&project, &["verify", DSG], 2);
    let message = format!("project/{DSG} has uncommitted changes");
    assert_eq!(v["errors"][0]["message"], message);
}

#[test]
fn directory_outside_a_repository_and_missing_git_are_io_errors() {
    let outside = fixture("verify");
    let errors = refused(outside.path(), &["verify", DSG], true);
    assert_eq!(errors[0]["code"], "E_IO", "{errors:?}");
    let message = errors[0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("git status failed: not a git repository"),
        "{message}"
    );

    // 識別子のコマンドだけを起動できる PATH にする。
    let command = "human_id_command:\n  - {command: ./id}\n";
    let dir = repository_with(|dir| {
        set_command(dir, command);
        write_script(&dir.join("id"), "echo alice");
    });
    let before = snapshot(dir.path());
    let run = run_env(
        dir.path(),
        &["--json", "verify", DSG],
        &[("PATH", "/nonexistent")],
    );
    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["errors"][0]["code"], "E_IO", "{v}");
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(message.starts_with("cannot run git: "), "{message}");
    assert!(snapshot(dir.path()) == before);
}

/// 実行できるシェルスクリプトを置く。
fn write_script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn failed_commit_restores_the_file() {
    let dir = repository();
    let before = snapshot(dir.path());
    write_script(
        &dir.path().join(".git/hooks/pre-commit"),
        "echo from the hook; exit 1",
    );

    let run = run(dir.path(), &["--json", "verify", DSG]);

    assert_eq!(run.code, Some(2), "{run:?}");
    // hook の出力は標準エラーに流れ、標準出力はエンベロープだけになる。
    assert_eq!(run.stderr, "from the hook\n");
    let v = envelope(&run);
    assert_eq!((&v["results"], &v["dryRun"]), (&json!([]), &json!(false)));
    let path = absolute(dir.path(), DSG);
    let message = format!("cannot commit {path}: git commit failed: exited with status 1");
    assert_error(v["errors"].as_array().unwrap(), "E_IO", &message);
    assert!(snapshot(dir.path()) == before);
    assert_eq!(commits(dir.path()), 1);
    assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
}

#[test]
fn file_that_cannot_be_restored_is_named() {
    let dir = repository();
    // ディレクトリに替えると、元の内容を書き戻せない。
    write_script(
        &dir.path().join(".git/hooks/pre-commit"),
        &format!("rm {DSG}; mkdir {DSG}; exit 1"),
    );

    let v = json_run(dir.path(), &["verify", DSG], 2);

    let path = absolute(dir.path(), DSG);
    let cause = format!("cannot commit {path}: git commit failed: exited with status 1");
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("{cause}; cannot restore {path}: ")),
        "{message}"
    );
    assert_eq!(
        (commits(dir.path()), &v["errors"][0]["code"]),
        (1, &json!("E_IO"))
    );
}

#[test]
fn read_only_file_is_refused_without_a_restore() {
    let dir = repository();
    fs::set_permissions(dir.path().join(DSG), fs::Permissions::from_mode(0o444)).unwrap();

    let errors = refused(dir.path(), &["verify", DSG], true);

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["code"], "E_PERMISSION", "{errors:?}");
    let message = errors[0]["message"].as_str().unwrap();
    let path = absolute(dir.path(), DSG);
    assert!(
        message.starts_with(&format!("cannot write {path}: ")),
        "{message}"
    );
    assert!(!message.contains("cannot restore"), "{message}");
}

#[test]
fn write_that_fails_midway_and_its_failed_restore_are_reported() {
    let dir = repository();
    // 書けるファイルの大きさを 0 にする。計測付きのビルドが書くプロファイルは捨てる。
    let script = "trap '' XFSZ; ulimit -f 0; exec \"$0\" --json verify \"$1\"";
    let env = [("LLVM_PROFILE_FILE", "/dev/null")];

    let run = in_pty_env(&sh(), &["-c", script, BIN, DSG], dir.path(), &env);

    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    let path = absolute(dir.path(), DSG);
    let message = v["errors"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("cannot write {path}: "))
            && message.contains(&format!("; cannot restore {path}: ")),
        "{message}"
    );
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn item_changed_after_the_checks_is_not_overwritten() {
    let dir = repository();
    let before = read(dir.path(), DSG);
    // 状態を調べ終えた直後に item を書き換える git を、PATH の先頭に置く。
    let bin = tempfile::tempdir().unwrap();
    write_script(
        &bin.path().join("git"),
        &format!("PATH=${{PATH#*:}}\ngit \"$@\" && echo 変更 >> {DSG}"),
    );
    let path = std::env::var("PATH").unwrap();
    let path = format!("{}:{path}", bin.path().display());

    let run = run_env(dir.path(), &["--json", "verify", DSG], &[("PATH", &path)]);

    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    let message = format!(
        "{} changed while verify was running",
        absolute(dir.path(), DSG)
    );
    assert_error(v["errors"].as_array().unwrap(), "E_PRECONDITION", &message);
    assert_eq!(read(dir.path(), DSG), before + "変更\n");
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn run_outside_a_terminal_is_refused_even_with_override_variables() {
    let dir = repository();
    let before = snapshot(dir.path());
    let overrides = [("SARA_VERIFY_TTY", "1"), ("MITODOKE_VERIFY_TTY", "1")];
    let args = ["--json", "verify", DSG];
    let mut runs = vec![mitodoke_env(dir.path(), &args, &overrides)];
    for redirect in ["</dev/null", "| cat"] {
        // パイプの後ろの cat の exit code が返るので、exit code は標準エラーに出す。
        let script = format!("{{ \"$0\" --json verify {DSG}; echo $? >&2; }} {redirect}");
        let run = lf(in_pty_env(
            &sh(),
            &["-c", &script, BIN],
            dir.path(),
            &overrides,
        ));
        assert_eq!(run.stderr, "2\n", "{redirect}: {run:?}");
        runs.push(Run {
            code: Some(2),
            ..run
        });
    }
    for run in runs {
        assert_eq!(run.code, Some(2), "{run:?}");
        let v = envelope(&run);
        let message = "verify needs stdin and stdout to be a terminal";
        assert_error(v["errors"].as_array().unwrap(), "E_PRECONDITION", message);
        assert!(v.get("info").is_none(), "{v}");
    }
    let text = mitodoke(dir.path(), &["verify", DSG]);
    assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
    assert!(snapshot(dir.path()) == before);
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn time_is_written_with_the_local_offset_to_seconds() {
    for (tz, offset) in [("JST-9", "+09:00"), ("EST5", "-05:00"), ("UTC0", "+00:00")] {
        let dir = repository();

        let run = run_env(dir.path(), &["verify", DSG], &[("TZ", tz)]);

        assert_eq!(run.code, Some(0), "{run:?}");
        let at = recorded_at(&read(dir.path(), DSG));
        assert_eq!((at.len(), &at[19..]), (25, offset), "{at}");
    }
}

#[test]
fn each_unreadable_stamp_of_an_active_item_stops_verify() {
    let generated = format!("generated:\n  by: \"claude-code/x\"\n  at: \"{MADE}\"\n");
    let bad_at = "verified:\n  - by: \"human:bob\"\n    at: \"yesterday\"\n";
    for (path, item, status) in [
        (REQ, id("REQ", 3), "draft"),
        (RISK, id("RISK", 6), "stable"),
        (DSG, id("DSG", 5), "stable"),
    ] {
        for (from, to, key) in [
            (generated.as_str(), "", "generated"),
            (MADE, "2026-01-01", "generated.at"),
            ("generated:\n", "verified: x\ngenerated:\n", "verified"),
            (
                "generated:\n",
                &format!("{bad_at}generated:\n"),
                "verified[0].at",
            ),
            (
                "generated:\n",
                "stale_after: \"2099\"\ngenerated:\n",
                "stale_after",
            ),
        ] {
            let dir = repository_with(|dir| {
                replace(dir, path, from, to);
                replace(dir, path, "status: stable", &format!("status: {status}"));
            });

            let errors = refused(dir.path(), &["verify", DSG], true);

            assert_eq!((errors.len(), &errors[0]["code"]), (1, &json!("E_INPUT")));
            let file = absolute(dir.path(), path);
            let message = errors[0]["message"].as_str().unwrap();
            assert!(
                message.starts_with(&format!("{item} ({file}): ")),
                "{message}"
            );
            assert!(message.contains(&format!(" {key}")), "{message}");
        }
    }
}

#[test]
fn every_unreadable_item_is_reported_and_deprecated_items_do_not_stop_verify() {
    let dir = repository_with(|dir| {
        replace(dir, RISK, MADE, "x");
        replace(dir, REQ, MADE, "x");
        replace(dir, UC, MADE, "x");
        replace(dir, UC, "status: stable", "status: deprecated");
    });
    let errors = refused(dir.path(), &["verify", DSG], true);
    let paths: Vec<_> = errors.iter().map(|e| e["detail"]["path"].clone()).collect();
    assert_eq!(paths, [REQ, RISK].map(|p| absolute(dir.path(), p)));

    let dir = repository_with(|dir| {
        replace(dir, RISK, MADE, "x");
        replace(dir, RISK, "status: stable", "status: deprecated");
    });
    let before = read(dir.path(), DSG);
    assert_records(dir.path(), DSG, DSG, |at| {
        with_first_verification(&before, at)
    });
}

#[test]
fn skipped_files_and_sara_check_violations_stop_verify_whatever_their_strength() {
    let strengths = "inspection_strengths:\n  broken_reference: report\n  orphan_item: report\n  invalid_metadata: report\n";
    let edge = "satisfies:\n  - \"REQ-00000000-0000-4000-8000-000000000003\"\n";
    for reported in ["", strengths] {
        for (path, from, to, contract) in [
            (DSG, edge, "", "orphan_item"),
            (DSG, "000000000003", "000000000099", "broken_reference"),
            (
                SOL,
                "\"2099-01-01T00:00:00+09:00\"",
                "\"\"",
                "invalid_metadata",
            ),
            (RISK, "level: low\n", "", "unreadable_file"),
        ] {
            let dir = repository_with(|dir| {
                append(dir, CONFIG, reported);
                replace(dir, path, from, to);
            });

            let errors = refused(dir.path(), &["verify", UC], true);

            assert_eq!(
                (errors.len(), &errors[0]["code"]),
                (1, &json!("E_INPUT")),
                "{errors:?}"
            );
            let detail = &errors[0]["detail"];
            assert_eq!(detail["path"], absolute(dir.path(), path), "{errors:?}");
            if contract != "unreadable_file" {
                assert_eq!(detail["contract"], contract, "{errors:?}");
            }
        }
    }
}

#[test]
fn config_is_read_only_from_the_working_directory_or_the_option() {
    // 作業ディレクトリに設定が無ければ、上のディレクトリのものを読まない。
    let dir = repository();
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let item = absolute(dir.path(), DSG);
    let empty = tempfile::tempdir().unwrap();
    for (dir, option, missing) in [
        (work.as_path(), None, CONFIG),
        (empty.path(), None, CONFIG),
        (&work, Some("none.yaml"), "none.yaml"),
    ] {
        let config = option.map(|path| ["--config", path]);
        let args = [config.as_ref().map_or(&[][..], |c| c), &["verify", &item]].concat();

        let v = json_run(dir, &args, 2);

        let error = &v["errors"][0];
        assert_eq!(error["code"], "E_NOTFOUND", "{v}");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(&absolute(dir, missing)), "{message}");
        assert!(v.get("info").is_none(), "{v}");
    }

    // 両方にあれば、省いたときは作業ディレクトリのもの、指したときは指したものを読む。
    fs::write(work.join(CONFIG), "nosuch: 1\n").unwrap();
    let v = json_run(&work, &["verify", &item], 2);
    assert_eq!(v["errors"][0]["code"], "E_INPUT", "{v}");
    assert_eq!(v["info"], json!({"configFile": absolute(&work, CONFIG)}));
    let v = json_run(&work, &["--config", "../mitodoke.yaml", "verify", &item], 0);
    assert_eq!(v["info"]["configFile"], absolute(dir.path(), CONFIG));
}

#[test]
fn output_is_english_under_other_locales() {
    let outputs = |locale: &str| {
        let env = ["LANG", "LC_ALL", "LANGUAGE"].map(|key| (key, locale));
        let dir = repository();
        let args: [&[&str]; 3] = [&["verify", DSG], &["verify", "none"], &["verify", "--help"]];
        args.map(|args| {
            let run = run_env(dir.path(), args, &env);
            (run.code, run.stdout + &run.stderr)
        })
    };
    let c = outputs("C");
    assert_eq!(
        c.each_ref().map(|(code, _)| *code),
        [Some(0), Some(2), Some(0)]
    );
    for (_, text) in &c {
        // 使い方の表示は、続く引数の省略の記号に「…」を使う。
        assert!(text.replace('…', "").is_ascii(), "{text}");
    }
    assert_eq!(outputs("ja_JP.UTF-8"), c);
}

#[test]
fn help_and_argument_errors_are_decided_before_the_config_is_searched() {
    let empty = tempfile::tempdir().unwrap();
    let dir = empty.path();
    for args in [
        &["verify", "--help"][..],
        &["verify", "-h"],
        &["--json", "verify", "--help"],
        &["verify", "--help", "--nope"],
        &["--json", "verify", "--help", "a", "b"],
    ] {
        let run = mitodoke(dir, args);

        assert_eq!(
            (run.code, run.stderr.as_str()),
            (Some(0), ""),
            "{args:?}: {run:?}"
        );
        assert!(
            run.stdout
                .contains("Usage: mitodoke verify [-m --message <text>] [-f --file <path>] [item]"),
            "{args:?}: {run:?}"
        );
    }
    for (args, argument) in [
        (&["verify"][..], "item"),
        (&["verify", "--all"], "--all"),
        (&["verify", "x", "--all"], "--all"),
        (&["verify", "x", "extra"], "extra"),
        (&["verify", "x", "--nope", "--help"], "--nope"),
        (&["verify", "x", "--config"], "--config"),
        (&["verify", "x", "-m", "a", "-f", "b"], "file"),
        (&["verify", "x", "--file", "b", "--message", "a"], "file"),
        (&["verify", "x", "-m", "a", "-m", "a"], "message"),
        (&["verify", "x", "-m", "a", "--message", "b"], "message"),
        (&["verify", "x", "-f", "a", "-f", "a"], "file"),
        (&["verify", "x", "--file", "a", "-f", "b"], "file"),
        (&["verify", "x", "-m"], "--message"),
        (&["verify", "x", "-m", "-x"], "--message"),
        (&["verify", "x", "-f"], "--file"),
        (&["verify", "x", "-f", "-"], "--file"),
        (&["verify", "x", "--file=-"], "--file"),
    ] {
        let text = mitodoke(dir, args);
        let json = mitodoke(dir, &[&["--json"], args].concat());

        assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""), "{args:?}");
        let first = text.stderr.lines().next().unwrap();
        assert!(first.contains(argument), "{args:?}: {first}");
        assert_eq!((json.code, json.stderr.as_str()), (Some(2), ""), "{args:?}");
        let v = envelope(&json);
        assert_eq!(v["results"], json!([]), "{v}");
        assert_eq!(v["errors"][0]["code"], "E_INPUT", "{v}");
        assert_eq!(v["errors"][0]["detail"]["argument"], argument, "{v}");
    }
    assert!(snapshot(dir).is_empty());
}
