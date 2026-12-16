//! 引数を読んでサブコマンドを呼び分ける処理。共通のオプションを読み、引数の誤りを exit code 2 で終える。
//! usage-rs の型はこのモジュールの外へ出さない。

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

use usage_rs::help::Style;
use usage_rs::{Cli, Error as ArgError, Subcommands};

use crate::config::ConfigError;
use crate::load::LoadError;
use crate::outturn::{self, CommonCode, Run, RunError, RunInfo};
use crate::sara::ModelError;
use crate::time;

/// Check that quality documents keep their traceability.
#[derive(Debug, Cli)]
#[usage(
    bin = "mitodoke",
    version,
    unknown_flags = "error",
    spec_endpoint = false,
    disable_version_flag,
    disable_help_subcommand
)]
struct Args {
    /// Print the result as a JSON envelope
    #[usage(long, global)]
    json: bool,
    /// Read this config file instead of mitodoke.yaml in the working directory
    #[usage(long, global, value_name = "path")]
    config: Option<PathBuf>,
    #[usage(subcommand)]
    command: Command,
}

/// サブコマンドの一覧。
#[derive(Debug, Subcommands)]
enum Command {}

/// 1 つの実行の出力。`main` はこれを書き出して exit code で終える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: u8,
}

/// 引数（プログラムの名前を含めない）を読んで実行する。`working_dir` は絶対パスで渡す。
pub fn run(args: &[OsString], working_dir: &Path) -> Output {
    let (started, offset) = time::read_clock();
    let argv: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
    let error = match Args::parse_from(&argv) {
        Ok(parsed) => match parsed.command {},
        Err(error) => error,
    };
    if let ArgError::Help { cmd, long } = &error {
        return Output {
            stdout: Args::render_help_styled(cmd, *long, Style::PLAIN).unwrap_or_default(),
            stderr: String::new(),
            exit_code: 0,
        };
    }
    let diagnostic = usage_rs::render_failure_plain(Args::spec(), &argv, &error);
    // --json が誤りより後ろにあっても、引数の列にその語があればエンベロープを出す。
    if !argv.contains(&OsStr::new("--json")) {
        return Output {
            stdout: String::new(),
            stderr: diagnostic,
            exit_code: 2,
        };
    }
    let finished = time::read_clock().0;
    let run = Run {
        command: outturn::UNKNOWN_COMMAND.to_string(),
        started_at: time::write(&started, offset),
        finished_at: time::write(&finished, offset),
        working_directory: working_dir.to_path_buf(),
        info: RunInfo::default(),
    };
    let report = outturn::error_report(&run, None, vec![run_error_of(&error, &diagnostic)]);
    Output {
        stdout: report.to_json(),
        stderr: String::new(),
        exit_code: report.exit_code(),
    }
}

/// 引数の誤りを `E_INPUT` の誤りにする。文は診断の 1 行目から `error: ` を除いたもので、原因のトークンを添える。
fn run_error_of(error: &ArgError<'static, '_>, diagnostic: &str) -> RunError {
    if matches!(error, ArgError::MissingSubcommand) {
        return RunError {
            code: CommonCode::Input,
            message: "a subcommand is required".to_string(),
            detail: Vec::new(),
        };
    }
    let first = diagnostic.lines().next().unwrap_or_default();
    let message = first.strip_prefix("error: ").unwrap_or(first).to_string();
    let argument = match error {
        ArgError::UnknownFlag { token } | ArgError::UnexpectedArg { token } => {
            Some(String::from_utf8_lossy(token).into_owned())
        }
        ArgError::MissingFlagValue { flag } => flag.longs.first().map(|long| format!("--{long}")),
        _ => None,
    };
    RunError {
        code: CommonCode::Input,
        message,
        detail: argument
            .map(|a| vec![("argument".to_string(), a)])
            .unwrap_or_default(),
    }
}

/// ファイルの読み書きの誤りの種類から共通コードを選ぶ。
fn code_of_io(kind: io::ErrorKind) -> CommonCode {
    match kind {
        io::ErrorKind::NotFound => CommonCode::NotFound,
        io::ErrorKind::PermissionDenied => CommonCode::Permission,
        _ => CommonCode::Io,
    }
}

impl From<ConfigError> for RunError {
    fn from(error: ConfigError) -> Self {
        let code = match &error {
            ConfigError::NotFound { .. } => CommonCode::NotFound,
            ConfigError::Read { source, .. } => code_of_io(source.kind()),
            ConfigError::Invalid { .. } | ConfigError::AltersBuiltin { .. } => CommonCode::Input,
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

impl From<LoadError> for RunError {
    fn from(error: LoadError) -> Self {
        let code = match &error {
            LoadError::Model(ModelError::Read { source, .. }) => code_of_io(source.kind()),
            LoadError::Model(ModelError::Invalid { .. }) => CommonCode::Input,
            LoadError::Model(ModelError::InstallFailed { .. }) | LoadError::Internal(_) => {
                CommonCode::Internal
            }
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::sara::GraphError;

    fn read_error(kind: io::ErrorKind) -> LoadError {
        LoadError::Model(ModelError::Read {
            path: PathBuf::from("/work/model.yaml"),
            source: io::Error::from(kind),
        })
    }

    #[test]
    fn config_not_found_maps_to_notfound_and_names_the_path() {
        let error = RunError::from(ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        });

        assert_eq!(error.code, CommonCode::NotFound);
        assert!(error.message.contains("/work/mitodoke.yaml"), "{error:?}");
        assert!(error.detail.is_empty());
    }

    #[test]
    fn unreadable_model_file_maps_by_io_error_kind() {
        for (kind, code) in [
            (io::ErrorKind::NotFound, CommonCode::NotFound),
            (io::ErrorKind::PermissionDenied, CommonCode::Permission),
            (io::ErrorKind::InvalidData, CommonCode::Io),
        ] {
            let error = RunError::from(read_error(kind));

            assert_eq!(error.code, code, "{kind:?}");
            assert!(error.message.contains("/work/model.yaml"), "{error:?}");
            assert!(error.detail.is_empty());
        }
    }

    #[test]
    fn invalid_model_maps_to_input() {
        let error = RunError::from(LoadError::Model(ModelError::Invalid {
            message: "Invalid config file /work/model.yaml: x".to_string(),
        }));

        assert_eq!(error.code, CommonCode::Input);
    }

    #[test]
    fn install_failure_and_graph_error_map_to_internal() {
        let install = RunError::from(LoadError::Model(ModelError::InstallFailed {
            path: PathBuf::from("/work/model.yaml"),
        }));
        let graph = RunError::from(LoadError::Internal(GraphError {
            kind: "Io".to_string(),
            message: "x".to_string(),
        }));

        assert_eq!(install.code, CommonCode::Internal);
        assert_eq!(graph.code, CommonCode::Internal);
    }

    #[test]
    fn unreadable_config_file_maps_by_io_error_kind() {
        for (kind, code) in [
            (io::ErrorKind::NotFound, CommonCode::NotFound),
            (io::ErrorKind::PermissionDenied, CommonCode::Permission),
            (io::ErrorKind::InvalidData, CommonCode::Io),
        ] {
            let error = RunError::from(ConfigError::Read {
                path: PathBuf::from("/work/mitodoke.yaml"),
                source: io::Error::from(kind),
            });

            assert_eq!(error.code, code, "{kind:?}");
            assert!(error.message.contains("/work/mitodoke.yaml"), "{error:?}");
            assert!(error.detail.is_empty());
        }
    }

    #[test]
    fn invalid_config_maps_to_input() {
        let error = RunError::from(ConfigError::Invalid {
            path: PathBuf::from("/work/mitodoke.yaml"),
            message: "x".to_string(),
        });

        assert_eq!(error.code, CommonCode::Input);
        assert_eq!(error.message, "invalid config file /work/mitodoke.yaml: x");
        assert!(error.detail.is_empty());
    }

    #[test]
    fn builtin_change_maps_to_input() {
        let error = RunError::from(ConfigError::AltersBuiltin {
            path: PathBuf::from("/work/mitodoke.yaml"),
            message: "x".to_string(),
        });

        assert_eq!(error.code, CommonCode::Input);
        assert_eq!(
            error.message,
            "config file /work/mitodoke.yaml changes the built-in definitions: x"
        );
        assert!(error.detail.is_empty());
    }
}
