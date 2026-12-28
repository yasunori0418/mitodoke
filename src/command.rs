//! 設定に書いたコマンドの段を、シェルを通さずにつないで実行する。

use std::fmt;
use std::io::{self, Read};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};

use crate::config::CommandStage;

/// 読み手の閉じたパイプへ書いた段が受けるシグナルの番号。
const SIGPIPE: i32 = 13;

/// 段の列の実行の失敗。文は失敗した段のコマンドだけを名指す。
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// 段を起動できないか、出力を読めない。
    #[error("cannot run `{command}`: {source}")]
    Run {
        command: String,
        #[source]
        source: io::Error,
    },
    /// 段が 0 でない exit code かシグナルで終わった。最後でない段の SIGPIPE は数えず、段の並びで最初のものを示す。
    #[error("`{command}` {ended}")]
    Failed { command: String, ended: Ended },
}

/// 段が成功しなかった終わり方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Code(i32),
    Signal(i32),
}

impl fmt::Display for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code(code) => write!(f, "exited with status {code}"),
            Self::Signal(signal) => write!(f, "was terminated by signal {signal}"),
        }
    }
}

/// 段を前から順に起動してつなぎ、最後の段の標準出力を返す。最初の段の標準入力は閉じ、標準エラーは引き継ぐ。
pub fn run(stages: &[CommandStage], working_dir: &Path) -> Result<Vec<u8>, CommandError> {
    let mut children: Vec<(&CommandStage, Child)> = Vec::new();
    let mut previous: Option<ChildStdout> = None;
    for stage in stages {
        let stdin = previous.take().map_or_else(Stdio::null, Stdio::from);
        let spawned = Command::new(&stage.command)
            .args(&stage.args)
            .current_dir(working_dir)
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn();
        match spawned {
            Ok(mut child) => {
                previous = child.stdout.take();
                children.push((stage, child));
            }
            Err(source) => {
                reap(children);
                return Err(run_error(stage, source));
            }
        }
    }
    let mut output = Vec::new();
    let read = previous.map_or(Ok(0), |mut stdout| stdout.read_to_end(&mut output));
    let last = children.last().map(|(stage, _)| *stage);
    let statuses = reap(children);
    if let (Err(source), Some(stage)) = (read, last) {
        return Err(run_error(stage, source));
    }
    check_ended(statuses)?;
    Ok(output)
}

/// 段の終わり方を並びの順に調べ、最初の失敗を返す。
fn check_ended(statuses: Vec<(&CommandStage, io::Result<ExitStatus>)>) -> Result<(), CommandError> {
    let count = statuses.len();
    for (index, (stage, status)) in statuses.into_iter().enumerate() {
        let status = status.map_err(|source| run_error(stage, source))?;
        if let Some(ended) = failure(status, index + 1 == count) {
            return Err(CommandError::Failed {
                command: stage.command.clone(),
                ended,
            });
        }
    }
    Ok(())
}

/// 起動した段の終わりを、起動した順に待つ。
fn reap(children: Vec<(&CommandStage, Child)>) -> Vec<(&CommandStage, io::Result<ExitStatus>)> {
    children
        .into_iter()
        .map(|(stage, mut child)| (stage, child.wait()))
        .collect()
}

fn run_error(stage: &CommandStage, source: io::Error) -> CommandError {
    CommandError::Run {
        command: stage.command.clone(),
        source,
    }
}

/// 段の終わり方が失敗かを判定する。最後でない段は、あとの段が読み終えると SIGPIPE で終わりうるので数えない。
fn failure(status: ExitStatus, last: bool) -> Option<Ended> {
    match (status.code(), status.signal()) {
        (Some(0), _) => None,
        (None, Some(SIGPIPE)) if !last => None,
        (Some(code), _) => Some(Ended::Code(code)),
        (None, Some(signal)) => Some(Ended::Signal(signal)),
        (None, None) => Some(Ended::Code(-1)),
    }
}
