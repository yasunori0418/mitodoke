//! 人の識別子を取るコマンドを実行し、その出力から `human:<id>` を作る。
//! 出力の規則は、末尾の改行を 1 つ除いたあとの値に当てる。

use std::io;
use std::path::Path;

use crate::command::{self, CommandError, Ended};
use crate::config::CommandStage;

/// 人の識別子の接頭辞。
pub const PREFIX: &str = "human:";

/// 識別子を取れなかった理由。
#[derive(Debug, thiserror::Error)]
pub enum HumanIdError {
    /// 設定が識別子のコマンドを持たない。
    #[error("the config file does not set human_id_command")]
    NotConfigured,
    /// 段を起動できないか、出力を読めない。
    #[error("cannot run the human ID command `{command}`: {source}")]
    Run {
        command: String,
        #[source]
        source: io::Error,
    },
    /// 段が 0 でない exit code かシグナルで終わった。最後でない段の SIGPIPE は数えず、段の並びで最初のものを示す。
    #[error("the human ID command `{command}` {ended}")]
    Failed { command: String, ended: Ended },
    /// 出力が規則に合わない。
    #[error("the human ID command printed {0}")]
    Output(#[from] OutputError),
}

/// 出力を識別子として受け付けない理由。末尾の改行を 1 つ除いたあとの値で判定する。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputError {
    #[error("output that is not UTF-8")]
    NotUtf8,
    #[error("an empty ID")]
    Empty,
    /// LF か CR が残る。
    #[error("more than one line")]
    MultipleLines,
    #[error("an ID with a double quote or a backslash")]
    QuoteOrBackslash,
}

/// 設定の識別子のコマンドを実行し、出力から `human:<id>` を作る。`working_dir` はコマンドの作業ディレクトリである。
pub fn human_id(stages: &[CommandStage], working_dir: &Path) -> Result<String, HumanIdError> {
    if stages.is_empty() {
        return Err(HumanIdError::NotConfigured);
    }
    let output = run(stages, working_dir)?;
    Ok(format!("{PREFIX}{}", id_of(&output)?))
}

/// 出力の末尾の改行（LF か CRLF）を 1 つ除き、識別子として受け付けられるかを確かめる。
pub fn id_of(output: &[u8]) -> Result<String, OutputError> {
    let text = std::str::from_utf8(output).map_err(|_| OutputError::NotUtf8)?;
    let id = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text);
    if id.is_empty() {
        Err(OutputError::Empty)
    } else if id.contains(['\n', '\r']) {
        Err(OutputError::MultipleLines)
    } else if id.contains(['"', '\\']) {
        Err(OutputError::QuoteOrBackslash)
    } else {
        Ok(id.to_string())
    }
}

/// 段の列を実行し、誤りを識別子のコマンドを名指す誤りに写す。
fn run(stages: &[CommandStage], working_dir: &Path) -> Result<Vec<u8>, HumanIdError> {
    command::run(stages, working_dir).map_err(|error| match error {
        CommandError::Run { command, source } => HumanIdError::Run { command, source },
        CommandError::Failed { command, ended } => HumanIdError::Failed { command, ended },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(command: &str, args: &[&str]) -> CommandStage {
        CommandStage {
            command: command.to_string(),
            args: args.iter().map(|a| (*a).to_string()).collect(),
        }
    }

    fn sh(script: &str) -> CommandStage {
        stage("sh", &["-c", script])
    }

    fn run_in_temp(stages: &[CommandStage]) -> Result<Vec<u8>, HumanIdError> {
        run(stages, &std::env::temp_dir())
    }

    #[test]
    fn one_trailing_newline_is_removed_before_the_rules() {
        for (output, id) in [
            ("alice", "alice"),
            ("alice\n", "alice"),
            ("alice\r\n", "alice"),
            (" a b ", " a b "),
            ("日本語", "日本語"),
            ("a\tb", "a\tb"),
        ] {
            assert_eq!(id_of(output.as_bytes()).as_deref(), Ok(id), "{output:?}");
        }
    }

    #[test]
    fn empty_multiline_quote_backslash_and_non_utf8_outputs_are_rejected() {
        for (output, error) in [
            (&b""[..], OutputError::Empty),
            (b"\n", OutputError::Empty),
            (b"\r\n", OutputError::Empty),
            (b"alice\n\n", OutputError::MultipleLines),
            (b"alice\nbob", OutputError::MultipleLines),
            (b"alice\r", OutputError::MultipleLines),
            (b"alice\r\r\n", OutputError::MultipleLines),
            (b"a\rb\n", OutputError::MultipleLines),
            (b"a\"b\nc", OutputError::MultipleLines),
            (b"a\"b", OutputError::QuoteOrBackslash),
            (b"a\\b\n", OutputError::QuoteOrBackslash),
            (b"\xff\n", OutputError::NotUtf8),
        ] {
            assert_eq!(id_of(output), Err(error.clone()), "{output:?}");
        }
    }

    #[test]
    fn stages_pipe_into_each_other_and_last_output_is_read() {
        let output = run_in_temp(&[
            stage("printf", &["%s\\n", "bob", "alice"]),
            stage("sort", &[]),
            stage("head", &["-n", "1"]),
        ])
        .unwrap();

        assert_eq!(output, b"alice\n");
    }

    #[test]
    fn output_larger_than_a_pipe_buffer_is_read_to_the_end() {
        let output = run_in_temp(&[stage("yes", &[]), stage("head", &["-n", "100000"])]).unwrap();

        assert_eq!(output.len(), 200_000);
    }

    #[test]
    fn first_stage_reads_closed_stdin_in_the_given_directory() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(run(&[stage("cat", &[])], dir.path()).unwrap(), b"");
        for stages in [
            vec![stage("pwd", &[])],
            vec![stage("printf", &["a"]), stage("pwd", &[])],
        ] {
            let pwd = run(&stages, dir.path()).unwrap();
            assert_eq!(
                String::from_utf8(pwd).unwrap().trim_end(),
                dir.path().canonicalize().unwrap().to_str().unwrap(),
                "{stages:?}"
            );
        }
    }

    fn failed(stages: &[CommandStage]) -> (String, Ended) {
        match run_in_temp(stages) {
            Err(HumanIdError::Failed { command, ended }) => (command, ended),
            other => panic!("not returned as a failure: {stages:?}: {other:?}"),
        }
    }

    #[test]
    fn middle_stage_ended_by_sigpipe_is_not_a_failure() {
        for (stages, output) in [
            (vec![stage("yes", &[]), stage("head", &["-n", "1"])], "y\n"),
            (
                vec![sh("echo a; echo b"), stage("head", &["-n", "1"])],
                "a\n",
            ),
            (vec![sh("kill -PIPE $$"), stage("printf", &["ok"])], "ok"),
        ] {
            assert_eq!(
                run_in_temp(&stages).unwrap(),
                output.as_bytes(),
                "{stages:?}"
            );
        }
    }

    #[test]
    fn first_failing_stage_in_order_is_reported_with_its_exit_code() {
        for (stages, command, ended) in [
            (vec![sh("exit 3")], "sh", Ended::Code(3)),
            (
                vec![
                    stage("printf", &["a"]),
                    stage("false", &[]),
                    stage("cat", &[]),
                ],
                "false",
                Ended::Code(1),
            ),
            (
                vec![stage("false", &[]), sh("cat >/dev/null; exit 4")],
                "false",
                Ended::Code(1),
            ),
            (
                vec![
                    stage("yes", &[]),
                    stage("false", &[]),
                    sh("cat >/dev/null; exit 4"),
                ],
                "false",
                Ended::Code(1),
            ),
        ] {
            assert_eq!(failed(&stages), (command.to_string(), ended), "{stages:?}");
        }
    }

    #[test]
    fn other_signals_fail_any_stage_and_sigpipe_fails_the_last() {
        for (stages, command, ended) in [
            (vec![sh("kill -KILL $$")], "sh", Ended::Signal(9)),
            (
                vec![sh("kill -TERM $$"), stage("printf", &["ok"])],
                "sh",
                Ended::Signal(15),
            ),
            (
                vec![stage("printf", &["a"]), sh("cat >/dev/null; kill -TERM $$")],
                "sh",
                Ended::Signal(15),
            ),
            (vec![sh("kill -PIPE $$")], "sh", Ended::Signal(13)),
            (
                vec![stage("printf", &["a"]), sh("cat >/dev/null; kill -PIPE $$")],
                "sh",
                Ended::Signal(13),
            ),
        ] {
            assert_eq!(failed(&stages), (command.to_string(), ended), "{stages:?}");
        }
    }

    #[test]
    fn stage_that_cannot_start_is_a_run_error_after_earlier_stages_end() {
        for stages in [
            vec![stage("mitodoke-no-such-command", &[])],
            vec![
                stage("printf", &["a"]),
                stage("mitodoke-no-such-command", &[]),
            ],
        ] {
            match run_in_temp(&stages) {
                Err(HumanIdError::Run { command, source }) => {
                    assert_eq!(command, "mitodoke-no-such-command");
                    assert_eq!(source.kind(), io::ErrorKind::NotFound);
                }
                other => panic!("not returned as a start failure: {other:?}"),
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let slow = sh("yes | head -n 2000000 >/dev/null; printf a >ended");
        run(&[slow, stage("mitodoke-no-such-command", &[])], dir.path()).unwrap_err();
        assert!(dir.path().join("ended").exists());
    }

    #[test]
    fn human_id_prefixes_valid_output_and_needs_a_command() {
        let dir = std::env::temp_dir();

        assert_eq!(
            human_id(&[stage("printf", &["alice\\r\\n"])], &dir).unwrap(),
            "human:alice"
        );
        assert!(matches!(
            human_id(&[], &dir),
            Err(HumanIdError::NotConfigured)
        ));
        assert!(matches!(
            human_id(&[stage("printf", &["a\\nb"])], &dir),
            Err(HumanIdError::Output(OutputError::MultipleLines))
        ));
        assert!(matches!(
            human_id(&[sh("printf alice; exit 2")], &dir),
            Err(HumanIdError::Failed { .. })
        ));
    }

    #[test]
    fn messages_name_the_command_and_the_reason() {
        let failed = HumanIdError::Failed {
            command: "gh".to_string(),
            ended: Ended::Code(1),
        };
        let killed = HumanIdError::Failed {
            command: "gh".to_string(),
            ended: Ended::Signal(15),
        };

        assert_eq!(
            failed.to_string(),
            "the human ID command `gh` exited with status 1"
        );
        assert_eq!(
            killed.to_string(),
            "the human ID command `gh` was terminated by signal 15"
        );
        let not_started = HumanIdError::Run {
            command: "gh".to_string(),
            source: io::Error::other("no such file"),
        };
        assert_eq!(
            not_started.to_string(),
            "cannot run the human ID command `gh`: no such file"
        );
        assert_eq!(
            HumanIdError::NotConfigured.to_string(),
            "the config file does not set human_id_command"
        );
        for (error, reason) in [
            (OutputError::NotUtf8, "output that is not UTF-8"),
            (OutputError::Empty, "an empty ID"),
            (OutputError::MultipleLines, "more than one line"),
            (
                OutputError::QuoteOrBackslash,
                "an ID with a double quote or a backslash",
            ),
        ] {
            assert_eq!(
                HumanIdError::from(error).to_string(),
                format!("the human ID command printed {reason}")
            );
        }
    }
}
