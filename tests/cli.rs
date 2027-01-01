//! 呼び分けの処理の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

mod common;

use std::path::Path;
use std::process::{Command, Stdio};

use common::{BIN, PtySession, PtyStderr, Run, fixture, in_pty, mitodoke, sh};
use serde_json::Value;

const ESC: char = '\u{1b}';

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

#[test]
fn help_prints_usage_to_stdout_and_exits_zero() {
    let dir = fixture("minimal");
    for args in [&["--help"][..], &["-h"], &["--help", "--nope"]] {
        let run = mitodoke(dir.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke"), "{args:?}: {run:?}");
        assert!(run.stderr.is_empty(), "{args:?}: {run:?}");
    }
}

#[test]
fn help_with_json_prints_only_usage() {
    let dir = fixture("minimal");

    let run = mitodoke(dir.path(), &["--json", "--help"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(run.stdout, mitodoke(dir.path(), &["--help"]).stdout);
    assert!(run.stderr.is_empty(), "{run:?}");
}

#[test]
fn argument_errors_exit_two_and_name_the_cause() {
    let dir = fixture("minimal");
    for (args, cause) in [
        (&["--nope"][..], "'--nope'"),
        (&["extra"], "'extra'"),
        (&["--config"], "'--config"),
        (&["--nope", "--help"], "'--nope'"),
        (&["--version"], "'--version'"),
        (&["__usage_spec__"], "'__usage_spec__'"),
    ] {
        let run = mitodoke(dir.path(), args);

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(run.stdout.is_empty(), "{args:?}: {run:?}");
        let first = run.stderr.lines().next().unwrap_or_default();
        assert!(first.starts_with("error: "), "{args:?}: {run:?}");
        assert!(first.contains(cause), "{args:?}: {run:?}");
    }
}

#[test]
fn missing_subcommand_prints_usage_to_stderr_and_exits_two() {
    let dir = fixture("minimal");
    for args in [&[][..], &["--config", "mitodoke.yaml"]] {
        let run = mitodoke(dir.path(), args);

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(run.stdout.is_empty(), "{args:?}: {run:?}");
        assert!(run.stderr.contains("Usage: mitodoke"), "{args:?}: {run:?}");
    }
}

#[test]
fn json_without_subcommand_reports_missing_subcommand() {
    let dir = fixture("minimal");

    let run = mitodoke(dir.path(), &["--json"]);

    assert_eq!(run.code, Some(2), "{run:?}");
    let envelope = envelope(&run);
    assert_eq!(envelope["results"], Value::Array(vec![]));
    assert_eq!(envelope["errors"][0]["code"], "E_INPUT");
    assert_eq!(envelope["errors"][0]["message"], "a subcommand is required");
    assert!(envelope["errors"][0].get("detail").is_none(), "{envelope}");
    assert!(run.stderr.is_empty(), "{run:?}");
}

#[test]
fn json_argument_error_prints_envelope_wherever_json_is() {
    let dir = fixture("minimal");
    for (args, text_args, cause) in [
        (&["--json", "--nope"][..], &["--nope"][..], "--nope"),
        (&["--nope", "--json"], &["--nope"], "--nope"),
        (&["--json", "extra"], &["extra"], "extra"),
        (&["--json", "--config"], &["--config"], "--config"),
    ] {
        let run = mitodoke(dir.path(), args);

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(run.stderr.is_empty(), "{args:?}: {run:?}");
        let envelope = envelope(&run);
        assert_eq!(envelope["status"], "error", "{args:?}");
        assert_eq!(envelope["command"], "mitodoke", "{args:?}");
        assert_eq!(envelope["dryRun"], true, "{args:?}");
        assert_eq!(envelope["results"], Value::Array(vec![]), "{args:?}");
        let error = &envelope["errors"][0];
        assert_eq!(error["code"], "E_INPUT", "{args:?}");
        assert_eq!(error["detail"]["argument"], cause, "{args:?}");
        // message は text の診断の 1 行目から `error: ` を除いた文と同じになる。
        let text = mitodoke(dir.path(), text_args);
        let first = text.stderr.lines().next().unwrap_or_default();
        assert_eq!(
            Some(error["message"].as_str().unwrap_or_default()),
            first.strip_prefix("error: "),
            "{args:?}"
        );
    }
}

#[test]
fn usage_and_argument_errors_have_no_escape() {
    let dir = fixture("minimal");

    let help = in_pty(Path::new(BIN), &["--help"], dir.path());
    let error = mitodoke(dir.path(), &["--nope"]);

    assert_eq!(help.code, Some(0), "{help:?}");
    assert!(help.stdout.contains("Usage: mitodoke"), "{help:?}");
    assert!(!help.stdout.contains(ESC), "{help:?}");
    assert_eq!(error.code, Some(2), "{error:?}");
    assert!(!error.stderr.contains(ESC), "{error:?}");
}

#[test]
fn pty_helper_makes_stdin_and_stdout_terminals() {
    let dir = fixture("minimal");
    let script = "test -t 0 && test -t 1 && echo TTY || echo NOTTY";

    let run = in_pty(&sh(), &["-c", script], dir.path());

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(run.stdout, "TTY\r\n");
}

#[test]
fn session_helper_sends_signals_by_key_and_by_process() {
    let dir = fixture("verify");
    let start = |stderr| {
        let mut session = PtySession::start(dir.path(), &["verify", "-i"], &[], stderr);
        session.wait_for("Start from:");
        session.wait_for("> ");
        session
    };

    let mut by_key = start(PtyStderr::Terminal);
    by_key.send("\x03");
    let by_key = by_key.finish();
    let by_process = start(PtyStderr::Piped);
    by_process.interrupt();
    let by_process = by_process.finish();

    assert_eq!(by_key.code, Some(130), "{by_key:?}");
    assert_eq!(by_process.code, Some(130), "{by_process:?}");
    // 標準エラーは、選んだつなぎ先にだけ出る。
    let warning = "warning: the config file does not set viewer_command";
    assert!(by_key.stdout.contains(warning), "{by_key:?}");
    assert!(by_key.stderr.is_empty(), "{by_key:?}");
    assert!(!by_process.stdout.contains(warning), "{by_process:?}");
    assert!(by_process.stderr.contains(warning), "{by_process:?}");
}

#[test]
fn piped_run_makes_stdin_and_stdout_non_terminals() {
    let dir = fixture("minimal");
    let script = "test -t 0 || test -t 1 && echo TTY || echo NOTTY";

    // 補助 mitodoke と同じ標準入出力の構成（標準入力は null、標準出力と標準エラーはパイプ）で sh を起動する。
    let output = Command::new(sh())
        .args(["-c", script])
        .current_dir(dir.path())
        .stdin(Stdio::null())
        .output()
        .expect("start sh");

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "NOTTY\n");
}
