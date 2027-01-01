//! サブコマンド `verify` の受け入れテスト。ビルドしたバイナリを、git リポジトリにした fixture の写しで実行する。
//! 記録する実行は疑似端末で流し、対話は途中で入力とシグナルを送って進める。

#[allow(dead_code, reason = "this file does not use every helper")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::time::Duration;

use chrono::{DateTime, Local, TimeDelta};
use common::{
    BIN, PtySession, PtyStderr, Run, fixture, git, git_output, git_repository, in_pty_env,
    mitodoke, mitodoke_env, sh,
};
use serde_json::{Value, json};
use tempfile::TempDir;

/// fixture のすべての item の `generated.at` と、それより前と後の時刻。
const MADE: &str = "2026-01-01T09:00:00+09:00";
const BEFORE: &str = "2025-12-01T09:00:00+09:00";
const AFTER: &str = "2026-02-01T09:00:00+09:00";

const CONFIG: &str = "mitodoke.yaml";
const ADR: &str = "docs/adr/adr.md";
const DSG: &str = "docs/design/dsg.md";
const QA: &str = "docs/quality/qa.md";
const QA_UC: &str = "docs/quality/qa-uc.md";
const REQ: &str = "docs/requirements/req.md";
const RISK: &str = "docs/risks/risk.md";
const SOL: &str = "docs/solution/sol.md";
const TERM: &str = "docs/ubiquitous-language/term.md";
const UC: &str = "docs/use-cases/uc.md";
const INF: &str = "docs/infrastructure/inf.md";
const SPEC: &str = "docs/specs/spec.md";
const TP: &str = "docs/test-plan/tp.md";
const TC: &str = "docs/test/general/tc.md";
const CASE: &str = "docs/test/general/case.md";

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

/// 設定の先頭に、トップレベルのキーの行を足す。
fn add_keys(dir: &Path, keys: &str) {
    fs::write(dir.join(CONFIG), keys.to_string() + &read(dir, CONFIG)).unwrap();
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
    let below = [
        "--config",
        "../../mitodoke.yaml",
        "verify",
        "../design/dsg.md",
    ];
    for (work, args) in [("", &["verify", DSG][..]), ("docs/risks", &below)] {
        let dir = repository();

        let run = run(&dir.path().join(work), args);

        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
        // どちらのディレクトリで実行しても、設定ファイルのあるディレクトリからの相対パスになる。
        let expected = format!("## file\n{DSG}\t{DSG}\t\n## changes\nmodify\t{DSG}\n");
        assert_eq!(run.stdout, expected);
    }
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
        assert_dialogue_refused(dir.path(), &errors);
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

/// 型 `item_type` を指す問いを、本文が `BODIES` の `form` 番めの形の 1 本か、`deprecated` を除いて 3 本にする。
fn set_questions(dir: &Path, form: usize, item_type: &str, several: bool) {
    let body = |q: &str| BODIES[form].0.replace("{q}", q);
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
}

/// `set_questions` で作った問いの表示。
fn questions(form: usize, item_type: &str, several: bool) -> String {
    let question = |n: u32| {
        let shown = BODIES[form].1.replace("{q}", &format!("問 {n}"));
        format!("Review questions: {}\n\n{shown}\n\n", question_name(n))
    };
    let own = if item_type == "solution" { 10 } else { 11 };
    let others = if several { &[20, 30][..] } else { &[] };
    let all = std::iter::once(&own).chain(others);
    all.map(|n| question(*n)).collect()
}

#[test]
fn questions_of_the_type_are_shown_in_id_order_whatever_the_body_form() {
    for form in 0..BODIES.len() {
        for (item_type, path, several) in [
            ("solution", SOL, form % 2 == 0),
            ("use_case", UC, form % 2 == 1),
        ] {
            let dir = repository_with(|dir| set_questions(dir, form, item_type, several));
            let expected = questions(form, item_type, several);

            let run = run(dir.path(), &["--json", "verify", path]);

            assert_eq!(run.code, Some(0), "{run:?}");
            assert_eq!(run.stderr, expected, "{item_type}: {form}");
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
fn refusals_come_before_the_comment_and_the_questions() {
    let editor = TestCommand::new("");
    let repository = |change: &dyn Fn(&Path)| {
        repository_with(|dir| {
            add_keys(dir, &editor.key("editor_command"));
            change(dir);
        })
    };
    let changed = repository(&|_| {});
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
        (repository(&deprecated), "E_PRECONDITION"),
        (repository(&unreadable), "E_INPUT"),
        (repository(&inline), "E_PRECONDITION"),
    ] {
        // コメントのファイルを先に読めば E_NOTFOUND に、問いを先に出せば標準エラーに問いが出る。
        for options in [&["-f", "none.txt"][..], &["-e"]] {
            let errors = refused(dir.path(), &[&["verify", SOL], options].concat(), true);

            assert_eq!(
                (errors.len(), &errors[0]["code"]),
                (1, &json!(code)),
                "{errors:?}"
            );
        }
    }
    assert!(editor.calls().is_empty());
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
    for target in [DSG, "-i"] {
        let text = mitodoke(dir.path(), &["verify", target]);
        assert_eq!((text.code, text.stdout.as_str()), (Some(2), ""));
        let message = "error: verify needs stdin and stdout to be a terminal\n";
        assert_eq!(text.stderr, message);
    }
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
            assert_dialogue_refused(dir.path(), &errors);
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
    assert_dialogue_refused(dir.path(), &errors);

    let dir = repository_with(|dir| {
        replace(dir, RISK, MADE, "x");
        replace(dir, RISK, "status: stable", "status: deprecated");
    });
    let before = read(dir.path(), DSG);
    assert_records(dir.path(), DSG, DSG, |at| {
        with_first_verification(&before, at)
    });
    let run = interact(dir.path(), &["2", "1", "1"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(committed(dir.path(), 1), [ADR]);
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
            assert_dialogue_refused(dir.path(), &errors);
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

    let run = run(&work, &["verify", "-i"]);
    let message = format!(
        "error: config file not found: {}\n",
        absolute(&work, CONFIG)
    );
    assert_eq!((run.code, run.stdout.as_str()), (Some(2), ""), "{run:?}");
    assert_eq!(run.stderr, message);

    // 両方にあれば、省いたときは作業ディレクトリのもの、指したときは指したものを読む。
    fs::write(work.join(CONFIG), "nosuch: 1\n").unwrap();
    let v = json_run(&work, &["verify", &item], 2);
    assert_eq!(v["errors"][0]["code"], "E_INPUT", "{v}");
    assert_eq!(v["info"], json!({"configFile": absolute(&work, CONFIG)}));
    let v = json_run(&work, &["--config", "../mitodoke.yaml", "verify", &item], 0);
    assert_eq!(v["info"]["configFile"], absolute(dir.path(), CONFIG));
    let args = ["--config", "../mitodoke.yaml", "verify", "-i"];
    let mut session = PtySession::start(&work, &args, &[], PtyStderr::Piped);
    for input in ["2", "1", "1"] {
        answer(&mut session, input);
    }
    let run = lf(session.finish());
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(
        run.stdout.ends_with(&format!("committed {ADR}\n")),
        "{run:?}"
    );
    assert_eq!(committed(dir.path(), 1), [ADR]);
}

#[test]
fn output_is_english_under_other_locales() {
    let repository = || repository_with(|dir| unverify(dir, SOL));
    let outputs = |locale: &str| {
        let env = ["LANG", "LC_ALL", "LANGUAGE"].map(|key| (key, locale));
        let dir = repository();
        // 対話は、根の solution を飛ばし、次の quality を記録して、その次で中断する。
        let dialogue = interact_env(dir.path(), &["1", "1", "2", "1", "3"], &env);
        let args: [&[&str]; 4] = [
            &["verify", DSG],
            &["verify", SOL],
            &["verify", "none"],
            &["verify", "--help"],
        ];
        let runs = args.map(|args| run_env(dir.path(), args, &env));
        let runs = std::iter::once(dialogue).chain(runs);
        runs.map(|run| (run.code, run.stdout + &run.stderr))
            .collect::<Vec<_>>()
    };
    let c = outputs("C");
    let codes: Vec<_> = c.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes, [Some(0), Some(0), Some(0), Some(2), Some(0)]);
    // 表示した item の中身と確認の問いと、候補と見出しの name は、書かれた言語のまま出る。
    let dir = repository();
    let question = SOL_QUESTIONS.replace("Review questions: ", "");
    let contents = [SOL, QA, QA_UC].map(|path| printed(dir.path(), path));
    let titles = [SOL, QA, QA_UC, TP, UC].map(|path| titled(dir.path(), path));
    let written = [&contents[..], &[question], &titles].concat();
    for text in &written[..5] {
        assert!(c[0].1.contains(text), "{text}");
    }
    for (_, text) in &c {
        let text = written.iter().fold(text.clone(), |t, w| t.replace(w, ""));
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
            run.stdout.contains("Usage: mitodoke verify [FLAGS] [item]"),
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
        (&["verify", "-i", "x"], "interactive"),
        (&["verify", "x", "--interactive"], "interactive"),
        (&["verify", "-i", "-m", "a"], "interactive"),
        (&["verify", "--file", "a", "--interactive"], "interactive"),
        (&["verify", "-i", "--interactive"], "interactive"),
        (&["verify", "x", "--file=-"], "--file"),
        (&["verify", "x", "-e", "-m", "a"], "editor"),
        (&["verify", "x", "--message", "a", "--editor"], "editor"),
        (&["verify", "x", "-f", "a", "-e"], "editor"),
        (&["verify", "x", "-e", "-e"], "editor"),
        (&["verify", "x", "-e", "--editor"], "editor"),
        (&["verify", "-i", "-e"], "interactive"),
        (&["verify", "--editor", "--interactive"], "interactive"),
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
    for option in ["-i", "--interactive"] {
        let run = mitodoke(dir, &["verify", option, "--json"]);
        assert_eq!((run.code, run.stderr.as_str()), (Some(2), ""), "{run:?}");
        let error = &envelope(&run)["errors"][0];
        assert_eq!(error["code"], "E_INPUT");
        assert_eq!(error["message"], "--interactive cannot be used with --json");
        assert_eq!(error["detail"]["argument"], "--json");
    }
    assert!(snapshot(dir).is_empty());
}

/// 設定に無いキーの警告。fixture の設定は、どちらのキーも持たない。
const VIEWER_WARNING: &str =
    "warning: the config file does not set viewer_command; items are printed to stdout\n";
const EDITOR_WARNING: &str =
    "warning: the config file does not set editor_command; comments are left empty\n";

fn warnings() -> String {
    format!("{VIEWER_WARNING}{EDITOR_WARNING}")
}

/// 実行の前か途中に、リポジトリへ加える変更。
type Change = fn(&Path);

/// 対話を始める。標準エラーはパイプで受ける。
fn dialogue(dir: &Path, env: &[(&str, &str)]) -> PtySession {
    PtySession::start(dir, &["verify", "-i"], env, PtyStderr::Piped)
}

/// 入力を促す行を待ってから、入力を送る。制御文字のほかは、行にして送る。
fn answer(session: &mut PtySession, input: &str) {
    session.wait_for("> ");
    if input.ends_with(['\x03', '\x04']) {
        session.send(input);
    } else {
        session.send(&format!("{input}\n"));
    }
}

/// 対話を始めて、入力を促されるたびに `answers` を順に送り、終わりを待つ。
fn interact_env(dir: &Path, answers: &[&str], env: &[(&str, &str)]) -> Run {
    let mut session = dialogue(dir, env);
    for input in answers {
        answer(&mut session, input);
    }
    lf(session.finish())
}

fn interact(dir: &Path, answers: &[&str]) -> Run {
    interact_env(dir, answers, &[])
}

/// 対話が、何も表示せず、`errors` の文だけを標準エラーに出して exit code 2 で終わることを確かめる。
fn assert_dialogue_refused(dir: &Path, errors: &[Value]) {
    let before = (snapshot(dir), commits(dir));

    let run = run(dir, &["verify", "-i"]);

    let line = |e: &Value| format!("error: {}\n", e["message"].as_str().unwrap());
    let stderr: String = errors.iter().map(line).collect();
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (Some(2), "", stderr)
    );
    assert!((snapshot(dir), commits(dir)) == before);
}

/// 後ろから `count` 個のコミットが含むファイルを、コミットの順に返す。どれもファイルを 1 つだけ含むことを確かめる。
fn committed(dir: &Path, count: usize) -> Vec<String> {
    let range = format!("HEAD~{count}..HEAD");
    let format = "--format=tformat:commit";
    let log = git_output(dir, &["log", "--reverse", format, "--name-only", &range]);
    let commits = log.split("commit\n").skip(1);
    let files: Vec<String> = commits.map(|c| c.trim().to_string()).collect();
    assert!(files.iter().all(|f| !f.contains('\n')), "{files:?}");
    files
}

/// `from` の item を写し、番号 `n` の ID と name を付けて同じディレクトリに置く。
fn copy_item(dir: &Path, from: &str, file: &str, n: u32) {
    let content = read(dir, from);
    let line = |key: &str| {
        let mut lines = content.lines();
        lines.find(|l| l.starts_with(key)).unwrap().to_string()
    };
    let (old_id, old_name) = (line("id: "), line("name: "));
    let prefix = old_id.split(['"', '-']).nth(1).unwrap();
    let content = content
        .replace(&old_id, &format!("id: \"{}\"", id(prefix, n)))
        .replace(&old_name, &format!("name: \"項目 {n}\""));
    let path = dir.join(from).with_file_name(file);
    fs::write(path, content).unwrap();
}

/// `adr` を `docs/adr/` の `adr.md`・`b.md`・`c.md`・`d.md` の 4 本にした fixture の写し。
fn four_adrs() -> TempDir {
    four_adrs_with("")
}

/// 設定に `keys` の行を足した `four_adrs`。
fn four_adrs_with(keys: &str) -> TempDir {
    repository_with(|dir| {
        add_keys(dir, keys);
        for (file, n) in [("b.md", 30), ("c.md", 20), ("d.md", 10)] {
            copy_item(dir, ADR, file, n);
        }
    })
}

/// item の ID と name。
fn titled(dir: &Path, path: &str) -> String {
    let content = read(dir, path);
    let yaml = content.split("---\n").nth(1).unwrap();
    let fm: serde_yaml::Value = serde_yaml::from_str(yaml).unwrap();
    format!(
        "{} {}",
        fm["id"].as_str().unwrap(),
        fm["name"].as_str().unwrap()
    )
}

/// 候補を並べて、入力を促した画面。
fn choices(heading: &str, choices: &[String]) -> String {
    let choices = choices.iter().enumerate();
    let choices: String = choices
        .map(|(n, c)| format!("  {}) {c}\n", n + 1))
        .collect();
    format!("{heading}{choices}> ")
}

/// 起点の型を選ぶ画面。
fn types() -> String {
    let types = ["solution", "adr", "ubiquitous_term"].map(String::from);
    choices("Start from:\n", &types)
}

/// 候補の item の表示。
fn candidate(dir: &Path, path: &str) -> String {
    format!("{} ({path})", titled(dir, path))
}

/// 枝の 1 段を選ぶ画面。子は、パスと、確認済みの印が付くかの組で渡す。
fn branch(dir: &Path, current: &str, children: &[(&str, bool)]) -> String {
    let mark = |confirmed: bool| if confirmed { " [verified]" } else { "" };
    let children = children.iter();
    let children = children.map(|(path, confirmed)| candidate(dir, path) + mark(*confirmed));
    let this = std::iter::once("this item".to_string());
    let heading = format!("Current item: {}\n", titled(dir, current));
    choices(&heading, &this.chain(children).collect::<Vec<_>>())
}

/// fixture の `solution` の、枝の候補になる子。パスと、確認済みの印が付くかの組。
const SOL_CHILDREN: [(&str, bool); 4] = [(QA, false), (QA_UC, false), (TP, false), (UC, true)];

/// 表示した item のパスを、表示の順に返す。
fn visited(run: &Run) -> Vec<&str> {
    let lines: Vec<&str> = run.stdout.lines().collect();
    let headings = lines.windows(2).filter(|w| w[0].starts_with("> ["));
    headings.map(|w| w[1]).collect()
}

/// 一覧から選ぶ画面。
fn listed(dir: &Path, paths: &[&str]) -> String {
    let items = paths.iter().map(|p| candidate(dir, p));
    let all = std::iter::once("all".to_string());
    let all: Vec<String> = all.chain(items).collect();
    choices("Items to verify:\n", &all)
}

/// item を表示して、記録するかを選ぶ画面。
fn shown(dir: &Path, count: &str, path: &str) -> String {
    asked(dir, count, path, &printed(dir, path))
}

/// ビューアの設定が無いときの item の中身の表示。
fn printed(dir: &Path, path: &str) -> String {
    let content = read(dir, path);
    let newline = if content.ends_with('\n') { "" } else { "\n" };
    content + newline
}

/// item の見出しのあとに `body` を出して、記録するかを選ぶ画面。
fn asked(dir: &Path, count: &str, path: &str, body: &str) -> String {
    let item = format!("[{count}] {}\n{path}\n{body}", titled(dir, path));
    choices(&item, &["record", "next", "stop"].map(String::from))
}

#[test]
fn dialogue_shows_all_listed_items_in_file_name_order() {
    for (number, template) in [("2", ADR), ("3", TERM)] {
        let dir = repository_with(|dir| {
            // バイトの順は B・a-b・a・元の item で、ID の順とも、辞書の順とも違う。
            for (file, n) in [("a.md", 30), ("a-b.md", 20), ("B.md", 40)] {
                copy_item(dir, template, file, n);
            }
        });
        let parent = Path::new(template).parent().unwrap().display();
        let added = ["B.md", "a-b.md", "a.md"].map(|f| format!("{parent}/{f}"));
        let paths = [&added[0], &added[1], &added[2], template];
        let before = snapshot(dir.path());

        let run = interact(dir.path(), &[number, "1", "2", "2", "2", "2"]);

        let mut expected = types() + &listed(dir.path(), &paths);
        for (n, path) in paths.iter().enumerate() {
            expected += &shown(dir.path(), &format!("{}/4", n + 1), path);
        }
        assert_eq!((run.code, run.stdout), (Some(0), expected));
        assert_eq!(run.stderr, warnings());
        assert!(snapshot(dir.path()) == before);
        assert_eq!(commits(dir.path()), 1);
    }
}

#[test]
fn one_listed_item_is_shown_and_recorded_alone() {
    let dir = four_adrs();
    let path = "docs/adr/c.md";
    let content = read(dir.path(), path);
    fs::write(dir.path().join(path), content.trim_end()).unwrap();
    git(
        dir.path(),
        &["commit", "-q", "-a", "-m", "改行で終わらない"],
    );
    // 対象でない item の変更では拒まず、コミットにも入れない。
    append(dir.path(), ADR, "変更\n");
    let paths = [ADR, "docs/adr/b.md", path, "docs/adr/d.md"];
    let expected = types()
        + &listed(dir.path(), &paths)
        + &shown(dir.path(), "1/1", path)
        + "committed docs/adr/c.md\n";
    let before = read(dir.path(), path);

    let mut session = PtySession::start(
        dir.path(),
        &["verify", "--interactive"],
        &[],
        PtyStderr::Piped,
    );
    for input in ["2", "4", "1"] {
        answer(&mut session, input);
    }
    let run = lf(session.finish());

    assert_eq!((run.code, run.stdout), (Some(0), expected));
    let content = read(dir.path(), path);
    let recorded = with_first_verification(&before, &recorded_at(&content));
    assert_eq!(content, recorded);
    assert_eq!(committed(dir.path(), 1), [path]);
    let message = git_output(dir.path(), &["log", "-1", "--format=%B"]);
    assert_eq!(message.trim_end_matches('\n'), "docs(adr): c");
    let status = git_output(dir.path(), &["status", "--porcelain"]);
    assert_eq!(status, format!(" M {ADR}\n"));
}

#[test]
fn one_listed_term_is_shown_and_recorded_alone() {
    let other = "docs/ubiquitous-language/a.md";
    let dir = repository_with(|dir| copy_item(dir, TERM, "a.md", 20));
    let expected = types()
        + &listed(dir.path(), &[other, TERM])
        + &shown(dir.path(), "1/1", TERM)
        + &format!("committed {TERM}\n");
    let before = read(dir.path(), TERM);

    let run = interact(dir.path(), &["3", "3", "1"]);

    assert_eq!((run.code, run.stdout), (Some(0), expected));
    let content = read(dir.path(), TERM);
    let recorded = with_first_verification(&before, &recorded_at(&content));
    assert_eq!(content, recorded);
    assert_eq!(committed(dir.path(), 1), [TERM]);
    assert_eq!(message(dir.path()), "docs(ubiquitous_term): term");
    assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
}

#[test]
fn input_that_is_not_a_choice_is_asked_again() {
    let dir = repository();
    let wrong = ["", "0", "4", "x", "-1", "+1", "1 2", "99999999999999999999"];

    let run = interact(dir.path(), &[&wrong[..], &[" 2 ", "3", "1", "2"]].concat());

    let again = |count: usize| format!("enter a number from 1 to {count}\n> ");
    let expected = types()
        + &again(3).repeat(wrong.len())
        + &listed(dir.path(), &[ADR])
        + &again(2)
        + &shown(dir.path(), "1/1", ADR);
    assert_eq!((run.code, run.stdout), (Some(0), expected));
}

/// `adr` から張り、再確認待ちを伝える独自の relation `adopts` を設定に足す。
fn add_adopts(dir: &Path) {
    let relations = "propagating_relations: [adopts]
custom:
  relations:
    - {id: adopts, display_name: Adopts, inverse: is_adopted_by, direction: upstream, primary: true}
    - {id: is_adopted_by, display_name: Is adopted by, inverse: adopts, direction: downstream, primary: false}
  item_types:
    - id: adr
      allowed_targets:
        - {relation: adopts, targets: [spec]}
";
    replace(dir, CONFIG, "custom:\n  item_types:\n", relations);
}

/// 一覧に出るかを確かめる item。確認の by と at、再確認待ちを伝える上流を持つか、status、一覧に出るかの組。
type Case<'a> = (&'a [(&'a str, &'a str)], bool, &'a str, bool);

#[test]
fn list_holds_only_active_items_without_a_current_human_verification() {
    const HUMAN: &str = "human:bob";
    const AGENT: &str = "claude-code/x";
    // 上流の generated.at と、その前の時刻。
    const CHANGED: &str = "2026-01-15T09:00:00+09:00";
    const EARLY: &str = "2026-01-05T09:00:00+09:00";
    let adopts = format!("adopts:\n  - \"{}\"\n", id("SPEC", 13));
    let cases: [Case; 13] = [
        (&[], false, "draft", true),
        (&[], false, "deprecated", false),
        (&[(HUMAN, BEFORE)], false, "stable", true),
        (&[(HUMAN, MADE)], false, "stable", false),
        (&[(HUMAN, MADE)], false, "deprecated", false),
        (&[(AGENT, AFTER)], false, "stable", true),
        (&[(HUMAN, BEFORE), (AGENT, AFTER)], false, "stable", true),
        // 上流が、人の確認のあとで変わった。
        (&[(HUMAN, EARLY)], true, "stable", true),
        (&[(HUMAN, CHANGED)], true, "stable", false),
        (&[(HUMAN, AFTER)], true, "stable", false),
        // エージェントの確認も基準時刻を進める。
        (&[(HUMAN, EARLY), (AGENT, AFTER)], true, "stable", false),
        // 最も新しい確認が中央にある。
        (
            &[(HUMAN, MADE), (HUMAN, AFTER), (HUMAN, EARLY)],
            true,
            "stable",
            false,
        ),
        (
            &[(HUMAN, MADE), (HUMAN, EARLY), (HUMAN, MADE)],
            true,
            "stable",
            true,
        ),
    ];
    let path = |n: usize| format!("docs/adr/x{n:02}.md");
    let dir = repository_with(|dir| {
        add_adopts(dir);
        replace(dir, "docs/specs/spec.md", MADE, CHANGED);
        for (n, (verified, upstream, status, _)) in cases.iter().enumerate() {
            let path = path(n);
            let file = path.rsplit('/').next().unwrap();
            copy_item(dir, ADR, file, 20 + n as u32);
            let element = |(by, at): &(&str, &str)| format!("  - by: \"{by}\"\n    at: \"{at}\"\n");
            let mut lines: String = verified.iter().map(element).collect();
            if !lines.is_empty() {
                lines.insert_str(0, "verified:\n");
            }
            if *upstream {
                lines += &adopts;
            }
            replace(
                dir,
                &path,
                "status: stable\n",
                &format!("status: {status}\n{lines}"),
            );
        }
    });

    let run = interact(dir.path(), &["2", "99", "\x04"]);

    let listed_paths = cases.iter().enumerate().filter(|(_, case)| case.3);
    let listed_paths: Vec<String> = listed_paths.map(|(n, _)| path(n)).collect();
    let paths = std::iter::once(ADR).chain(listed_paths.iter().map(String::as_str));
    let paths: Vec<&str> = paths.collect();
    let expected = types() + &listed(dir.path(), &paths);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(run.stdout.starts_with(&expected), "{}", run.stdout);
}

#[test]
fn empty_list_has_nothing_to_verify() {
    for (number, path) in [("2", ADR), ("3", TERM)] {
        let verified = |dir: &Path| add_lines(dir, path, &format!("verified:\n{}", element(MADE)));
        let deprecated = |dir: &Path| replace(dir, path, "status: stable", "status: deprecated");
        let changes: [&dyn Fn(&Path); 2] = [&verified, &deprecated];
        for change in changes {
            let dir = repository_with(change);

            let run = interact(dir.path(), &[number]);

            let expected = types() + "nothing to verify\n";
            assert_eq!((run.code, run.stdout), (Some(0), expected));
            assert_eq!(run.stderr, warnings());
            assert_eq!(commits(dir.path()), 1);
        }
    }
}

#[test]
fn graph_without_items_has_nothing_to_verify() {
    let dir = repository_with(|dir| {
        for path in snapshot(dir).keys().filter(|path| path.ends_with(".md")) {
            fs::remove_file(dir.join(path)).unwrap();
        }
    });
    for number in ["1", "2", "3"] {
        let run = interact(dir.path(), &[number]);

        let expected = types() + "nothing to verify\n";
        assert_eq!((run.code, run.stdout), (Some(0), expected));
        assert_eq!(run.stderr, warnings());
    }
}

/// fixture の確認済みの item の確認を除く。
fn unverify(dir: &Path, path: &str) {
    replace(dir, path, &format!("verified:\n{}", element(MADE)), "");
}

#[test]
fn only_candidate_solution_is_the_root_without_asking() {
    // 対象の残らない solution は、確認済みでも deprecated でも候補に数えない。
    let others = |dir: &Path| {
        copy_item(dir, SOL, "a.md", 20);
        copy_item(dir, SOL, "b.md", 21);
        unverify(dir, "docs/solution/b.md");
        replace(
            dir,
            "docs/solution/b.md",
            "status: stable",
            "status: deprecated",
        );
    };
    let dir = repository_with(|dir| {
        others(dir);
        unverify(dir, SOL);
    });
    let body = printed(dir.path(), SOL) + SOL_QUESTIONS;
    let first = types() + &branch(dir.path(), SOL, &SOL_CHILDREN);
    let expected = first.clone()
        + &asked(dir.path(), "1/11", SOL, &body)
        + &shown(dir.path(), "2/11", QA)
        + &format!("committed {SOL}\n");
    let run = interact(dir.path(), &["1", "1", "1", "3"]);
    assert_eq!((run.code, run.stdout), (Some(0), expected));
    assert_eq!(committed(dir.path(), 1), [SOL]);

    // 確認済みの根は、表示せずに、下流の対象から始める。
    let dir = repository_with(others);
    let run = interact(dir.path(), &["1", "1", "3"]);
    let expected = first + &shown(dir.path(), "1/10", QA);
    assert_eq!((run.code, run.stdout), (Some(0), expected));
}

#[test]
fn candidate_solutions_are_listed_in_id_order() {
    let dir = repository_with(|dir| {
        for (file, n) in [("b.md", 20), ("a.md", 30), ("c.md", 40)] {
            copy_item(dir, SOL, file, n);
        }
        unverify(dir, "docs/solution/b.md");
        unverify(dir, "docs/solution/a.md");
    });
    let item = |path: &str| candidate(dir.path(), path);
    // fixture の solution は確認済みで、下流に対象が残る。c.md には対象が残らない。
    let roots = [
        item(SOL) + " [verified]",
        item("docs/solution/b.md"),
        item("docs/solution/a.md"),
    ];
    let screens = types() + &choices("Choose a solution:\n", &roots);

    let confirmed = interact(dir.path(), &["1", "1", "1", "3"]);
    let unconfirmed = interact(dir.path(), &["1", "3", "2"]);

    let expected =
        screens.clone() + &branch(dir.path(), SOL, &SOL_CHILDREN) + &shown(dir.path(), "1/10", QA);
    assert_eq!((confirmed.code, confirmed.stdout), (Some(0), expected));
    let path = "docs/solution/a.md";
    let body = printed(dir.path(), path) + SOL_QUESTIONS;
    let expected = screens + &asked(dir.path(), "1/1", path, &body);
    assert_eq!((unconfirmed.code, unconfirmed.stdout), (Some(0), expected));
}

#[test]
fn solution_without_reachable_targets_is_not_a_candidate() {
    // solution の下流では要件だけが対象に残り、そこへは deprecated の use_case を経由してしか届かない。
    let unreachable = |dir: &Path| {
        for path in UNVERIFIED.into_iter().filter(|p| *p != REQ) {
            confirm(dir, path, MADE);
        }
        replace(dir, UC, "status: stable", "status: deprecated");
    };
    let dir = repository_with(unreachable);
    let run = interact(dir.path(), &["1"]);
    let expected = types() + "nothing to verify\n";
    assert_eq!((run.code, run.stdout), (Some(0), expected));

    // ほかに候補が 1 本あれば、選ばせずにそれを根にする。
    let other = "docs/solution/a.md";
    let dir = repository_with(|dir| {
        unreachable(dir);
        copy_item(dir, SOL, "a.md", 20);
        unverify(dir, other);
    });
    let run = interact(dir.path(), &["1", "2"]);
    let body = printed(dir.path(), other) + SOL_QUESTIONS;
    let expected = types() + &asked(dir.path(), "1/1", other, &body);
    assert_eq!((run.code, run.stdout), (Some(0), expected));
}

#[test]
fn branch_is_shown_from_upstream_by_the_longest_path_and_id() {
    // 設計は、同じ層の 2 つの要件から届く。ケースは、計画からは 2 段、リスクからは 5 段で届く。
    let other = "docs/requirements/a.md";
    let dir = repository_with(|dir| {
        unverify(dir, SOL);
        copy_item(dir, REQ, "a.md", 20);
        let both = format!("satisfies:\n  - \"{}\"\n", id("REQ", 20));
        replace(dir, DSG, "satisfies:\n", &both);
    });
    // 2 つの quality の順は、name の順ともパスの順とも違う。
    let order = [
        SOL, QA, QA_UC, TP, INF, REQ, other, SPEC, DSG, RISK, TC, CASE,
    ];

    let run = interact(dir.path(), &[&["1", "1"][..], &["2"; 12]].concat());

    let mut expected = types() + &branch(dir.path(), SOL, &SOL_CHILDREN);
    for (n, path) in order.iter().enumerate() {
        let questions = if *path == SOL { SOL_QUESTIONS } else { "" };
        let body = printed(dir.path(), path) + questions;
        expected += &asked(dir.path(), &format!("{}/12", n + 1), path, &body);
    }
    assert_eq!((run.code, run.stdout), (Some(0), expected));
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn branch_is_decided_at_any_step_and_holds_the_path_and_everything_below() {
    let dir = repository_with(|dir| {
        unverify(dir, SOL);
        unverify(dir, UC);
    });
    // 枝の外の item の変更では拒まない。
    append(dir.path(), SPEC, "変更\n");
    let sol = [(QA, false), (QA_UC, false), (TP, false), (UC, false)];
    let sol = branch(dir.path(), SOL, &sol);
    let uc = branch(dir.path(), UC, &[(REQ, false), (SPEC, false)]);
    let req = branch(dir.path(), REQ, &[(DSG, false), (RISK, false)]);
    let risk = branch(dir.path(), RISK, &[(TC, false)]);
    let tc = branch(dir.path(), TC, &[(CASE, false)]);
    let tp = branch(dir.path(), TP, &[(CASE, false)]);
    let down = [&sol, &uc, &req, &risk, &tc];
    for (chosen, screens, expected) in [
        // 途中の段で決める。経路の item の、選ばなかった子の仕様は入らない。
        (
            &["5", "2", "1"][..],
            &down[..3],
            &[SOL, UC, REQ, DSG, RISK, TC, CASE][..],
        ),
        // 子の無い item まで降りれば、選ばせずに決まる。
        (
            &["5", "2", "3", "2", "2"],
            &down,
            &[SOL, UC, REQ, RISK, TC, CASE],
        ),
        (&["5", "2", "2"], &down[..3], &[SOL, UC, REQ, DSG]),
        // 同じケースへ、別の親からも降りられる。
        (&["4", "2"], &[&sol, &tp], &[SOL, TP, CASE]),
    ] {
        let skips = vec!["2"; expected.len()];

        let run = interact(dir.path(), &[&["1"], chosen, &skips].concat());

        assert_eq!(run.code, Some(0), "{run:?}");
        let screens: String = screens.iter().map(|s| s.as_str()).collect();
        let first = format!("{}{screens}[1/{}] ", types(), expected.len());
        assert!(run.stdout.starts_with(&first), "{}", run.stdout);
        assert_eq!(visited(&run), expected);
    }
}

/// fixture の、人の確認を持たない item のうち `adr` と用語のほか。
const UNVERIFIED: [&str; 10] = [QA, QA_UC, TP, INF, REQ, SPEC, DSG, RISK, TC, CASE];

/// item に、`at` の人の確認を足す。
fn confirm(dir: &Path, path: &str, at: &str) {
    add_lines(dir, path, &format!("verified:\n{}", element(at)));
}

#[test]
fn branch_marks_only_confirmed_candidates_with_targets_below() {
    let [stale, done, deprecated, unverified] =
        ["a", "b", "c", "d"].map(|name| format!("docs/use-cases/{name}.md"));
    let dir = repository_with(|dir| {
        for (file, n) in [("a.md", 20), ("b.md", 30), ("c.md", 40), ("d.md", 50)] {
            copy_item(dir, UC, file, n);
        }
        // 確認のあとで、上流の solution が変わった a.md だけが再確認待ちになる。
        for path in [SOL, UC, &done] {
            replace(dir, path, MADE, AFTER);
        }
        replace(dir, &deprecated, "status: stable", "status: deprecated");
        unverify(dir, &unverified);
        copy_item(dir, REQ, "a.md", 20);
        replace(dir, "docs/requirements/a.md", &id("UC", 2), &id("UC", 40));
        for path in UNVERIFIED.into_iter().filter(|p| *p != REQ) {
            confirm(dir, path, AFTER);
        }
    });

    let run = interact(dir.path(), &["1", "1", "2", "2", "2"]);

    let children = [(UC, true), (&stale, false), (&unverified, false)];
    let first = types() + &branch(dir.path(), SOL, &children);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(run.stdout.starts_with(&first), "{}", run.stdout);
    assert_eq!(visited(&run), [&stale, &unverified, REQ]);
}

#[test]
fn items_reached_only_through_a_deprecated_item_are_left_out() {
    let dir = repository_with(|dir| replace(dir, UC, "status: stable", "status: deprecated"));

    let run = interact(dir.path(), &["1", "1", "2", "2", "2", "2", "2"]);

    // ケースへは、deprecated の use_case の下流からも、計画からも届く。層は、計画からの経路だけで決まる。
    let first = types() + &branch(dir.path(), SOL, &SOL_CHILDREN[..3]);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(run.stdout.starts_with(&first), "{}", run.stdout);
    assert_eq!(visited(&run), [QA, QA_UC, TP, CASE, INF]);
}

/// `related` が足す、`depends_on` で要件を指す要件。
const PEER_REQ: &str = "docs/requirements/r.md";

/// 再確認待ちを伝えない relation を持つ item と、独自の relation `adopts` で仕様を指す `adr` を足す。
fn related(dir: &Path, declared: bool) {
    add_adopts(dir);
    if !declared {
        replace(dir, CONFIG, "propagating_relations: [adopts]\n", "");
    }
    copy_item(dir, REQ, "r.md", 20);
    for (file, n, relation) in [("b.md", 20, "supersedes"), ("c.md", 30, "references")] {
        copy_item(dir, ADR, file, n);
        let path = format!("docs/adr/{file}");
        let line = format!("{relation}:\n  - \"{}\"\n", id("ADR", 4));
        add_lines(dir, &path, &line);
    }
    for (path, relation, upstream) in [
        (PEER_REQ, "depends_on", id("REQ", 3)),
        (ADR, "adopts", id("SPEC", 13)),
    ] {
        add_lines(dir, path, &format!("{relation}:\n  - \"{upstream}\"\n"));
    }
}

const ADRS: [&str; 3] = [ADR, "docs/adr/b.md", "docs/adr/c.md"];

#[test]
fn confirmed_items_become_targets_when_a_direct_upstream_changes() {
    // 変わった item と、adopts の伝播を宣言するかと、solution の枝で再確認待ちになる item。
    let cases: [(&str, bool, &[&str]); 11] = [
        (SOL, true, &[QA, QA_UC, TP, UC]),
        (UC, true, &[REQ, PEER_REQ, SPEC]),
        (REQ, true, &[DSG, RISK]),
        (RISK, true, &[TC]),
        (TC, true, &[CASE]),
        (TP, true, &[CASE]),
        (QA, true, &[INF]),
        (SPEC, true, &[ADR]),
        (SPEC, false, &[]),
        (PEER_REQ, true, &[]),
        (ADR, true, &[]),
    ];
    for (changed, declared, expected) in cases {
        let dir = repository_with(|dir| {
            related(dir, declared);
            for path in UNVERIFIED.into_iter().chain([PEER_REQ]).chain(ADRS) {
                confirm(dir, path, MADE);
            }
            replace(dir, changed, MADE, AFTER);
        });
        if expected.is_empty() {
            let nothing = types() + "nothing to verify\n";
            for start in ["1", "2"] {
                let run = interact(dir.path(), &[start]);
                assert_eq!((run.code, &run.stdout), (Some(0), &nothing), "{changed}");
            }
            continue;
        }
        let skips = vec!["2"; expected.len()];

        let run = interact(dir.path(), &[&["1", "1"], &skips[..]].concat());

        assert_eq!(run.code, Some(0), "{changed}: {run:?}");
        assert_eq!(visited(&run), expected, "{changed}");
    }
}

#[test]
fn branch_goes_down_only_the_relations_that_propagate() {
    for declared in [true, false] {
        // 対象は、2 つの要件と 3 つの adr である。
        let dir = repository_with(|dir| {
            related(dir, declared);
            for path in UNVERIFIED.into_iter().filter(|p| *p != REQ) {
                confirm(dir, path, MADE);
            }
        });
        let mut children = vec![(REQ, false), (PEER_REQ, false)];
        if declared {
            children.push((SPEC, true));
        }
        let first =
            types() + &branch(dir.path(), SOL, &[(UC, true)]) + &branch(dir.path(), UC, &children);

        // 要件を justifies と depends_on で指す item は、子にも対象にもならない。
        let run = interact(dir.path(), &["1", "2", "2", "2"]);
        let expected = first.clone() + &shown(dir.path(), "1/1", REQ);
        assert_eq!((run.code, run.stdout), (Some(0), expected));

        if declared {
            // adr を supersedes と references で指す item も同じである。
            let run = interact(dir.path(), &["1", "2", "4", "2", "2"]);
            let spec = branch(dir.path(), SPEC, &[(ADR, false)]);
            let expected = first + &spec + &shown(dir.path(), "1/1", ADR);
            assert_eq!((run.code, run.stdout), (Some(0), expected));
        }
    }
}

#[test]
fn branch_is_committed_in_the_order_of_the_records() {
    let dir = repository();

    let run = interact(dir.path(), &["1", "1", "2", "2", "1", "2", "1", "3"]);

    // 計画は要件より浅い層にあるが、ID とファイル名とパスの順では後になる。
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(visited(&run), [QA, QA_UC, TP, INF, REQ, SPEC]);
    assert_eq!(committed(dir.path(), 2), [TP, REQ]);
    assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
}

#[test]
fn dialogue_ends_at_the_prompts_of_the_root_and_the_branch() {
    let dir = repository_with(|dir| {
        copy_item(dir, SOL, "a.md", 20);
        unverify(dir, "docs/solution/a.md");
    });
    let before = snapshot(dir.path());
    // 根の一覧と、根の段と、use_case の段。
    for chosen in [&["1"][..], &["1", "1"], &["1", "1", "5"]] {
        // 2 つめは、番号のあとに Enter を押さずに入力を終える。
        for (end, code) in [("\x04", 0), ("1\x04\x04", 0), ("\x03", 130)] {
            let run = interact(dir.path(), &[chosen, &[end]].concat());

            assert_eq!((run.code, &run.stderr), (Some(code), &warnings()));
            assert_eq!(visited(&run), [""; 0]);
            // 選んだことにして次の画面へ進まない。
            assert_eq!(run.stdout.matches("\n> ").count(), chosen.len() + 1);
            assert!(snapshot(dir.path()) == before);
            assert_eq!(commits(dir.path()), 1);
        }
    }
}

#[test]
fn only_chosen_items_are_recorded_until_the_dialogue_stops() {
    // 3 つめは、番号のあとに Enter を押さずに入力を終える。
    for stop in ["3", "\x04", "1\x04\x04"] {
        let editor = TestCommand::new("");
        let dir = four_adrs_with(&editor.key("editor_command"));
        let before = snapshot(dir.path());
        let mut session = dialogue(dir.path(), &[]);
        answer(&mut session, "2");
        answer(&mut session, "1");
        session.wait_for("[1/4]");
        session.wait_for("> ");
        // 記録する時刻が、対話を始めた時刻と違う秒になるまで待つ。
        std::thread::sleep(Duration::from_millis(1100));
        let chosen = Local::now() - TimeDelta::seconds(1);
        session.send("1\n");
        answer(&mut session, "2");
        session.wait_for("[3/4]");
        answer(&mut session, stop);

        let run = lf(session.finish());

        assert_eq!((run.code, run.stderr.as_str()), (Some(0), VIEWER_WARNING));
        assert!(!run.stdout.contains("[4/4]"), "{}", run.stdout);
        // 記録すると選んだ item でだけ、エディタを開く。
        assert_eq!(editor.calls().len(), 1);
        let content = read(dir.path(), ADR);
        let at = recorded_at(&content);
        let first = String::from_utf8(before[ADR].clone()).unwrap();
        assert_eq!(content, with_first_verification(&first, &at));
        assert!(DateTime::parse_from_rfc3339(&at).unwrap() >= chosen, "{at}");
        let mut after = snapshot(dir.path());
        after.insert(ADR.to_string(), before[ADR].clone());
        assert!(after == before);
        assert_eq!(commits(dir.path()), 2);
        assert_eq!(committed(dir.path(), 1), [ADR]);
        assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
    }
}

#[test]
fn interrupt_at_a_prompt_commits_the_records_and_exits_130() {
    // キーで送る SIGINT と、プロセスに送る SIGINT。
    for key in [Some("\x03"), Some("1\x03"), None] {
        for recorded in [0, 2] {
            let dir = four_adrs();
            let mut session = dialogue(dir.path(), &[]);
            if recorded > 0 {
                // 記録の順は、ID の順と逆になる。
                for input in ["2", "1", "2", "1", "1"] {
                    answer(&mut session, input);
                }
            }
            session.wait_for("> ");

            match key {
                Some(key) => session.send(key),
                None => session.interrupt(),
            }
            let run = session.finish();

            assert_eq!((run.code, &run.stderr), (Some(130), &warnings()), "{run:?}");
            assert_eq!(commits(dir.path()), 1 + recorded);
            let expected = ["docs/adr/b.md", "docs/adr/c.md"];
            assert_eq!(committed(dir.path(), recorded), expected[..recorded]);
            assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
        }
    }
}

#[test]
fn failed_record_ends_the_dialogue_after_committing_the_earlier_ones() {
    let path = "docs/adr/b.md";
    let changes: [(Change, &str); 2] = [
        (
            |dir| {
                let file = dir.join("docs/adr/b.md");
                fs::set_permissions(file, fs::Permissions::from_mode(0o444)).unwrap();
            },
            "error: cannot write {path}: ",
        ),
        (
            |dir| append(dir, "docs/adr/b.md", "変更\n"),
            "error: {path} changed while verify was running\n",
        ),
    ];
    for (change, message) in changes {
        let dir = four_adrs();
        let mut session = dialogue(dir.path(), &[]);
        for input in ["2", "1", "1"] {
            answer(&mut session, input);
        }
        session.wait_for("[2/4]");
        session.wait_for("> ");
        change(dir.path());
        let changed = read(dir.path(), path);

        session.send("1\n");
        let run = session.finish();

        assert_eq!(run.code, Some(2), "{run:?}");
        let message = message.replace("{path}", &absolute(dir.path(), path));
        let expected = warnings() + &message;
        assert!(run.stderr.starts_with(&expected), "{}", run.stderr);
        assert_eq!(run.stderr.lines().count(), 3, "{}", run.stderr);
        assert!(!run.stdout.contains("[3/4]"), "{}", run.stdout);
        assert_eq!(read(dir.path(), path), changed);
        assert_eq!(commits(dir.path()), 2);
        assert_eq!(committed(dir.path(), 1), [ADR]);
    }
}

#[test]
fn error_that_stopped_the_dialogue_comes_before_the_failed_commits() {
    let path = "docs/adr/b.md";
    let dir = four_adrs();
    write_script(&dir.path().join(".git/hooks/pre-commit"), "exit 1");
    let mut session = dialogue(dir.path(), &[]);
    for input in ["2", "1", "1"] {
        answer(&mut session, input);
    }
    session.wait_for("[2/4]");
    session.wait_for("> ");
    append(dir.path(), path, "変更\n");

    session.send("1\n");
    let run = session.finish();

    let changed = absolute(dir.path(), path);
    let failed = absolute(dir.path(), ADR);
    let errors = format!(
        "error: {changed} changed while verify was running\nerror: cannot commit {failed}: git commit failed: exited with status 1\n"
    );
    assert_eq!((run.code, run.stderr), (Some(2), warnings() + &errors));
    assert!(read(dir.path(), ADR).contains("human:alice"));
    assert_eq!(commits(dir.path()), 1);
}

/// `git` の代わりに `PATH` の先頭に置くコマンド。コミットのときだけ `commit` を、状態を調べるときだけ `status` を実行する。
struct FakeGit {
    dir: TempDir,
}

impl FakeGit {
    fn new(commit: &str, status: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let script = format!(
            "here=${{0%/*}}\nPATH=${{PATH#*:}}\ncase \" $* \" in\n*' commit '*) {commit} ;;\n*' status '*) {status} ;;\nesac\nexec git \"$@\""
        );
        write_script(&dir.path().join("git"), &script);
        Self { dir }
    }

    fn path(&self) -> String {
        let path = std::env::var("PATH").unwrap();
        format!("{}:{path}", self.dir.path().display())
    }
}

#[test]
fn failed_commits_keep_their_records_and_the_others_are_committed() {
    // 最後の 1 本のほかのコミットを失敗させる。
    let hook = |fail: &str| {
        format!("case $(git diff --cached --name-only) in */d.md) ;; *) {fail} ;; esac")
    };
    let fake = FakeGit::new("case $* in */d.md) ;; *) exit 130 ;; esac", ":");
    for (hook, fake, reason) in [
        (
            Some(hook("exit 1")),
            None,
            "git commit failed: exited with status 1",
        ),
        (
            Some(hook("kill -INT $PPID")),
            None,
            "git commit was interrupted",
        ),
        (None, Some(&fake), "git commit was interrupted"),
    ] {
        let path = path_env(fake);
        for ending in ["2", "\x03"] {
            let dir = four_adrs();
            copy_item(dir.path(), ADR, "e.md", 50);
            git(dir.path(), &["add", "-A"]);
            git(dir.path(), &["commit", "-q", "-m", "e"]);
            if let Some(hook) = &hook {
                write_script(&dir.path().join(".git/hooks/pre-commit"), hook);
            }
            let before = read(dir.path(), "docs/adr/b.md");

            let answers = ["2", "1", "1", "1", "2", "1", ending];
            let run = interact_env(dir.path(), &answers, &[("PATH", &path)]);

            let failed = [ADR, "docs/adr/b.md"];
            let error = |path: &str| {
                let path = absolute(dir.path(), path);
                format!("error: cannot commit {path}: {reason}\n")
            };
            let expected = warnings() + &failed.map(error).concat();
            assert_eq!((run.code, run.stderr), (Some(2), expected), "{ending:?}");
            assert!(run.stdout.ends_with("committed docs/adr/d.md\n"));
            assert_eq!(commits(dir.path()), 3);
            assert_eq!(committed(dir.path(), 1), ["docs/adr/d.md"]);
            let content = read(dir.path(), "docs/adr/b.md");
            let recorded = with_first_verification(&before, &recorded_at(&content));
            assert_eq!(content, recorded);
            let status = git_output(dir.path(), &["status", "--porcelain"]);
            assert_eq!(status, format!(" M {ADR}\n M docs/adr/b.md\n"));
        }
    }
}

/// コミットしてから割り込みで終わる git を、hook と代わりのコマンドで用意する。コマンドを使わないときは `None` を返す。
fn interrupted_after_commit(dir: &Path, by_signal: bool) -> Option<FakeGit> {
    if by_signal {
        let hook = dir.join(".git/hooks/post-commit");
        write_script(&hook, "kill -INT $PPID");
        return None;
    }
    Some(FakeGit::new("git \"$@\" && exit 130", ":"))
}

/// コミットせずに割り込みで終わる git を、`interrupted_after_commit` と同じに用意する。
fn interrupted_before_commit(dir: &Path, by_signal: bool) -> Option<FakeGit> {
    if by_signal {
        let hook = dir.join(".git/hooks/pre-commit");
        write_script(&hook, "kill -INT $PPID");
        return None;
    }
    Some(FakeGit::new("exit 130", ":"))
}

fn path_env(git: Option<&FakeGit>) -> String {
    git.map_or_else(|| std::env::var("PATH").unwrap(), FakeGit::path)
}

#[test]
fn commit_done_before_an_interrupt_is_not_a_failure() {
    for by_signal in [true, false] {
        let dir = four_adrs();
        let git = interrupted_after_commit(dir.path(), by_signal);
        let env = [("PATH", path_env(git.as_ref()))];
        let env = env.each_ref().map(|(k, v)| (*k, v.as_str()));
        let run = interact_env(dir.path(), &["2", "1", "1", "1", "3"], &env);
        assert_eq!((run.code, run.stderr), (Some(0), warnings()));
        assert_eq!(committed(dir.path(), 2), [ADR, "docs/adr/b.md"]);

        let before = read(dir.path(), DSG);
        let run = run_env(dir.path(), &["--json", "verify", DSG], &env);
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
        let v = envelope(&run);
        assert_eq!(v["results"][0]["result"]["items"][0]["label"], DSG);
        let content = read(dir.path(), DSG);
        let recorded = with_first_verification(&before, &recorded_at(&content));
        assert_eq!(content, recorded);
        assert_eq!(committed(dir.path(), 1), [DSG]);
        assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
    }
}

/// `verify <item>` の実行が、何も残さずに中断の exit code で終わることを、`--json` と text の両方で確かめる。
fn assert_interrupted(dir: &Path, args: &[&str], env: &[(&str, &str)]) {
    let message = "verify was interrupted; nothing is recorded";
    let before = snapshot(dir);

    let text = run_env(dir, args, env);
    let json = run_env(dir, &[&["--json"], args].concat(), env);

    assert_eq!((text.code, text.stdout.as_str()), (Some(130), ""));
    assert_eq!(text.stderr, format!("error: {message}\n"));
    assert_eq!((json.code, json.stderr.as_str()), (Some(130), ""));
    let v = envelope(&json);
    assert_eq!((&v["results"], &v["dryRun"]), (&json!([]), &json!(false)));
    assert_eq!(
        (&v["command"], &v["status"]),
        (&json!("verify"), &json!("error"))
    );
    assert_eq!(v["info"]["humanId"], "human:alice", "{v}");
    let errors = v["errors"].as_array().unwrap();
    assert_error(errors, "E_MITODOKE_INTERRUPTED", message);
    assert!(snapshot(dir) == before);
    assert_eq!(commits(dir), 1);
    assert_eq!(git_output(dir, &["status", "--porcelain"]), "");
}

#[test]
fn interrupted_commit_of_an_item_restores_the_file_and_exits_130() {
    let editor = TestCommand::new("");
    for by_signal in [true, false] {
        for args in [&["verify", DSG][..], &["verify", DSG, "-e"]] {
            let dir = repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
            let git = interrupted_before_commit(dir.path(), by_signal);
            let path = path_env(git.as_ref());
            assert_interrupted(dir.path(), args, &[("PATH", &path)]);
        }
    }
}

#[test]
fn interrupted_commit_that_cannot_be_settled_exits_two() {
    // 元の内容に戻せない。
    let dir = repository();
    write_script(
        &dir.path().join(".git/hooks/pre-commit"),
        &format!("rm {DSG}; mkdir {DSG}; kill -INT $PPID"),
    );
    let v = json_run(dir.path(), &["verify", DSG], 2);
    let path = absolute(dir.path(), DSG);
    let message = v["errors"][0]["message"].as_str().unwrap();
    let expected = format!("git commit was interrupted; cannot restore {path}: ");
    assert!(message.starts_with(&expected), "{message}");

    // コミットのあとの git status だけが失敗し、コミットできたかが分からない。
    let git = FakeGit::new(
        ": >\"$here/done\"; exit 130",
        "if [ -e \"$here/done\" ]; then echo 'fatal: x' >&2; exit 128; fi",
    );
    let fake = git.path();
    let env = [("PATH", fake.as_str())];
    let dir = repository();
    let before = snapshot(dir.path());
    let run = run_env(dir.path(), &["--json", "verify", DSG], &env);
    assert_eq!(run.code, Some(2), "{run:?}");
    let path = absolute(dir.path(), DSG);
    let message = format!("cannot commit {path}: git status failed: x");
    let v = envelope(&run);
    assert_error(v["errors"].as_array().unwrap(), "E_IO", &message);
    assert!(snapshot(dir.path()) == before);

    fs::remove_file(git.dir.path().join("done")).unwrap();
    let run = interact_env(dir.path(), &["2", "1", "1"], &env);
    let path = absolute(dir.path(), ADR);
    let message = format!("error: cannot commit {path}: git status failed: x\n");
    assert_eq!((run.code, run.stderr), (Some(2), warnings() + &message));
    assert!(read(dir.path(), ADR).contains("human:alice"));
}

#[test]
fn interrupt_is_taken_only_after_the_item_is_written_or_the_dialogue_starts() {
    let start = |dir: &Path, args: &[&str]| {
        let args = [&["verify"], args].concat();
        let mut session = PtySession::start(dir, &args, &[], PtyStderr::Terminal);
        session.wait_for("waiting");
        session
    };
    // 記録を書く前と、対話を始める前は、SIGINT の既定の動作で終わる。
    let wait = "human_id_command:\n  - {command: sh, args: [-c, 'echo waiting >&2; sleep 30']}\n";
    let editor = TestCommand::new("");
    let dir = repository_with(|dir| {
        set_command(dir, wait);
        add_keys(dir, &editor.key("editor_command"));
    });
    let before = snapshot(dir.path());
    for args in [&[DSG][..], &[DSG, "-e"], &["-i"]] {
        let mut session = start(dir.path(), args);
        session.send("\x03");
        let run = session.finish();
        assert_eq!(run.code, None, "{run:?}");
        assert!(snapshot(dir.path()) == before);
    }

    // 書いたあとは、git が割り込みで終わったときだけ中断になる。
    let dir = repository();
    let hook = dir.path().join(".git/hooks/pre-commit");
    write_script(&hook, "echo waiting >&2; sleep 30");
    let before = snapshot(dir.path());
    let mut session = start(dir.path(), &[DSG]);
    session.send("\x03");
    let run = session.finish();
    assert_eq!(run.code, Some(130), "{run:?}");
    assert!(snapshot(dir.path()) == before);

    let outside = tempfile::tempdir().unwrap();
    let go = outside.path().join("go");
    let wait = format!(
        "echo waiting >&2; while [ ! -e '{}' ]; do sleep 0.05; done",
        go.display()
    );
    write_script(&hook, &wait);
    let session = start(dir.path(), &[DSG]);
    session.interrupt();
    fs::write(go, "").unwrap();
    let run = session.finish();
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(committed(dir.path(), 1), [DSG]);
}

#[test]
fn targets_that_cannot_be_recorded_are_all_named_before_any_item_is_shown() {
    let inline = format!("verified: [{{by: \"claude-code/x\", at: \"{AFTER}\"}}]\n");
    let b = "docs/adr/b.md";
    let unrecordable = repository_with(|dir| {
        copy_item(dir, ADR, "b.md", 30);
        copy_item(dir, ADR, "c.md", 20);
        add_lines(dir, ADR, &inline);
        add_lines(dir, b, &inline);
    });
    let reason = |path: &str, item: String| {
        let path = absolute(unrecordable.path(), path);
        format!("error: {item} ({path}): has a verified written inline\n")
    };
    let unrecordable_errors = reason(ADR, id("ADR", 4)) + &reason(b, id("ADR", 30));
    let changes: [Change; 3] = [
        |dir| {
            append(dir, "docs/adr/b.md", "変更\n");
            append(dir, ADR, "変更\n");
        },
        |dir| git(dir, &["rm", "-q", "--cached", ADR, "docs/adr/b.md"]),
        |dir| {
            git(dir, &["rm", "-q", "--cached", ADR, "docs/adr/b.md"]);
            fs::write(dir.join(".gitignore"), "/docs/adr/\n").unwrap();
        },
    ];
    // 対象のうち 1 本だけが、ブロックのリストの中にインラインで書いた要素を持つ。
    let one = repository_with(|dir| {
        copy_item(dir, ADR, "b.md", 30);
        let own = format!("verified:\n  - {{by: \"human:alice\", at: \"{BEFORE}\"}}\n");
        add_lines(dir, b, &own);
    });
    let one_error = format!(
        "error: {} ({}): has a verified[0] written inline\n",
        id("ADR", 30),
        absolute(one.path(), b)
    );
    let mut cases = vec![(unrecordable, unrecordable_errors), (one, one_error)];
    for change in changes {
        let dir = four_adrs();
        change(dir.path());
        let errors = [ADR, b].map(|p| format!("error: {p} has uncommitted changes\n"));
        cases.push((dir, errors.concat()));
    }
    for (dir, errors) in cases {
        let before = (snapshot(dir.path()), commits(dir.path()));

        let run = interact(dir.path(), &["2", "1"]);

        assert_eq!((run.code, run.stderr), (Some(2), warnings() + &errors));
        assert!(!run.stdout.contains("[1/"), "{}", run.stdout);
        assert!((snapshot(dir.path()), commits(dir.path())) == before);
    }
}

#[test]
fn dialogue_without_a_repository_or_git_stops_before_any_item_is_shown() {
    let outside = fixture("verify");
    let missing = repository_with(|dir| {
        set_command(dir, "human_id_command:\n  - {command: ./id}\n");
        write_script(&dir.join("id"), "echo alice");
    });
    let path = std::env::var("PATH").unwrap();
    for (dir, path, message) in [
        (
            outside,
            path.as_str(),
            "error: git status failed: not a git repository",
        ),
        (missing, "/nonexistent", "error: cannot run git: "),
    ] {
        let before = snapshot(dir.path());

        let run = interact_env(dir.path(), &["2", "1"], &[("PATH", path)]);

        assert_eq!(run.code, Some(2), "{run:?}");
        let expected = warnings() + message;
        assert!(run.stderr.starts_with(&expected), "{}", run.stderr);
        assert!(!run.stdout.contains("[1/1]"), "{}", run.stdout);
        assert!(snapshot(dir.path()) == before);
    }
}

#[test]
fn each_missing_key_is_warned_once_before_the_dialogue() {
    let viewer = "viewer_command: {command: cat}\n";
    let editor = "editor_command: {command: cat}\n";
    for (keys, expected) in [
        ("", warnings()),
        (viewer, EDITOR_WARNING.to_string()),
        (editor, VIEWER_WARNING.to_string()),
        (&(viewer.to_string() + editor), String::new()),
    ] {
        let dir = repository_with(|dir| add_keys(dir, keys));
        let mut session =
            PtySession::start(dir.path(), &["verify", "-i"], &[], PtyStderr::Terminal);
        answer(&mut session, "\x04");

        let run = lf(session.finish());

        assert_eq!(run.code, Some(0), "{run:?}");
        let expected = expected + "Start from:\n";
        assert!(run.stdout.starts_with(&expected), "{}", run.stdout);
    }
}

#[test]
fn environment_commands_are_not_started_and_warnings_are_not_repeated() {
    let bin = tempfile::tempdir().unwrap();
    let command = bin.path().join("command");
    write_script(&command, ": >\"${0%/*}/started\"");
    let command = command.to_str().unwrap();
    let env = ["EDITOR", "VISUAL", "PAGER"].map(|key| (key, command));
    let dir = four_adrs();

    let run = interact_env(dir.path(), &["2", "1", "1", "2", "1", "2"], &env);

    // 記録しない対話でも、エディタの警告は出る。
    let skipped = interact_env(dir.path(), &["3", "1", "2"], &env);
    for run in [run, skipped] {
        assert_eq!((run.code, run.stderr), (Some(0), warnings()));
    }
    assert!(!bin.path().join("started").exists());
    assert_eq!(committed(dir.path(), 2), [ADR, "docs/adr/c.md"]);
    for commit in ["HEAD", "HEAD~1"] {
        let body = git_output(dir.path(), &["log", "-1", "--format=%b", commit]);
        assert_eq!(body.trim(), "");
    }
}

/// 設定のビューアかエディタに書くコマンド。起動されるたびに、作業ディレクトリ・端末につながる標準入出力の番号・引数と、
/// 最後の引数のファイルの中身を、リポジトリの外に記録してから `body` を実行する。
/// `body` では、何回めの起動かを `$n`、開くファイルを `$file`、記録を置くディレクトリを `$here` で使える。
struct TestCommand {
    dir: TempDir,
}

impl TestCommand {
    fn new(body: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let record = r#"here=${0%/*}
for file; do :; done
n=1
while [ -e "$here/call.$n" ]; do n=$((n + 1)); done
terminals=
for fd in 0 1 2; do if [ -t "$fd" ]; then terminals=$terminals$fd; fi; done
cat "$file" >"$here/opened.$n"
{ pwd -P; printf '%s\n' "$terminals" "$@"; } >"$here/call.$n""#;
        write_script(&dir.path().join("command"), &format!("{record}\n{body}"));
        Self { dir }
    }

    fn file(&self, name: &str) -> String {
        self.dir.path().join(name).to_str().unwrap().to_string()
    }

    /// 設定のキー `name` の行。コマンドの引数の初めの 1 つは、記録に出ない。
    fn key(&self, name: &str) -> String {
        self.key_with(name, "")
    }

    fn key_with(&self, name: &str, args: &str) -> String {
        let script = self.file("command");
        format!("{name}: {{command: sh, args: ['{script}'{args}]}}\n")
    }

    /// 起動の記録の行を、起動の順に返す。
    fn calls(&self) -> Vec<Vec<String>> {
        let call = |n: u32| fs::read_to_string(self.file(&format!("call.{n}"))).ok();
        let lines = |call: String| call.lines().map(String::from).collect();
        (1..).map_while(call).map(lines).collect()
    }

    /// `n` 回めに起動されたときの、開いたファイルの中身。
    fn opened(&self, n: u32) -> String {
        fs::read_to_string(self.file(&format!("opened.{n}"))).unwrap()
    }
}

/// エディタの初期の文面。
fn initial(path: &str, questions: &str) -> String {
    let question = |line: &str| match line {
        "" => "#\n".to_string(),
        line => format!("# {line}\n"),
    };
    let separator = if questions.is_empty() { "" } else { "#\n" };
    let questions: String = questions.lines().map(question).collect();
    format!("\n# {path}\n{separator}{questions}")
}

/// 最後のコミットのメッセージ。
fn message(dir: &Path) -> String {
    let message = git_output(dir, &["log", "-1", "--format=%B"]);
    message.trim_end_matches('\n').to_string()
}

#[test]
fn viewer_and_editor_get_the_terminal_and_the_absolute_path_without_a_shell() {
    let viewer = TestCommand::new("echo viewing");
    // エディタは端末から 1 行を読む。
    let editor = TestCommand::new("echo editing; read -r line; echo \"$line\" >\"$file\"");
    let keys = viewer.key_with("viewer_command", ", -R, 'a  b; $HOME *'")
        + &editor.key_with("editor_command", ", --wait");
    let dir = four_adrs_with(&keys);
    let below = dir.path().join("docs/risks");
    let temporary = tempfile::tempdir().unwrap();
    let env = [("TMPDIR", temporary.path().to_str().unwrap())];
    let args = ["--config", "../../mitodoke.yaml", "verify", "-i"];
    let before = [ADR, "docs/adr/b.md"].map(|path| asked(dir.path(), "N/4", path, "viewing\n"));
    let list = listed(
        dir.path(),
        &[ADR, "docs/adr/b.md", "docs/adr/c.md", "docs/adr/d.md"],
    );

    let mut session = PtySession::start(&below, &args, &env, PtyStderr::Terminal);
    for input in ["2", "1", "1"] {
        answer(&mut session, input);
    }
    session.wait_for("editing");
    session.send("端末から\n");
    answer(&mut session, "2");
    answer(&mut session, "3");
    let run = lf(session.finish());

    assert_eq!(run.code, Some(0), "{run:?}");
    // 警告は出ず、item の中身は mitodoke が出さない。
    let [first, second] = before;
    let screen =
        types() + &list + &first.replace("N/", "1/") + "editing\n" + &second.replace("N/", "2/");
    assert!(run.stdout.starts_with(&screen), "{}", run.stdout);
    let cwd = below.canonicalize().unwrap().display().to_string();
    let viewed = |path: &str| {
        let path = absolute(dir.path(), path);
        [&cwd, "012", "-R", "a  b; $HOME *", &path].map(String::from)
    };
    let expected = [ADR, "docs/adr/b.md", "docs/adr/c.md"].map(viewed);
    assert_eq!(viewer.calls(), expected);
    let calls = editor.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0][..3], [&cwd, "012", "--wait"]);
    let file = Path::new(&calls[0][3]);
    assert!(file.starts_with(temporary.path()), "{file:?}");
    let name = file.file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with("mitodoke-") && name.ends_with(".txt"),
        "{name}"
    );
    assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 0);
    assert_eq!(message(dir.path()), "docs(adr): adr\n\n端末から");

    // item を渡した実行のエディタ。
    let args = ["--config", "../../mitodoke.yaml", "verify", "dsg.md", "-e"];
    let design = dir.path().join("docs/design");
    let mut session = PtySession::start(&design, &args, &env, PtyStderr::Terminal);
    session.wait_for("editing");
    session.send("一本\n");
    let run = session.finish();
    assert_eq!(run.code, Some(0), "{run:?}");
    let cwd = design.canonicalize().unwrap().display().to_string();
    assert_eq!(editor.calls()[1][..3], [&cwd, "012", "--wait"]);
    assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 0);
    assert_eq!(message(dir.path()), "docs(design): dsg\n\n一本");
}

#[test]
fn commands_replace_the_printed_item_and_the_empty_comment_only_where_configured() {
    let path = "docs/adr/c.md";
    for (has_viewer, has_editor) in [(true, true), (false, true), (true, false)] {
        let viewer = TestCommand::new("echo viewing");
        let editor = TestCommand::new("echo 本文 >\"$file\"");
        let other = TestCommand::new("");
        let mut keys = String::new();
        let mut expected = String::new();
        if has_viewer {
            keys += &viewer.key("viewer_command");
        } else {
            expected += VIEWER_WARNING;
        }
        if has_editor {
            keys += &editor.key("editor_command");
        } else {
            expected += EDITOR_WARNING;
        }
        let dir = four_adrs_with(&keys);
        let command = other.file("command");
        let env = ["EDITOR", "VISUAL", "PAGER"].map(|key| (key, command.as_str()));
        let body = if has_viewer {
            "viewing\n".to_string()
        } else {
            printed(dir.path(), path)
        };
        let screen = asked(dir.path(), "3/4", path, &body);

        // 記録しない item では、エディタを開かない。
        let run = interact_env(dir.path(), &["2", "1", "1", "2", "3"], &env);

        assert_eq!((run.code, run.stderr), (Some(0), expected));
        assert!(run.stdout.contains(&screen), "{}", run.stdout);
        let (views, edits) = (viewer.calls().len(), editor.calls().len());
        let expected = (3 * usize::from(has_viewer), usize::from(has_editor));
        assert_eq!((views, edits), expected);
        let comment = if has_editor { "\n\n本文" } else { "" };
        assert_eq!(message(dir.path()), format!("docs(adr): adr{comment}"));
        assert_eq!(committed(dir.path(), 1), [ADR]);

        // item を渡した実行は、-e を付けたときだけエディタを開き、ビューアは使わない。
        let run = run_env(dir.path(), &["verify", DSG], &env);
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
        assert_eq!((viewer.calls().len(), editor.calls().len()), (views, edits));
        if has_editor {
            let run = run_env(dir.path(), &["verify", REQ, "-e"], &env);
            assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
            let calls = (viewer.calls().len(), editor.calls().len());
            assert_eq!(calls, (views, edits + 1));
        }
        assert!(other.calls().is_empty());
    }
}

#[test]
fn editor_option_without_the_key_is_refused() {
    let viewer = TestCommand::new("");
    let other = TestCommand::new("");
    let command = other.file("command");
    let env = ["EDITOR", "VISUAL", "PAGER"].map(|key| (key, command.as_str()));
    for keys in [String::new(), viewer.key("viewer_command")] {
        let dir = repository_with(|dir| add_keys(dir, &keys));
        let run = run_env(dir.path(), &["verify", SOL, "-e"], &env);
        assert_eq!((run.code, other.calls().len()), (Some(2), 0), "{run:?}");
        for option in ["-e", "--editor"] {
            // 確認の問いを持つ型でも、標準エラーには誤りだけが出る。
            let errors = refused(dir.path(), &["verify", SOL, option], true);

            let message = "--editor needs editor_command in the config file";
            assert_error(&errors, "E_PRECONDITION", message);
        }
    }
    assert!(viewer.calls().is_empty());
}

#[test]
fn comment_of_the_editor_leaves_out_comment_lines_and_outer_blank_lines() {
    const TEXT: &str = "\n# 1\n \n 本文 \n#2\n\n # 字下げ\n終\n\n# 3\n\t\n";
    const BODY: &str = "\n\n 本文 \n\n # 字下げ\n終";
    for (text, save, body) in [
        (TEXT, "cat \"$here/text\" >\"$file\"", BODY),
        // 別のファイルに書いてから置き換えるエディタ。
        (
            TEXT,
            "cp \"$here/text\" \"$file.new\"; mv \"$file.new\" \"$file\"",
            BODY,
        ),
        ("\n# 1\n \n#\n", "cat \"$here/text\" >\"$file\"", ""),
        ("", ": >\"$file\"", ""),
        // 初期の文面のまま終える。
        ("", "", ""),
    ] {
        let editor = TestCommand::new(save);
        fs::write(editor.file("text"), text).unwrap();
        let dir = repository_with(|dir| {
            add_keys(dir, &editor.key("editor_command"));
            unverify(dir, SOL);
        });

        let run = interact(dir.path(), &["1", "1", "1", "3"]);
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), VIEWER_WARNING));
        assert_eq!(message(dir.path()), format!("docs(solution): sol{body}"));

        for (path, option, subject) in [
            (DSG, "-e", "docs(design): dsg"),
            (UC, "--editor", "docs(use_case): uc"),
        ] {
            // エンベロープは、エディタが終わったあとに 1 つだけ出る。
            let run = run_env(dir.path(), &["--json", "verify", path, option], &[]);
            assert_eq!(run.code, Some(0), "{run:?}");
            let v = envelope(&run);
            assert_eq!(v["results"][0]["result"]["items"][0]["label"], path);
            assert_eq!(message(dir.path()), format!("{subject}{body}"));
            assert_eq!(committed(dir.path(), 1), [path]);
        }
        assert_eq!(editor.calls().len(), 3);
    }
}

#[test]
fn questions_are_shown_before_the_choice_and_put_in_the_editor() {
    for form in 0..BODIES.len() {
        for several in [true, false] {
            // solution は根で決め、use_case は根の最後の子を選んでから決める。
            let (sol_count, last) = if several { (13, "7") } else { (11, "5") };
            for (item_type, path, count, chosen) in [
                ("solution", SOL, sol_count, &["1"][..]),
                ("use_case", UC, 7, &[last, "1"]),
            ] {
                let editor = TestCommand::new("");
                let dir = repository_with(|dir| {
                    add_keys(dir, &editor.key("editor_command"));
                    unverify(dir, path);
                    set_questions(dir, form, item_type, several);
                });
                let expected = questions(form, item_type, several);
                let body = printed(dir.path(), path) + &expected;
                let screen = asked(dir.path(), &format!("1/{count}"), path, &body);

                let run = interact(dir.path(), &[&["1"], chosen, &["1", "3"]].concat());

                assert_eq!(run.code, Some(0), "{run:?}");
                assert!(run.stdout.contains(&screen), "{}", run.stdout);
                assert_eq!(run.stderr, VIEWER_WARNING);
                assert_eq!(editor.opened(1), initial(path, &expected));
                assert_eq!(committed(dir.path(), 1), [path]);
                assert!(!read(dir.path(), path).contains('問'));
            }
        }
    }
}

#[test]
fn questions_shown_for_an_item_are_put_in_the_editor() {
    for form in 0..BODIES.len() {
        for (item_type, path, several) in [
            ("solution", SOL, form % 2 == 0),
            ("use_case", UC, form % 2 == 1),
        ] {
            let editor = TestCommand::new("");
            let dir = repository_with(|dir| {
                add_keys(dir, &editor.key("editor_command"));
                set_questions(dir, form, item_type, several);
            });
            let expected = questions(form, item_type, several);

            let run = run_env(dir.path(), &["--json", "verify", path, "-e"], &[]);

            assert_eq!((run.code, &run.stderr), (Some(0), &expected), "{run:?}");
            assert_eq!(editor.opened(1), initial(path, &expected));
        }
    }
}

#[test]
fn editor_has_only_the_path_when_no_question_is_shown() {
    let editor = TestCommand::new("");
    let keys = editor.key("editor_command");
    // solution と use_case を指す問いは、どれも deprecated である。
    let dir = repository_with(|dir| {
        add_keys(dir, &keys);
        unverify(dir, SOL);
        for path in [QA, QA_UC] {
            replace(dir, path, "status: stable", "status: deprecated");
        }
    });
    let children = [(TP, false), (UC, true)];
    let screen = types() + &branch(dir.path(), SOL, &children) + &shown(dir.path(), "1/8", SOL);
    let run = interact(dir.path(), &["1", "1", "1", "3"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(run.stdout.starts_with(&screen), "{}", run.stdout);
    assert_eq!(editor.opened(1), initial(SOL, ""));
    let run = run_env(dir.path(), &["verify", UC, "-e"], &[]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    assert_eq!(editor.opened(2), initial(UC, ""));

    // ほかの型では、solution と use_case を指す問いがあっても載せない。
    let dir = four_adrs_with(&keys);
    let screen = shown(dir.path(), "1/1", "docs/adr/b.md");
    let run = interact(dir.path(), &["2", "3", "1"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(run.stdout.contains(&screen), "{}", run.stdout);
    assert_eq!(editor.opened(3), initial("docs/adr/b.md", ""));
    let run = run_env(dir.path(), &["verify", QA, "-e"], &[]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
    assert_eq!(editor.opened(4), initial(QA, ""));
}

/// 子の終わり方と、対話の exit code と、標準エラーに出る理由。割り込みでは理由が無い。
const ENDINGS: [(&str, i32, &str); 4] = [
    ("exit 3", 2, "`sh` exited with status 3"),
    ("kill -TERM $$", 2, "`sh` was terminated by signal 15"),
    ("exit 130", 130, ""),
    ("kill -INT $$", 130, ""),
];

#[test]
fn failed_or_interrupted_command_ends_the_dialogue_after_committing_the_earlier_records() {
    let outside = tempfile::tempdir().unwrap();
    let once = outside.path().join("once");
    let missing = once.to_str().unwrap();
    let mut endings = ENDINGS
        .map(|(body, code, reason)| (Some(body), code, reason.to_string()))
        .to_vec();
    // 1 回めの起動で自分を消し、2 回めは起動できないコマンド。
    endings.push((None, 2, format!("cannot run `{missing}`: ")));
    for (name, other) in [
        ("viewer_command", EDITOR_WARNING),
        ("editor_command", VIEWER_WARNING),
    ] {
        for (body, code, reason) in &endings {
            let command = body.map(|body| TestCommand::new(&format!("[ $n = 1 ] || {body}")));
            let key = command.as_ref().map(|c| c.key(name));
            let key = key.unwrap_or_else(|| {
                write_script(&once, "rm \"$0\"");
                format!("{name}: {{command: '{missing}'}}\n")
            });
            let dir = four_adrs_with(&key);
            let temporary = tempfile::tempdir().unwrap();
            let env = [("TMPDIR", temporary.path().to_str().unwrap())];
            let before = read(dir.path(), "docs/adr/b.md");
            // エディタが失敗するのは、2 本めで記録を選んだあとである。
            let record = (name == "editor_command").then_some("1");
            let answers = ["2", "1", "1"].into_iter().chain(record);

            let run = interact_env(dir.path(), &answers.collect::<Vec<_>>(), &env);

            assert_eq!(run.code, Some(*code), "{name} {body:?}: {run:?}");
            if reason.is_empty() {
                assert_eq!(run.stderr, other, "{name} {body:?}");
            } else {
                let expected = format!("{other}error: {reason}");
                assert!(run.stderr.starts_with(&expected), "{}", run.stderr);
                assert_eq!(run.stderr.lines().count(), 2, "{}", run.stderr);
            }
            assert!(run.stdout.ends_with(&format!("committed {ADR}\n")));
            assert!(!run.stdout.contains("[3/4]"), "{}", run.stdout);
            assert_eq!(commits(dir.path()), 2);
            assert_eq!(committed(dir.path(), 1), [ADR]);
            assert_eq!(read(dir.path(), "docs/adr/b.md"), before);
            assert_eq!(git_output(dir.path(), &["status", "--porcelain"]), "");
            assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn failed_or_interrupted_editor_of_an_item_writes_nothing() {
    for (body, code, reason) in ENDINGS {
        let editor = TestCommand::new(&format!("echo 本文 >\"$file\"; {body}"));
        let dir = repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
        if code == 130 {
            assert_interrupted(dir.path(), &["verify", DSG, "-e"], &[]);
        } else {
            let errors = refused(dir.path(), &["verify", DSG, "-e"], true);
            assert_error(&errors, "E_IO", reason);
        }
        assert_eq!(editor.calls().len(), 2);
    }

    let comment = "cannot use the temporary file of the comment: ";
    let none = "editor_command: {command: /nonexistent/editor}\n".to_string();
    let missing = "cannot run `/nonexistent/editor`: ";
    let latin1 = TestCommand::new("printf 'caf\\351' >\"$file\"");
    let removed = TestCommand::new("rm \"$file\"");
    for (key, message) in [
        (none, missing),
        (latin1.key("editor_command"), comment),
        (removed.key("editor_command"), comment),
    ] {
        let dir = repository_with(|dir| add_keys(dir, &key));
        let errors = refused(dir.path(), &["verify", DSG, "-e"], true);
        assert_eq!((errors.len(), &errors[0]["code"]), (1, &json!("E_IO")));
        let got = errors[0]["message"].as_str().unwrap();
        assert!(got.starts_with(message), "{got}");
    }
}

#[test]
fn item_changed_by_the_editor_is_not_overwritten() {
    let path = "docs/adr/b.md";
    let editor = TestCommand::new(&format!("[ $n = 1 ] || echo 変更 >>{path}"));
    let dir = four_adrs_with(&editor.key("editor_command"));
    let before = read(dir.path(), path);

    let run = interact(dir.path(), &["2", "1", "1", "1"]);

    let changed = absolute(dir.path(), path);
    let error = format!("error: {changed} changed while verify was running\n");
    assert_eq!(
        (run.code, run.stderr),
        (Some(2), VIEWER_WARNING.to_string() + &error)
    );
    assert_eq!(read(dir.path(), path), before + "変更\n");
    assert_eq!(commits(dir.path()), 2);
    assert_eq!(committed(dir.path(), 1), [ADR]);

    let editor = TestCommand::new(&format!("echo 変更 >>{DSG}"));
    let dir = repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
    let before = read(dir.path(), DSG);
    let v = json_run(dir.path(), &["verify", DSG, "-e"], 2);
    let path = absolute(dir.path(), DSG);
    let message = format!("{path} changed while verify was running");
    assert_error(v["errors"].as_array().unwrap(), "E_PRECONDITION", &message);
    assert_eq!(read(dir.path(), DSG), before + "変更\n");
    assert_eq!(commits(dir.path()), 1);
}

#[test]
fn time_is_taken_before_the_editor_opens() {
    let editor = TestCommand::new("sleep 1.1");
    let dir = repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
    let item = ["verify", DSG, "-e"];
    for (path, run) in [
        (ADR, interact(dir.path(), &["2", "1", "1"])),
        (DSG, run_env(dir.path(), &item, &[])),
    ] {
        assert_eq!(run.code, Some(0), "{run:?}");
        let at = recorded_at(&read(dir.path(), path));
        let at = DateTime::parse_from_rfc3339(&at).unwrap().timestamp();
        let commit = git_output(dir.path(), &["log", "-1", "--format=%ct", "--", path]);
        assert!(at < commit.trim().parse().unwrap(), "{at} {commit}");
    }
}

#[test]
fn interrupt_while_a_command_runs_is_judged_by_how_the_command_ends() {
    // 始まったことを知らせ、待つ間に割り込まれなければ、go のファイルができるまで待って 0 で終わる。
    let wait = "echo waiting; while [ ! -e \"$here/go\" ]; do sleep 0.05; done";
    for name in ["viewer_command", "editor_command"] {
        let before: &[&str] = match name {
            "viewer_command" => &["2", "1"],
            _ => &["2", "1", "1"],
        };
        // mitodoke だけが受けた SIGINT は捨てられ、次の入力待ちを中断しない。
        let command = TestCommand::new(wait);
        let dir = four_adrs_with(&command.key(name));
        let mut session = dialogue(dir.path(), &[]);
        for input in before {
            answer(&mut session, input);
        }
        session.wait_for("waiting");
        session.interrupt();
        fs::write(command.file("go"), "").unwrap();
        let rest: &[&str] = match name {
            "viewer_command" => &["1", "3"],
            _ => &["3"],
        };
        for input in rest {
            answer(&mut session, input);
        }
        let run = session.finish();
        assert_eq!(run.code, Some(0), "{name}: {run:?}");
        assert_eq!(committed(dir.path(), 1), [ADR]);

        // 端末の Ctrl-C は子にも届き、子が割り込みで終わる。
        let command = TestCommand::new(wait);
        let dir = four_adrs_with(&command.key(name));
        let mut session = dialogue(dir.path(), &[]);
        for input in before {
            answer(&mut session, input);
        }
        session.wait_for("waiting");
        session.send("\x03");
        let run = session.finish();
        assert_eq!(run.code, Some(130), "{name}: {run:?}");
        assert_eq!(commits(dir.path()), 1);
    }

    let args = ["verify", DSG, "-e"];
    for by_key in [false, true] {
        let editor = TestCommand::new(wait);
        let dir = repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
        let before = snapshot(dir.path());
        let mut session = PtySession::start(dir.path(), &args, &[], PtyStderr::Terminal);
        session.wait_for("waiting");
        if by_key {
            session.send("\x03");
        } else {
            session.interrupt();
            fs::write(editor.file("go"), "").unwrap();
        }
        let run = session.finish();
        let (code, count) = if by_key { (130, 1) } else { (0, 2) };
        assert_eq!((run.code, commits(dir.path())), (Some(code), count));
        assert_eq!(snapshot(dir.path()) == before, by_key);
    }
}

#[test]
fn commit_after_the_editor_is_settled_as_without_it() {
    let editor = TestCommand::new("echo 本文 >\"$file\"");
    let repository = || repository_with(|dir| add_keys(dir, &editor.key("editor_command")));
    for by_signal in [true, false] {
        let dir = repository();
        let git = interrupted_after_commit(dir.path(), by_signal);
        let path = path_env(git.as_ref());
        let run = run_env(dir.path(), &["verify", DSG, "-e"], &[("PATH", &path)]);
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{run:?}");
        assert_eq!(message(dir.path()), "docs(design): dsg\n\n本文");
    }

    for (hook, cause) in [
        (
            "exit 1",
            "cannot commit {path}: git commit failed: exited with status 1",
        ),
        ("kill -INT $PPID", "git commit was interrupted"),
    ] {
        let dir = repository();
        let script = dir.path().join(".git/hooks/pre-commit");
        write_script(&script, &format!("rm {DSG}; mkdir {DSG}; {hook}"));
        let v = json_run(dir.path(), &["verify", DSG, "-e"], 2);
        let path = absolute(dir.path(), DSG);
        let expected = cause.replace("{path}", &path) + &format!("; cannot restore {path}: ");
        let got = v["errors"][0]["message"].as_str().unwrap();
        assert!(got.starts_with(&expected), "{got}");
    }
}
