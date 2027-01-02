//! 引数を読んでサブコマンドを呼び分ける処理。共通のオプションを読み、引数の誤りを exit code 2 で終える。
//! usage-rs の型はこのモジュールの外へ出さない。

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

use usage_rs::help::Style;
use usage_rs::{Args as SubcommandArgs, Cli, Error as ArgError, Subcommands};

use crate::check::{self, CheckError};
use crate::config::{self, ConfigError};
use crate::contract::freshness::{UnreadableStamp, UnreadableStampsError};
use crate::contract::generated_update::{
    GeneratedUpdateError, UnreadableDesign, UnreadableDesignsError,
};
use crate::dialogue::DialogueError;
use crate::fresh::{self, FreshError};
use crate::gap::{self, GapError};
use crate::generate::GenerateError;
use crate::git::GitError;
use crate::human_id::HumanIdError;
use crate::index::{self, IndexError};
use crate::init::{self, TemplateError};
use crate::inventory::{InventoryError, InventoryProblem};
use crate::load::{LoadError, UnreadableError, ViolationError};
use crate::matrix::{self, DuplicateAsset, DuplicateAssetError, MatrixError};
use crate::model::{self, ModelCommandError};
use crate::new::{self, NewError};
use crate::outturn::{self, Change, CommandKind, CommonCode, ResultItem, Run, RunError, RunInfo};
use crate::sara::{Finding, ModelError};
use crate::terminal;
use crate::time;
use crate::verify::{
    self, CommentSource, Ending, InteractError, Outcome, UncommittedError, UnrecordableError,
    VerifyError,
};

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
    /// Use this config file instead of mitodoke.yaml in the working directory
    #[usage(long, global, value_name = "path")]
    config: Option<PathBuf>,
    #[usage(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommands)]
enum Command {
    Init(InitArgs),
    Model(ModelArgs),
    Index(IndexArgs),
    New(NewArgs),
    Gap(GapArgs),
    Fresh(FreshArgs),
    Check(CheckArgs),
    Matrix(MatrixArgs),
    Verify(VerifyArgs),
}

/// Create the initial config file
#[derive(Debug, SubcommandArgs)]
struct InitArgs;

/// Generate model.yaml and sara.toml from the config file
#[derive(Debug, SubcommandArgs)]
struct ModelArgs {
    /// Report files that differ from the generated content without writing them
    #[usage(long)]
    check: bool,
}

/// Generate the index.md files from the config file and the items
#[derive(Debug, SubcommandArgs)]
struct IndexArgs {
    /// Report index.md files that differ from the generated content without writing them
    #[usage(long)]
    check: bool,
}

/// Create an item file with the frontmatter of its type
#[derive(Debug, SubcommandArgs)]
struct NewArgs {
    /// The type of the item: its id, the id with hyphens, or its lowercase prefix
    #[usage(arg, value_name = "type")]
    type_id: String,
    /// The file name of the item without .md
    #[usage(arg, value_name = "slug")]
    slug: String,
    /// The directory of the item, relative to the directory of the config file
    #[usage(arg, value_name = "location")]
    location: String,
    /// The value of generated.by, instead of MITODOKE_GENERATED_BY
    #[usage(long, var, value_name = "by")]
    by: Vec<String>,
    /// Frontmatter values: --id, --name, --description (-d) and a --<field> or --<relation> option per field and relation of the type, which takes one or more values for a list field or a relation
    #[usage(arg, double_dash = "required", value_name = "options")]
    options: Vec<String>,
}

/// Report missing connections between items and how far the items are connected
#[derive(Debug, SubcommandArgs)]
struct GapArgs;

/// Report items that need another review
#[derive(Debug, SubcommandArgs)]
struct FreshArgs {
    /// The revision to compare with, to report items whose body changed without a new generated.at
    #[usage(long, var, value_name = "revision")]
    base: Vec<String>,
}

/// Check the items, their connections and the generated index.md files against every contract
#[derive(Debug, SubcommandArgs)]
struct CheckArgs {
    /// The revision to compare with, to report items whose body changed without a new generated.at
    #[usage(long, var, value_name = "revision")]
    base: Vec<String>,
}

/// List the test cases, test conditions and risks behind each test asset
#[derive(Debug, SubcommandArgs)]
struct MatrixArgs;

/// Record a human verification of an item
#[derive(Debug, SubcommandArgs)]
#[usage(args_override_self = false)]
struct VerifyArgs {
    /// The ID or the file of the item to record
    #[usage(arg, value_name = "item")]
    item: Option<String>,
    /// Choose items and record them in a dialogue
    #[usage(short, long, conflicts("item", "--message", "--file", "--editor"))]
    interactive: bool,
    /// The comment, used as the body of the commit message
    #[usage(short, long, value_name = "text", group = "comment")]
    message: Option<String>,
    /// The file that holds the comment
    #[usage(short, long, value_name = "path", group = "comment")]
    file: Option<PathBuf>,
    /// Write the comment with editor_command of the config file
    #[usage(short, long, group = "comment")]
    editor: bool,
}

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
        Ok(parsed) => return dispatch(parsed, working_dir, (started, offset)),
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
    // --json が誤りより後ろにあっても、`--` より前にその語があればエンベロープを出す。
    let mut before_separator = argv.iter().take_while(|a| **a != OsStr::new("--"));
    if !before_separator.any(|a| *a == OsStr::new("--json")) {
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

/// 読んだ引数でサブコマンドを実行し、結果を出力にする。
fn dispatch(args: Args, working_dir: &Path, clock: (time::Timestamp, time::LocalOffset)) -> Output {
    let mut info = RunInfo::default();
    let mut created = None;
    let mut gap_info = None;
    let mut fresh_info = None;
    let mut check_info = None;
    let mut matrix_info = None;
    let mut interrupted = false;
    let (command, kind, result) = match args.command {
        Command::Init(InitArgs) => (
            "init",
            CommandKind::Writes,
            init::run(working_dir, args.config.as_deref()).map_err(|e| vec![e.into()]),
        ),
        Command::Model(model_args) => {
            let kind = if model_args.check {
                CommandKind::WritesChecked
            } else {
                CommandKind::Writes
            };
            let result = config::locate(working_dir, args.config.as_deref())
                .map_err(|e| vec![e.into()])
                .and_then(|file| {
                    let result = model::run(&file, model_args.check);
                    if model_read_config(&result) {
                        info.config_file = Some(file.path.clone());
                    }
                    result.map_err(|e| vec![e.into()])
                });
            ("model", kind, result)
        }
        Command::Index(index_args) => {
            let kind = if index_args.check {
                CommandKind::WritesChecked
            } else {
                CommandKind::Writes
            };
            let result = config::locate(working_dir, args.config.as_deref())
                .map_err(|e| vec![e.into()])
                .and_then(|file| {
                    let result = index::run(&file, index_args.check);
                    if index_read_config(&result) {
                        info.config_file = Some(file.path.clone());
                    }
                    result.map_err(Vec::from)
                });
            ("index", kind, result)
        }
        Command::New(new_args) => {
            let result = match new_args.by.as_slice() {
                [_, _, ..] => Err(vec![RunError {
                    code: CommonCode::Input,
                    message: "--by is given more than once".to_string(),
                    detail: vec![("argument".to_string(), "--by".to_string())],
                }]),
                by => config::locate(working_dir, args.config.as_deref())
                    .map_err(|e| vec![e.into()])
                    .and_then(|file| {
                        let request = new::Request {
                            type_id: &new_args.type_id,
                            slug: &new_args.slug,
                            location: &new_args.location,
                            by: by.first().map(String::as_str),
                            options: &new_args.options,
                        };
                        let env = new::Environment {
                            generated_by: std::env::var_os(new::GENERATED_BY_ENV),
                            terminal: terminal::current_run_is_terminal(),
                            working_dir,
                            at: time::write(&clock.0, clock.1),
                        };
                        let mut used = new::Used::default();
                        let result = new::run(&file, request, env, &mut used);
                        if new_read_config(&result) {
                            info.config_file = Some(file.path.clone());
                        }
                        info.generated_by_env = used.generated_by_env;
                        info.human_id = used.human_id;
                        result.map_err(Vec::from).map(|item| {
                            created = Some(item);
                            Vec::new()
                        })
                    }),
            };
            ("new", CommandKind::Writes, result)
        }
        Command::Gap(GapArgs) => {
            let result = config::locate(working_dir, args.config.as_deref())
                .map_err(|e| vec![e.into()])
                .and_then(|file| {
                    let result = gap::run(&file);
                    if gap_read_config(&result) {
                        info.config_file = Some(file.path.clone());
                    }
                    result.map_err(Vec::from).map(|gaps| {
                        gap_info = Some(gaps.info);
                        gaps.items
                    })
                });
            ("gap", CommandKind::ReadOnly, result)
        }
        Command::Fresh(fresh_args) => {
            let result = single_base(&fresh_args.base).and_then(|base| {
                let file = config::locate(working_dir, args.config.as_deref())
                    .map_err(|e| vec![e.into()])?;
                let result = fresh::run(&file, &clock.0, base);
                if fresh_read_config(&result) {
                    info.config_file = Some(file.path.clone());
                }
                result.map_err(Vec::from).map(|freshness| {
                    fresh_info = Some(freshness.info);
                    freshness.items
                })
            });
            ("fresh", CommandKind::ReadOnly, result)
        }
        Command::Check(check_args) => {
            let result = single_base(&check_args.base).and_then(|base| {
                let file = config::locate(working_dir, args.config.as_deref())
                    .map_err(|e| vec![e.into()])?;
                let result = check::run(&file, &clock.0, base);
                if check_read_config(&result) {
                    info.config_file = Some(file.path.clone());
                }
                result.map_err(Vec::from).map(|checked| {
                    check_info = Some(checked.info);
                    checked.items
                })
            });
            ("check", CommandKind::ReadOnly, result)
        }
        Command::Matrix(MatrixArgs) => {
            let result = config::locate(working_dir, args.config.as_deref())
                .map_err(|e| vec![e.into()])
                .and_then(|file| {
                    let result = matrix::run(&file);
                    if matrix_read_config(&result) {
                        info.config_file = Some(file.path.clone());
                    }
                    result.map_err(Vec::from).map(|table| {
                        matrix_info = Some(table);
                        Vec::new()
                    })
                });
            ("matrix", CommandKind::ReadOnly, result)
        }
        Command::Verify(verify_args) if verify_args.interactive && !args.json => {
            return interactive_verify(args.config.as_deref(), working_dir);
        }
        Command::Verify(verify_args) => {
            let result = verify_request(&verify_args).and_then(|request| {
                let file = config::locate(working_dir, args.config.as_deref())
                    .map_err(|e| vec![e.into()])?;
                let env = verify::Environment {
                    terminal: terminal::current_run_is_terminal(),
                    working_dir,
                };
                let mut used = verify::Used::default();
                let result = verify::run(&file, request, env, &mut used);
                if verify_read_config(&result) {
                    info.config_file = Some(file.path.clone());
                }
                info.human_id = used.human_id;
                Ok(match result.map_err(Vec::from)? {
                    Outcome::Recorded(path) => vec![ResultItem::file(path, Change::Modify)],
                    Outcome::Interrupted => {
                        interrupted = true;
                        Vec::new()
                    }
                })
            });
            ("verify", CommandKind::Writes, result)
        }
    };
    let (started, offset) = clock;
    let finished = time::read_clock().0;
    let run = Run {
        command: command.to_string(),
        started_at: time::write(&started, offset),
        finished_at: time::write(&finished, offset),
        working_directory: working_dir.to_path_buf(),
        info,
    };
    if interrupted {
        let message = "verify was interrupted; nothing is recorded";
        let report = outturn::interrupted_report(&run, message);
        let (stdout, stderr) = if args.json {
            (report.to_json(), String::new())
        } else {
            (String::new(), format!("error: {message}\n"))
        };
        return Output {
            stdout,
            stderr,
            exit_code: report.exit_code(),
        };
    }
    match (
        created,
        gap_info,
        fresh_info,
        check_info,
        matrix_info,
        result,
    ) {
        (_, _, _, _, Some(info), Ok(_)) => {
            let report = outturn::matrix_report(&run, &info);
            Output {
                stdout: if args.json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        (Some(item), _, _, _, _, Ok(_)) => {
            let report = outturn::created_report(&run, &item.id, item.file);
            Output {
                stdout: if args.json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        (_, _, _, Some(info), _, Ok(items)) => {
            let report = outturn::check_report(&run, items, &info);
            Output {
                stdout: if args.json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        (_, _, Some(info), _, _, Ok(items)) => {
            let report = outturn::fresh_report(&run, items, &info);
            Output {
                stdout: if args.json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        (_, Some(info), _, _, _, Ok(items)) => {
            let report = outturn::gap_report(&run, items, &info);
            Output {
                stdout: if args.json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        (_, _, _, _, _, result) => output_of(&run, kind, result, args.json),
    }
}

/// 対話の `verify` を実行する。画面は途中で端末に出ているので、結果は exit code と誤りの診断だけにする。
fn interactive_verify(config: Option<&Path>, working_dir: &Path) -> Output {
    let env = verify::Environment {
        terminal: terminal::current_run_is_terminal(),
        working_dir,
    };
    let located = config::locate(working_dir, config).map_err(|e| vec![e.into()]);
    let result = located.and_then(|file| verify::interact(&file, env).map_err(Vec::from));
    let (stderr, exit_code) = match result {
        Ok(Ending::Finished) => (String::new(), 0),
        Ok(Ending::Interrupted) => (String::new(), 130),
        Err(errors) => (outturn::diagnostic_text(&errors), 2),
    };
    Output {
        stdout: String::new(),
        stderr,
        exit_code,
    }
}

/// `--base` の値を返す。2 回書いた `--base` は、同じ値でも引数の誤りにする。
fn single_base(base: &[String]) -> Result<Option<&str>, Vec<RunError>> {
    match base {
        [_, _, ..] => Err(vec![RunError {
            code: CommonCode::Input,
            message: "--base is given more than once".to_string(),
            detail: vec![("argument".to_string(), "--base".to_string())],
        }]),
        base => Ok(base.first().map(String::as_str)),
    }
}

/// `verify` の引数から記録の要求を作る。item が無いことと、標準入力を指す `--file` と、`--json` を付けた対話は
/// 引数の誤りにする。`--json` の無い対話は渡さない。
fn verify_request(args: &VerifyArgs) -> Result<verify::Request<'_>, Vec<RunError>> {
    let error = |message: &str, argument: &str| {
        vec![RunError {
            code: CommonCode::Input,
            message: message.to_string(),
            detail: vec![("argument".to_string(), argument.to_string())],
        }]
    };
    if args.interactive {
        let message = "--interactive cannot be used with --json";
        return Err(error(message, "--json"));
    }
    let item = args.item.as_deref();
    let item = item.ok_or_else(|| error("verify needs an item or --interactive", "item"))?;
    let comment = match (&args.message, &args.file) {
        (Some(text), _) => CommentSource::Message(text),
        (None, Some(path)) if path.as_os_str() == "-" => {
            let message = "--file does not read standard input; give the path of a file";
            return Err(error(message, "--file"));
        }
        (None, Some(path)) => CommentSource::File(path),
        (None, None) if args.editor => CommentSource::Editor,
        (None, None) => CommentSource::None,
    };
    Ok(verify::Request { item, comment })
}

/// 設定ファイルを開いて読めたかを返す。ファイルが無いときと読めないときだけ偽にする。
fn generate_read_config(error: &GenerateError) -> bool {
    match error {
        GenerateError::Config(ConfigError::NotFound { .. } | ConfigError::Read { .. }) => false,
        GenerateError::Config(ConfigError::Invalid { .. } | ConfigError::AltersBuiltin { .. })
        | GenerateError::Custom { .. } => true,
    }
}

fn model_read_config<T>(result: &Result<T, ModelCommandError>) -> bool {
    match result {
        Err(ModelCommandError::Generate(error)) => generate_read_config(error),
        Ok(_) | Err(ModelCommandError::Read { .. } | ModelCommandError::Write { .. }) => true,
    }
}

fn index_read_config<T>(result: &Result<T, IndexError>) -> bool {
    match result {
        Err(IndexError::Generate(error)) => generate_read_config(error),
        Ok(_)
        | Err(
            IndexError::Load(_)
            | IndexError::Unreadable(_)
            | IndexError::Read { .. }
            | IndexError::Write { .. },
        ) => true,
    }
}

fn new_read_config<T>(result: &Result<T, NewError>) -> bool {
    match result {
        Err(NewError::Generate(error)) => generate_read_config(error),
        Ok(_)
        | Err(
            NewError::Load(_)
            | NewError::Unreadable(_)
            | NewError::Rejected(_)
            | NewError::HumanId(_)
            | NewError::Template(_)
            | NewError::Write { .. },
        ) => true,
    }
}

fn gap_read_config<T>(result: &Result<T, GapError>) -> bool {
    match result {
        Err(GapError::Generate(error)) => generate_read_config(error),
        Ok(_) | Err(GapError::Load(_) | GapError::Unreadable(_) | GapError::Violation(_)) => true,
    }
}

fn fresh_read_config<T>(result: &Result<T, FreshError>) -> bool {
    match result {
        Err(FreshError::Generate(error)) => generate_read_config(error),
        Ok(_)
        | Err(
            FreshError::Load(_)
            | FreshError::Unreadable(_)
            | FreshError::Violation(_)
            | FreshError::Stamps(_)
            | FreshError::Git(_)
            | FreshError::GeneratedUpdate(_)
            | FreshError::Designs(_),
        ) => true,
    }
}

fn check_read_config<T>(result: &Result<T, CheckError>) -> bool {
    match result {
        Err(CheckError::Generate(error)) => generate_read_config(error),
        Ok(_)
        | Err(
            CheckError::Load(_)
            | CheckError::Index(_)
            | CheckError::TestDesign(_)
            | CheckError::Inventory(_)
            | CheckError::Git(_)
            | CheckError::GeneratedUpdate(_),
        ) => true,
    }
}

fn matrix_read_config<T>(result: &Result<T, MatrixError>) -> bool {
    match result {
        Err(MatrixError::Generate(error)) => generate_read_config(error),
        Ok(_)
        | Err(
            MatrixError::Load(_)
            | MatrixError::Unreadable(_)
            | MatrixError::Inventory(_)
            | MatrixError::Duplicate(_),
        ) => true,
    }
}

/// 端末からの実行でないと分かった実行は、設定ファイルを読む前に終わる。
fn verify_read_config<T>(result: &Result<T, VerifyError>) -> bool {
    match result {
        Err(VerifyError::Generate(error)) => generate_read_config(error),
        Err(VerifyError::NotTerminal) => false,
        Ok(_)
        | Err(
            VerifyError::HumanId(_)
            | VerifyError::Load(_)
            | VerifyError::Unreadable(_)
            | VerifyError::Violation(_)
            | VerifyError::ItemNotFound { .. }
            | VerifyError::Deprecated { .. }
            | VerifyError::EditorNotConfigured
            | VerifyError::Stamps(_)
            | VerifyError::Unrecordable(_)
            | VerifyError::Git(_)
            | VerifyError::Uncommitted(_)
            | VerifyError::Comment { .. }
            | VerifyError::CommentNotUtf8 { .. }
            | VerifyError::Questions { .. }
            | VerifyError::Read { .. }
            | VerifyError::Changed { .. }
            | VerifyError::Write { .. }
            | VerifyError::Dialogue(_)
            | VerifyError::Commit { .. }
            | VerifyError::Restore { .. },
        ) => true,
    }
}

/// 結果を `--json` ならエンベロープ、そうでなければ text にする。exit code 2 の text は標準エラーに出す。
fn output_of(
    run: &Run,
    kind: CommandKind,
    result: Result<Vec<ResultItem>, Vec<RunError>>,
    json: bool,
) -> Output {
    match result {
        Ok(items) => {
            let report = outturn::report(run, kind, items, None);
            Output {
                stdout: if json {
                    report.to_json()
                } else {
                    report.to_text()
                },
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        Err(errors) if json => {
            let report = outturn::error_report(run, Some(kind), errors);
            Output {
                stdout: report.to_json(),
                stderr: String::new(),
                exit_code: report.exit_code(),
            }
        }
        Err(errors) => Output {
            stdout: String::new(),
            stderr: outturn::diagnostic_text(&errors),
            exit_code: 2,
        },
    }
}

/// 引数の誤りを `E_INPUT` の誤りにする。文は診断の 1 行目から `error: ` を除いたものにする。
/// 原因のトークンか、誤りの値が名指す引数の名前を添え、どちらも無い種類には何も添えない。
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
        ArgError::ArgRequiresDoubleDash { arg } => Some(arg.name.to_string()),
        ArgError::MissingRequired { name }
        | ArgError::DuplicateFlag { name }
        | ArgError::InvalidChoice { name, .. }
        | ArgError::VarTooFew { name, .. }
        | ArgError::VarTooMany { name, .. }
        | ArgError::ConflictingFlags { name, .. } => Some((*name).to_string()),
        ArgError::InvalidValue(invalid) => Some(invalid.name.to_string()),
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

impl From<GenerateError> for RunError {
    fn from(error: GenerateError) -> Self {
        match error {
            GenerateError::Config(error) => error.into(),
            custom @ GenerateError::Custom { .. } => RunError {
                code: CommonCode::Input,
                message: custom.to_string(),
                detail: Vec::new(),
            },
        }
    }
}

impl From<ModelCommandError> for RunError {
    fn from(error: ModelCommandError) -> Self {
        match error {
            ModelCommandError::Generate(error) => error.into(),
            ModelCommandError::Read { ref source, .. }
            | ModelCommandError::Write { ref source, .. } => RunError {
                code: code_of_io(source.kind()),
                message: error.to_string(),
                detail: Vec::new(),
            },
        }
    }
}

impl From<TemplateError> for RunError {
    fn from(error: TemplateError) -> Self {
        let code = match &error {
            TemplateError::Exists { .. } => CommonCode::Precondition,
            TemplateError::Write { source, .. } => code_of_io(source.kind()),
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

/// 識別子のコマンドの誤り。コマンドを起動できないか失敗したら `E_IO`、出力の誤りと設定の欠けは `E_PRECONDITION` にする。
impl From<HumanIdError> for RunError {
    fn from(error: HumanIdError) -> Self {
        let code = match &error {
            HumanIdError::Run { .. } | HumanIdError::Failed { .. } => CommonCode::Io,
            HumanIdError::NotConfigured | HumanIdError::Output(_) => CommonCode::Precondition,
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

/// new の誤り。拒んだ起票は `E_PRECONDITION`、読み飛ばしはファイルごとの誤りにする。
impl From<NewError> for Vec<RunError> {
    fn from(error: NewError) -> Self {
        let code = match error {
            NewError::Generate(error) => return vec![error.into()],
            NewError::Load(error) => return vec![error.into()],
            NewError::Unreadable(error) => return error.into(),
            NewError::HumanId(error) => return vec![error.into()],
            NewError::Rejected(_) => CommonCode::Precondition,
            NewError::Template(_) => CommonCode::Internal,
            NewError::Write { ref source, .. } => code_of_io(source.kind()),
        };
        vec![RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }]
    }
}

/// index の誤り。読み飛ばしはファイルごとの誤りにし、ほかは 1 つの誤りにする。
impl From<IndexError> for Vec<RunError> {
    fn from(error: IndexError) -> Self {
        match error {
            IndexError::Generate(error) => vec![error.into()],
            IndexError::Load(error) => vec![error.into()],
            IndexError::Unreadable(error) => error.into(),
            IndexError::Read { ref source, .. } | IndexError::Write { ref source, .. } => {
                vec![RunError {
                    code: code_of_io(source.kind()),
                    message: error.to_string(),
                    detail: Vec::new(),
                }]
            }
        }
    }
}

/// gap の誤り。読み飛ばしはファイルごと、sara check の項目の違反は違反ごとの誤りにし、ほかは 1 つの誤りにする。
impl From<GapError> for Vec<RunError> {
    fn from(error: GapError) -> Self {
        match error {
            GapError::Generate(error) => vec![error.into()],
            GapError::Load(error) => vec![error.into()],
            GapError::Unreadable(error) => error.into(),
            GapError::Violation(error) => error.into(),
        }
    }
}

/// fresh の誤り。読み飛ばし、sara check の項目の違反、読めない時刻は見つけたものごとの誤りにし、ほかは 1 つの誤りにする。
impl From<FreshError> for Vec<RunError> {
    fn from(error: FreshError) -> Self {
        match error {
            FreshError::Generate(error) => vec![error.into()],
            FreshError::Load(error) => vec![error.into()],
            FreshError::Unreadable(error) => error.into(),
            FreshError::Violation(error) => error.into(),
            FreshError::Stamps(error) => error.into(),
            FreshError::Git(error) => vec![error.into()],
            FreshError::GeneratedUpdate(error) => vec![error.into()],
            FreshError::Designs(error) => error.into(),
        }
    }
}

/// 比べるコミットを決められなければ `E_NOTFOUND`、git の失敗は起動の誤りの種類に依らず `E_IO` にする。
impl From<GitError> for RunError {
    fn from(error: GitError) -> Self {
        let code = match &error {
            GitError::UnknownRevision { .. } | GitError::NoMergeBase { .. } => CommonCode::NotFound,
            GitError::Run { .. } | GitError::Interrupted { .. } | GitError::Failed { .. } => {
                CommonCode::Io
            }
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

impl From<GeneratedUpdateError> for RunError {
    fn from(error: GeneratedUpdateError) -> Self {
        let code = match &error {
            GeneratedUpdateError::DuplicateId { .. }
            | GeneratedUpdateError::Design { .. }
            | GeneratedUpdateError::NotUtf8 { .. }
            | GeneratedUpdateError::Document { .. }
            | GeneratedUpdateError::GeneratedAt { .. } => CommonCode::Input,
            GeneratedUpdateError::Read { source, .. } => code_of_io(source.kind()),
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

/// 作業ツリーの側の読めない対の JSON を、ファイルごとの `E_INPUT` の誤りにする。
impl From<UnreadableDesignsError> for Vec<RunError> {
    fn from(error: UnreadableDesignsError) -> Self {
        let run_error = |design: UnreadableDesign| RunError {
            code: CommonCode::Input,
            message: design.to_string(),
            detail: vec![("path".to_string(), design.path.display().to_string())],
        };
        error.designs.into_iter().map(run_error).collect()
    }
}

/// 有効な item の読めない時刻を、値ごとの `E_INPUT` の誤りにする。文は ID とファイルとキーを名指す。
impl From<UnreadableStampsError> for Vec<RunError> {
    fn from(error: UnreadableStampsError) -> Self {
        let run_error = |stamp: UnreadableStamp| RunError {
            code: CommonCode::Input,
            message: stamp.to_string(),
            detail: vec![("path".to_string(), stamp.path.display().to_string())],
        };
        error.stamps.into_iter().map(run_error).collect()
    }
}

/// sara check の項目の違反を、違反ごとの `E_INPUT` の誤りにする。文は契約名と、分かるときは ID とファイルを名指す。
impl From<ViolationError> for Vec<RunError> {
    fn from(error: ViolationError) -> Self {
        let run_error = |finding: Finding| {
            let contract = finding.kind.contract_name();
            let path = finding.file.map(|f| f.display().to_string());
            let mut subject = finding.ids;
            subject.extend(path.iter().map(|p| format!("({p})")));
            let message = if subject.is_empty() {
                format!("{contract}: {}", finding.message)
            } else {
                format!("{contract}: {}: {}", subject.join(" "), finding.message)
            };
            let mut detail = vec![("contract".to_string(), contract.to_string())];
            detail.extend(path.map(|p| ("path".to_string(), p)));
            RunError {
                code: CommonCode::Input,
                message,
                detail,
            }
        };
        error.findings.into_iter().map(run_error).collect()
    }
}

/// check の誤り。対の JSON の読み取りの失敗は 1 つの誤りにし、ほかは入れ子の誤りと同じ誤りにする。
impl From<CheckError> for Vec<RunError> {
    fn from(error: CheckError) -> Self {
        match error {
            CheckError::Generate(error) => vec![error.into()],
            CheckError::Load(error) => vec![error.into()],
            CheckError::Index(error) => error.into(),
            CheckError::TestDesign(error) => vec![RunError {
                code: code_of_io(error.source.kind()),
                message: error.to_string(),
                detail: Vec::new(),
            }],
            CheckError::Inventory(error) => error.into(),
            CheckError::Git(error) => vec![error.into()],
            CheckError::GeneratedUpdate(error) => vec![error.into()],
        }
    }
}

/// matrix の誤り。読み飛ばし、一覧の誤り、重複は見つけたものごとの誤りにし、ほかは 1 つの誤りにする。
impl From<MatrixError> for Vec<RunError> {
    fn from(error: MatrixError) -> Self {
        match error {
            MatrixError::Generate(error) => vec![error.into()],
            MatrixError::Load(error) => vec![error.into()],
            MatrixError::Unreadable(error) => error.into(),
            MatrixError::Inventory(error) => error.into(),
            MatrixError::Duplicate(error) => error.into(),
        }
    }
}

/// 端末とのやりとりの誤り。理由に依らず `E_IO` にする。
impl From<DialogueError> for RunError {
    fn from(error: DialogueError) -> Self {
        let code = match &error {
            DialogueError::Signal { .. }
            | DialogueError::Read { .. }
            | DialogueError::Write { .. }
            | DialogueError::Comment { .. }
            | DialogueError::Command(_) => CommonCode::Io,
        };
        RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }
    }
}

/// verify の誤り。未コミットの変更はファイルごと、書けない `verified` は item ごとの誤りにし、
/// verify が自分の規則で拒んだ記録は `E_PRECONDITION` にする。
impl From<VerifyError> for Vec<RunError> {
    fn from(error: VerifyError) -> Self {
        let code = match error {
            VerifyError::Generate(error) => return vec![error.into()],
            VerifyError::HumanId(error) => return vec![error.into()],
            VerifyError::Load(error) => return vec![error.into()],
            VerifyError::Unreadable(error) => return error.into(),
            VerifyError::Violation(error) => return error.into(),
            VerifyError::Stamps(error) => return error.into(),
            VerifyError::Git(error) => return vec![error.into()],
            VerifyError::Dialogue(error) => return vec![error.into()],
            VerifyError::Unrecordable(UnrecordableError { items }) => {
                return items.iter().map(|i| refused(i.to_string())).collect();
            }
            VerifyError::Uncommitted(UncommittedError { paths }) => {
                let message = |p: &PathBuf| format!("{} has uncommitted changes", p.display());
                return paths.iter().map(|p| refused(message(p))).collect();
            }
            VerifyError::ItemNotFound { .. } => CommonCode::NotFound,
            VerifyError::NotTerminal
            | VerifyError::Deprecated { .. }
            | VerifyError::EditorNotConfigured
            | VerifyError::Changed { .. } => CommonCode::Precondition,
            VerifyError::CommentNotUtf8 { .. } => CommonCode::Input,
            VerifyError::Questions { .. } | VerifyError::Commit { .. } => CommonCode::Io,
            VerifyError::Comment { ref source, .. }
            | VerifyError::Read { ref source, .. }
            | VerifyError::Write { ref source, .. }
            | VerifyError::Restore { ref source, .. } => code_of_io(source.kind()),
        };
        vec![RunError {
            code,
            message: error.to_string(),
            detail: Vec::new(),
        }]
    }
}

/// 対話の誤り。持つ誤りを順に写してつなぐ。
impl From<InteractError> for Vec<RunError> {
    fn from(error: InteractError) -> Self {
        let errors = error.errors.into_iter();
        errors.flat_map(Vec::<RunError>::from).collect()
    }
}

/// サブコマンドが自分の規則で拒んだことの誤り。
fn refused(message: String) -> RunError {
    RunError {
        code: CommonCode::Precondition,
        message,
        detail: Vec::new(),
    }
}

/// 重複したテスト資産を、資産ごとの `E_INPUT` の誤りにする。文は資産識別子とすべての出どころを名指す。
impl From<DuplicateAssetError> for Vec<RunError> {
    fn from(error: DuplicateAssetError) -> Self {
        let run_error = |asset: DuplicateAsset| RunError {
            code: CommonCode::Input,
            message: asset.to_string(),
            detail: Vec::new(),
        };
        error.assets.into_iter().map(run_error).collect()
    }
}

/// テスト資産の一覧の誤りを、見つけた誤りごとの誤りにし、順を保つ。文は出どころと行番号を名指す。
impl From<InventoryError> for Vec<RunError> {
    fn from(error: InventoryError) -> Self {
        let run_error = |problem: InventoryProblem| {
            let code = match &problem {
                InventoryProblem::Command { .. } => CommonCode::Io,
                InventoryProblem::Read { error, .. } => code_of_io(error.kind()),
                InventoryProblem::NotUtf8 { .. }
                | InventoryProblem::Columns { .. }
                | InventoryProblem::EmptyResource { .. }
                | InventoryProblem::EmptyKind { .. }
                | InventoryProblem::KindMismatch { .. } => CommonCode::Input,
            };
            RunError {
                code,
                message: problem.to_string(),
                detail: Vec::new(),
            }
        };
        error.problems.into_iter().map(run_error).collect()
    }
}

/// 読み飛ばしを、ファイルごとの `E_INPUT` の誤りにする。文はファイルの絶対パスと読み飛ばしの理由を持つ。
impl From<UnreadableError> for Vec<RunError> {
    fn from(error: UnreadableError) -> Self {
        error
            .skipped
            .into_iter()
            .map(|skip| RunError {
                code: CommonCode::Input,
                message: format!("cannot read {}: {}", skip.path.display(), skip.reason),
                detail: vec![("path".to_string(), skip.path.display().to_string())],
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use usage_rs::{Arg, InvalidValue};

    use super::*;
    use crate::command::CommandError;
    use crate::contract::freshness::StampError;
    use crate::inventory::Source;
    use crate::sara::{GraphError, PatchError, SaraKind, Skipped};
    use crate::test_design::TestDesignReadError;
    use crate::verify::{Unrecordable, UnrecordableReason};

    #[test]
    fn argument_errors_name_the_argument_the_library_names() {
        static OPTIONS: Arg<'static> = Arg {
            name: "options",
            ..Arg::VAR
        };
        let named = [
            (ArgError::ArgRequiresDoubleDash { arg: &OPTIONS }, "options"),
            (ArgError::MissingRequired { name: "location" }, "location"),
            (ArgError::DuplicateFlag { name: "check" }, "check"),
            (
                ArgError::InvalidChoice {
                    name: "color",
                    choices: &["auto", "never"],
                },
                "color",
            ),
            (
                ArgError::VarTooFew {
                    name: "paths",
                    min: 2,
                    got: 1,
                },
                "paths",
            ),
            (
                ArgError::VarTooMany {
                    name: "by",
                    max: 1,
                    got: 2,
                },
                "by",
            ),
            (
                ArgError::ConflictingFlags {
                    name: "check",
                    other: "force",
                },
                "check",
            ),
            (
                ArgError::InvalidValue(Box::new(InvalidValue {
                    name: "by",
                    value: "x".to_string(),
                    reason: "y".to_string(),
                })),
                "by",
            ),
        ];

        for (error, argument) in &named {
            let got = run_error_of(error, "error: first line\n  second line\n");

            assert_eq!(got.code, CommonCode::Input, "{error:?}");
            assert_eq!(got.message, "first line", "{error:?}");
            assert_eq!(
                got.detail,
                vec![("argument".to_string(), argument.to_string())],
                "{error:?}"
            );
        }
    }

    #[test]
    fn argument_error_that_names_no_argument_has_no_detail() {
        let got = run_error_of(&ArgError::TooDeep, "error: first line\n");

        assert_eq!(got.message, "first line");
        assert!(got.detail.is_empty());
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
    fn index_errors_map_skips_per_file_and_io_by_kind() {
        let skipped = Vec::<RunError>::from(IndexError::Unreadable(UnreadableError {
            skipped: vec![Skipped {
                path: PathBuf::from("/work/docs/a.md"),
                reason: "x".to_string(),
            }],
        }));
        let write = Vec::<RunError>::from(IndexError::Write {
            path: PathBuf::from("/work/docs/index.md"),
            source: io::Error::from(io::ErrorKind::PermissionDenied),
        });
        let config = Vec::<RunError>::from(IndexError::Generate(GenerateError::Config(
            ConfigError::NotFound {
                path: PathBuf::from("/work/mitodoke.yaml"),
            },
        )));

        assert_eq!(skipped.len(), 1);
        assert_eq!(skipped[0].code, CommonCode::Input);
        assert_eq!(write.len(), 1);
        assert_eq!(write[0].code, CommonCode::Permission);
        assert!(
            write[0]
                .message
                .starts_with("cannot write /work/docs/index.md: "),
            "{write:?}"
        );
        assert_eq!(config[0].code, CommonCode::NotFound);
    }

    #[test]
    fn new_errors_map_rejections_to_precondition_and_io_by_kind() {
        use crate::new::RejectionError;
        use crate::sara::TemplateInstalledError;

        let codes = |error: NewError| -> Vec<CommonCode> {
            Vec::<RunError>::from(error)
                .iter()
                .map(|e| e.code)
                .collect()
        };
        let write = |kind: io::ErrorKind| NewError::Write {
            path: PathBuf::from("/work/docs/a.md"),
            source: io::Error::from(kind),
        };

        assert_eq!(
            codes(NewError::Rejected(RejectionError::IndexSlug)),
            [CommonCode::Precondition]
        );
        assert_eq!(
            codes(NewError::Template(TemplateInstalledError {
                type_id: "design".to_string()
            })),
            [CommonCode::Internal]
        );
        assert_eq!(
            codes(write(io::ErrorKind::PermissionDenied)),
            [CommonCode::Permission]
        );
        assert_eq!(codes(write(io::ErrorKind::StorageFull)), [CommonCode::Io]);
    }

    #[test]
    fn each_skipped_file_maps_to_input_naming_path_and_reason() {
        let skip = |name: &str, reason: &str| Skipped {
            path: PathBuf::from(format!("/work/docs/{name}")),
            reason: reason.to_string(),
        };
        let errors = Vec::<RunError>::from(UnreadableError {
            skipped: vec![
                skip("a.md", "Invalid YAML in a.md: x"),
                skip("b.md", "Invalid frontmatter in b.md: y"),
            ],
        });

        let shown: Vec<_> = errors
            .iter()
            .map(|e| (e.code, e.message.as_str(), e.detail.clone()))
            .collect();
        let detail = |name: &str| vec![("path".to_string(), format!("/work/docs/{name}"))];
        assert_eq!(
            shown,
            [
                (
                    CommonCode::Input,
                    "cannot read /work/docs/a.md: Invalid YAML in a.md: x",
                    detail("a.md")
                ),
                (
                    CommonCode::Input,
                    "cannot read /work/docs/b.md: Invalid frontmatter in b.md: y",
                    detail("b.md")
                ),
            ]
        );
    }

    #[test]
    fn human_id_failures_map_to_io_and_rejections_to_precondition() {
        use crate::command::Ended;
        use crate::human_id::OutputError;

        let failed = RunError::from(HumanIdError::Failed {
            command: "gh".to_string(),
            ended: Ended::Code(1),
        });
        let run = RunError::from(HumanIdError::Run {
            command: "gh".to_string(),
            source: io::Error::from(io::ErrorKind::NotFound),
        });
        let output = RunError::from(HumanIdError::Output(OutputError::Empty));
        let missing = RunError::from(HumanIdError::NotConfigured);

        assert_eq!(failed.code, CommonCode::Io);
        assert_eq!(
            failed.message,
            "the human ID command `gh` exited with status 1"
        );
        assert_eq!(run.code, CommonCode::Io);
        assert_eq!(output.code, CommonCode::Precondition);
        assert_eq!(missing.code, CommonCode::Precondition);
    }

    #[test]
    fn each_violation_maps_to_input_naming_contract_ids_and_file() {
        let finding = |kind, ids: &[&str], file: Option<&str>| Finding {
            kind,
            message: "reason".to_string(),
            ids: ids.iter().map(ToString::to_string).collect(),
            file: file.map(PathBuf::from),
        };
        let findings = vec![
            finding(
                SaraKind::BrokenReference,
                &["TC-1", "RISK-9"],
                Some("/work/tc.md"),
            ),
            finding(SaraKind::DuplicateIdentifier, &["REQ-1"], None),
            finding(SaraKind::InvalidMetadata, &[], Some("/work/sol.md")),
            finding(SaraKind::InvalidMetadata, &[], None),
        ];

        let errors = Vec::<RunError>::from(GapError::from(ViolationError { findings }));

        assert!(errors.iter().all(|e| e.code == CommonCode::Input));
        let messages: Vec<_> = errors.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "broken_reference: TC-1 RISK-9 (/work/tc.md): reason",
                "duplicate_identifier: REQ-1: reason",
                "invalid_metadata: (/work/sol.md): reason",
                "invalid_metadata: reason",
            ]
        );
        let detail = |contract: &str, path: Option<&str>| {
            let mut detail = vec![("contract".to_string(), contract.to_string())];
            detail.extend(path.map(|p| ("path".to_string(), p.to_string())));
            detail
        };
        let details: Vec<_> = errors.into_iter().map(|e| e.detail).collect();
        assert_eq!(
            details,
            [
                detail("broken_reference", Some("/work/tc.md")),
                detail("duplicate_identifier", None),
                detail("invalid_metadata", Some("/work/sol.md")),
                detail("invalid_metadata", None),
            ]
        );
    }

    #[test]
    fn gap_errors_map_like_the_nested_errors() {
        let config = Vec::from(GapError::from(GenerateError::Config(
            ConfigError::NotFound {
                path: PathBuf::from("/work/mitodoke.yaml"),
            },
        )));
        let load = Vec::from(GapError::from(LoadError::Model(ModelError::Invalid {
            message: "x".to_string(),
        })));
        let skipped = ["/work/a.md", "/work/b.md"].map(|path| Skipped {
            path: PathBuf::from(path),
            reason: "x".to_string(),
        });
        let unreadable: Vec<RunError> = GapError::from(UnreadableError {
            skipped: skipped.to_vec(),
        })
        .into();

        let codes = |errors: &[RunError]| errors.iter().map(|e| e.code).collect::<Vec<_>>();
        assert_eq!(codes(&config), [CommonCode::NotFound]);
        assert_eq!(codes(&load), [CommonCode::Input]);
        assert_eq!(codes(&unreadable), [CommonCode::Input; 2]);
        assert_eq!(unreadable[1].message, "cannot read /work/b.md: x");
    }

    #[test]
    fn base_revision_errors_of_fresh_map_by_cause() {
        use crate::contract::freshness::StampError;
        use crate::frontmatter::FrontmatterError;

        let path = PathBuf::from("docs/a.md");
        let revision = "main".to_string();
        let git = |error: GitError| FreshError::from(error);
        let update = |error: GeneratedUpdateError| FreshError::from(error);
        let read = |kind: io::ErrorKind| {
            update(GeneratedUpdateError::Read {
                path: path.clone(),
                source: kind.into(),
            })
        };
        let ids = GeneratedUpdateError::DuplicateId {
            id: "TC-1".to_string(),
            paths: vec![path.clone(), PathBuf::from("docs/b.md")],
        };
        let design = GeneratedUpdateError::Design {
            path: path.clone(),
            message: "x".to_string(),
        };
        let document = GeneratedUpdateError::Document {
            path: path.clone(),
            source: FrontmatterError::NotMapping,
        };
        let generated_at = GeneratedUpdateError::GeneratedAt {
            path: path.clone(),
            source: StampError::Shape {
                message: "has no generated".to_string(),
            },
        };
        for (error, code, cause) in [
            (
                git(GitError::UnknownRevision {
                    revision: revision.clone(),
                }),
                CommonCode::NotFound,
                "`main`",
            ),
            (
                git(GitError::NoMergeBase { revision }),
                CommonCode::NotFound,
                "`main`",
            ),
            (
                git(GitError::Run {
                    source: io::ErrorKind::NotFound.into(),
                }),
                CommonCode::Io,
                "git",
            ),
            (
                git(GitError::Failed {
                    command: "diff",
                    message: "x".to_string(),
                }),
                CommonCode::Io,
                "git diff",
            ),
            (update(ids), CommonCode::Input, "docs/a.md, docs/b.md"),
            (update(design), CommonCode::Input, "docs/a.md"),
            (
                update(GeneratedUpdateError::NotUtf8 { path: path.clone() }),
                CommonCode::Input,
                "docs/a.md",
            ),
            (update(document), CommonCode::Input, "docs/a.md"),
            (update(generated_at), CommonCode::Input, "docs/a.md"),
            (
                read(io::ErrorKind::PermissionDenied),
                CommonCode::Permission,
                "docs/a.md",
            ),
            (
                read(io::ErrorKind::IsADirectory),
                CommonCode::Io,
                "docs/a.md",
            ),
        ] {
            let message = error.to_string();
            let result = Err::<(), _>(error);
            assert!(fresh_read_config(&result), "{message}");

            let errors = result.map_err(Vec::<RunError>::from).unwrap_err();

            assert_eq!(errors.len(), 1, "{message}");
            assert_eq!(errors[0].code, code, "{message}");
            assert_eq!(errors[0].message, message);
            assert!(message.contains(cause), "{message}");
            assert!(errors[0].detail.is_empty(), "{message}");
        }
    }

    #[test]
    fn each_unreadable_working_tree_json_maps_to_input_naming_its_path() {
        let designs = ["/work/b.test-design.json", "/work/a.test-design.json"];
        let error = FreshError::from(UnreadableDesignsError {
            designs: designs
                .map(|path| UnreadableDesign {
                    path: PathBuf::from(path),
                    message: "x".to_string(),
                })
                .to_vec(),
        });

        let errors = Vec::<RunError>::from(error);

        let expected = designs.map(|path| RunError {
            code: CommonCode::Input,
            message: format!("{path} is not JSON: x"),
            detail: vec![("path".to_string(), path.to_string())],
        });
        assert_eq!(errors, expected);
    }

    #[test]
    fn fresh_errors_map_like_the_nested_errors() {
        use crate::contract::freshness::StampError;
        use crate::time::TimestampError;

        let config = FreshError::from(GenerateError::Config(ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        }));
        let load = FreshError::from(LoadError::Model(ModelError::Invalid {
            message: "x".to_string(),
        }));
        let skipped = ["/work/a.md", "/work/b.md"].map(|path| Skipped {
            path: PathBuf::from(path),
            reason: "x".to_string(),
        });
        let unreadable = FreshError::from(UnreadableError {
            skipped: skipped.to_vec(),
        });
        let findings = vec![Finding {
            kind: SaraKind::OrphanItem,
            message: "x".to_string(),
            ids: vec!["REQ-1".to_string()],
            file: None,
        }];
        let violation = FreshError::from(ViolationError { findings });
        let stamp = |id: &str, source| UnreadableStamp {
            id: id.to_string(),
            path: PathBuf::from(format!("/work/{id}.md")),
            source,
        };
        let shape = StampError::Shape {
            message: "has no generated".to_string(),
        };
        let timestamp = StampError::Timestamp {
            key: "stale_after".to_string(),
            source: TimestampError::OutOfRange,
        };
        let stamps = FreshError::from(UnreadableStampsError {
            stamps: vec![stamp("REQ-1", shape), stamp("REQ-2", timestamp)],
        });

        for (error, read_config, code, messages) in [
            (
                config,
                false,
                CommonCode::NotFound,
                &["config file not found: /work/mitodoke.yaml"][..],
            ),
            (load, true, CommonCode::Input, &["x"]),
            (
                unreadable,
                true,
                CommonCode::Input,
                &["cannot read /work/a.md: x", "cannot read /work/b.md: x"],
            ),
            (
                violation,
                true,
                CommonCode::Input,
                &["orphan_item: REQ-1: x"],
            ),
            (
                stamps,
                true,
                CommonCode::Input,
                &[
                    "REQ-1 (/work/REQ-1.md): has no generated",
                    "REQ-2 (/work/REQ-2.md): has a stale_after that is not an existing date and time",
                ],
            ),
        ] {
            let paths = matches!(error, FreshError::Stamps(_));
            let result: Result<(), FreshError> = Err(error);
            assert_eq!(fresh_read_config(&result), read_config, "{result:?}");
            let errors = result.map_err(Vec::<RunError>::from).unwrap_err();
            let got: Vec<_> = errors.iter().map(|e| e.message.as_str()).collect();
            assert_eq!(got, messages);
            assert!(errors.iter().all(|e| e.code == code), "{errors:?}");
            if paths {
                let detail = |path: &str| vec![("path".to_string(), path.to_string())];
                assert_eq!(errors[0].detail, detail("/work/REQ-1.md"));
                assert_eq!(errors[1].detail, detail("/work/REQ-2.md"));
            }
        }
    }

    #[test]
    fn check_errors_map_like_the_nested_errors() {
        let config = Vec::from(CheckError::from(GenerateError::Config(
            ConfigError::NotFound {
                path: PathBuf::from("/work/mitodoke.yaml"),
            },
        )));
        let load = Vec::from(CheckError::from(LoadError::Model(ModelError::Invalid {
            message: "x".to_string(),
        })));
        let index: Vec<RunError> = CheckError::from(IndexError::Read {
            path: PathBuf::from("/work/docs/index.md"),
            source: io::Error::from(io::ErrorKind::PermissionDenied),
        })
        .into();
        let design: Vec<RunError> = CheckError::from(TestDesignReadError {
            path: PathBuf::from("/work/docs/test/a/x.test-design.json"),
            source: io::Error::from(io::ErrorKind::PermissionDenied),
        })
        .into();

        let git = CheckError::from(GitError::UnknownRevision {
            revision: "main".to_string(),
        });
        let update = CheckError::from(GeneratedUpdateError::NotUtf8 {
            path: PathBuf::from("docs/a.md"),
        });

        let codes = |errors: &[RunError]| errors.iter().map(|e| e.code).collect::<Vec<_>>();
        for (error, code, cause) in [
            (git, CommonCode::NotFound, "`main`"),
            (update, CommonCode::Input, "docs/a.md"),
        ] {
            let result = Err::<(), _>(error);
            assert!(check_read_config(&result), "{result:?}");
            let errors = result.map_err(Vec::<RunError>::from).unwrap_err();
            assert_eq!(codes(&errors), [code]);
            assert!(errors[0].message.contains(cause), "{errors:?}");
        }
        assert_eq!(codes(&config), [CommonCode::NotFound]);
        assert_eq!(codes(&load), [CommonCode::Input]);
        assert_eq!(codes(&index), [CommonCode::Permission]);
        let start = "cannot read /work/docs/index.md: ";
        assert!(index[0].message.starts_with(start), "{index:?}");
        assert_eq!(codes(&design), [CommonCode::Permission]);
        let start = "cannot read /work/docs/test/a/x.test-design.json: ";
        assert!(design[0].message.starts_with(start), "{design:?}");
    }

    #[test]
    fn each_inventory_problem_maps_to_the_code_of_its_cause_in_order() {
        use crate::command::Ended;

        let list = |index| Source::File {
            index,
            path: PathBuf::from(format!("/work/{index}.tsv")),
        };
        let read = |index, kind| InventoryProblem::Read {
            source_at: list(index),
            error: io::Error::from(kind),
        };
        let problems = vec![
            InventoryProblem::Command {
                source_at: Source::Command {
                    index: 0,
                    command: "sh".to_string(),
                },
                error: CommandError::Failed {
                    command: "sh".to_string(),
                    ended: Ended::Code(1),
                },
            },
            read(0, io::ErrorKind::NotFound),
            read(1, io::ErrorKind::PermissionDenied),
            InventoryProblem::Columns {
                source_at: list(2),
                line: 3,
                count: 2,
            },
        ];
        let messages: Vec<_> = problems.iter().map(ToString::to_string).collect();

        let errors = Vec::<RunError>::from(CheckError::from(InventoryError { problems }));

        let codes: Vec<_> = errors.iter().map(|e| e.code).collect();
        assert_eq!(
            codes,
            [
                CommonCode::Io,
                CommonCode::NotFound,
                CommonCode::Permission,
                CommonCode::Input,
            ]
        );
        assert_eq!(
            messages[3],
            "test_asset_files[2] (/work/2.tsv) line 3: has 2 columns, not 3"
        );
        let shown: Vec<_> = errors.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(shown, messages);
        assert!(errors.iter().all(|e| e.detail.is_empty()), "{errors:?}");
        let error = InventoryError { problems: vec![] };
        assert!(check_read_config(&Err::<(), _>(error.into())));
    }

    #[test]
    fn matrix_errors_map_like_the_nested_errors() {
        let not_found = ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        };
        let config = MatrixError::from(GenerateError::Config(not_found));
        let load = MatrixError::from(LoadError::Model(ModelError::Invalid {
            message: "x".to_string(),
        }));
        let skipped = ["/work/a.md", "/work/b.md"].map(|path| Skipped {
            path: PathBuf::from(path),
            reason: "x".to_string(),
        });
        let unreadable = MatrixError::from(UnreadableError {
            skipped: skipped.to_vec(),
        });
        let inventory = MatrixError::from(InventoryError {
            problems: vec![InventoryProblem::NotUtf8 {
                source_at: Source::File {
                    index: 0,
                    path: PathBuf::from("/work/a.tsv"),
                },
            }],
        });

        for (error, read_config, codes) in [
            (Err(config), false, &[CommonCode::NotFound][..]),
            (Err(load), true, &[CommonCode::Input]),
            (Err(unreadable), true, &[CommonCode::Input; 2]),
            (Err(inventory), true, &[CommonCode::Input]),
        ] {
            let result: Result<(), MatrixError> = error;
            assert_eq!(matrix_read_config(&result), read_config, "{result:?}");
            let errors = result.map_err(Vec::<RunError>::from).unwrap_err();
            let got: Vec<_> = errors.iter().map(|e| e.code).collect();
            assert_eq!(got, codes, "{errors:?}");
        }
    }

    #[test]
    fn each_duplicated_asset_maps_to_input_naming_every_source() {
        let asset = |resource: &str, sources: Vec<Source>| DuplicateAsset {
            resource: resource.to_string(),
            sources,
        };
        let command = Source::Command {
            index: 0,
            command: "sh".to_string(),
        };
        let list = |index| Source::File {
            index,
            path: PathBuf::from(format!("/work/{index}.tsv")),
        };
        let assets = vec![
            asset("src/a.rs", vec![command, list(0)]),
            asset("src/b.rs", vec![list(0), list(1)]),
        ];

        let error = MatrixError::from(DuplicateAssetError { assets });
        let result: Result<(), MatrixError> = Err(error);
        assert!(matrix_read_config(&result));
        let errors = result.map_err(Vec::<RunError>::from).unwrap_err();

        let shown: Vec<_> = errors
            .iter()
            .map(|e| (e.code, e.message.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (
                    CommonCode::Input,
                    "`src/a.rs` is listed by test_asset_commands[0] (`sh`), test_asset_files[0] (/work/0.tsv)"
                ),
                (
                    CommonCode::Input,
                    "`src/b.rs` is listed by test_asset_files[0] (/work/0.tsv), test_asset_files[1] (/work/1.tsv)"
                ),
            ]
        );
        assert!(errors.iter().all(|e| e.detail.is_empty()), "{errors:?}");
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

    #[test]
    fn generate_errors_map_like_config_errors_and_custom_to_input() {
        let nested = RunError::from(GenerateError::Config(ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        }));
        let custom = RunError::from(GenerateError::Custom {
            path: PathBuf::from("/work/mitodoke.yaml"),
            message: "type 'spec' references unknown parent type 'x'".to_string(),
        });

        assert_eq!(nested.code, CommonCode::NotFound);
        assert_eq!(custom.code, CommonCode::Input);
        assert_eq!(
            custom.message,
            "invalid config file /work/mitodoke.yaml: custom: type 'spec' references unknown parent type 'x'"
        );
    }

    #[test]
    fn generated_file_errors_map_by_io_error_kind_and_name_the_file() {
        for (kind, code) in [
            (io::ErrorKind::PermissionDenied, CommonCode::Permission),
            (io::ErrorKind::IsADirectory, CommonCode::Io),
        ] {
            for error in [
                ModelCommandError::Read {
                    path: PathBuf::from("/work/model.yaml"),
                    source: io::Error::from(kind),
                },
                ModelCommandError::Write {
                    path: PathBuf::from("/work/model.yaml"),
                    source: io::Error::from(kind),
                },
            ] {
                let error = RunError::from(error);

                assert_eq!(error.code, code, "{kind:?}");
                assert!(error.message.contains("/work/model.yaml"), "{error:?}");
            }
        }
    }

    #[test]
    fn existing_init_target_maps_to_precondition_and_write_failure_by_kind() {
        let exists = RunError::from(TemplateError::Exists {
            path: PathBuf::from("/work/mitodoke.yaml"),
        });

        assert_eq!(exists.code, CommonCode::Precondition);
        assert_eq!(
            exists.message,
            "/work/mitodoke.yaml already exists; init does not overwrite it"
        );
        assert!(exists.detail.is_empty());
        for (kind, code) in [
            (io::ErrorKind::NotFound, CommonCode::NotFound),
            (io::ErrorKind::PermissionDenied, CommonCode::Permission),
            (io::ErrorKind::StorageFull, CommonCode::Io),
        ] {
            let write = RunError::from(TemplateError::Write {
                path: PathBuf::from("/work/no/mitodoke.yaml"),
                source: io::Error::from(kind),
            });

            assert_eq!(write.code, code, "{kind:?}");
            assert!(
                write
                    .message
                    .starts_with("cannot write /work/no/mitodoke.yaml: "),
                "{write:?}"
            );
            assert!(write.detail.is_empty());
        }
    }

    #[test]
    fn verify_errors_map_nested_errors_and_own_refusals() {
        let path = || PathBuf::from("/work/docs/a.md");
        let denied = || io::Error::from(io::ErrorKind::PermissionDenied);
        let git = || GitError::Failed {
            command: "commit",
            message: "x".to_string(),
        };
        let config = GenerateError::Config(ConfigError::NotFound { path: path() });
        let skipped = vec![Skipped {
            path: path(),
            reason: "x".to_string(),
        }];
        let stamp = UnreadableStamp {
            id: "REQ-1".to_string(),
            path: path(),
            source: StampError::Shape {
                message: "has no generated".to_string(),
            },
        };
        for (error, code, read_config) in [
            (VerifyError::NotTerminal, "E_PRECONDITION", false),
            (config.into(), "E_NOTFOUND", false),
            (HumanIdError::NotConfigured.into(), "E_PRECONDITION", true),
            (UnreadableError { skipped }.into(), "E_INPUT", true),
            (
                UnreadableStampsError {
                    stamps: vec![stamp],
                }
                .into(),
                "E_INPUT",
                true,
            ),
            (git().into(), "E_IO", true),
            (VerifyError::EditorNotConfigured, "E_PRECONDITION", true),
            (
                VerifyError::Changed { path: path() },
                "E_PRECONDITION",
                true,
            ),
            (
                VerifyError::Comment {
                    path: path(),
                    source: denied(),
                },
                "E_PERMISSION",
                true,
            ),
            (
                VerifyError::CommentNotUtf8 { path: path() },
                "E_INPUT",
                true,
            ),
            (VerifyError::Questions { source: denied() }, "E_IO", true),
            (
                DialogueError::Signal { source: denied() }.into(),
                "E_IO",
                true,
            ),
            (
                DialogueError::Read { source: denied() }.into(),
                "E_IO",
                true,
            ),
            (
                DialogueError::Write { source: denied() }.into(),
                "E_IO",
                true,
            ),
            (
                DialogueError::Comment { source: denied() }.into(),
                "E_IO",
                true,
            ),
            (
                DialogueError::Command(CommandError::Run {
                    command: "x".to_string(),
                    source: denied(),
                })
                .into(),
                "E_IO",
                true,
            ),
            (
                GitError::Interrupted { command: "commit" }.into(),
                "E_IO",
                true,
            ),
            (
                VerifyError::Read {
                    path: path(),
                    source: denied(),
                },
                "E_PERMISSION",
                true,
            ),
            (
                VerifyError::Write {
                    path: path(),
                    source: denied(),
                },
                "E_PERMISSION",
                true,
            ),
            (
                VerifyError::Commit {
                    path: path(),
                    source: git(),
                },
                "E_IO",
                true,
            ),
            (
                VerifyError::Restore {
                    path: path(),
                    cause: "x".to_string(),
                    source: denied(),
                },
                "E_PERMISSION",
                true,
            ),
        ] {
            let message = error.to_string();
            let result = Err::<(), _>(error);
            assert_eq!(verify_read_config(&result), read_config, "{message}");

            let errors = result.map_err(Vec::<RunError>::from).unwrap_err();

            assert_eq!(errors.len(), 1, "{message}");
            assert_eq!(errors[0].code.as_str(), code, "{message}");
        }
    }

    #[test]
    fn dialogue_errors_keep_their_order() {
        let paths = vec![PathBuf::from("a.md"), PathBuf::from("b.md")];
        let error = InteractError {
            errors: vec![
                UncommittedError { paths }.into(),
                VerifyError::Commit {
                    path: PathBuf::from("/work/c.md"),
                    source: GitError::Interrupted { command: "commit" },
                },
            ],
        };

        let errors = Vec::<RunError>::from(error);

        let errors: Vec<_> = errors
            .iter()
            .map(|e| (e.code.as_str(), e.message.as_str()))
            .collect();
        assert_eq!(
            errors,
            [
                ("E_PRECONDITION", "a.md has uncommitted changes"),
                ("E_PRECONDITION", "b.md has uncommitted changes"),
                (
                    "E_IO",
                    "cannot commit /work/c.md: git commit was interrupted"
                ),
            ]
        );
    }

    #[test]
    fn verify_refusals_of_several_files_and_items_map_to_one_error_each() {
        let paths = vec![PathBuf::from("docs/a.md"), PathBuf::from("docs/b.md")];
        let unrecordable = |id: &str| Unrecordable {
            id: id.to_string(),
            path: PathBuf::from("/work/docs/a.md"),
            reason: UnrecordableReason::Patch(PatchError {
                message: "x".to_string(),
            }),
        };
        let items = vec![unrecordable("REQ-2"), unrecordable("REQ-1")];
        for (error, messages) in [
            (
                VerifyError::from(UncommittedError { paths }),
                [
                    "docs/a.md has uncommitted changes",
                    "docs/b.md has uncommitted changes",
                ],
            ),
            (
                UnrecordableError { items }.into(),
                ["REQ-2 (/work/docs/a.md): x", "REQ-1 (/work/docs/a.md): x"],
            ),
        ] {
            let errors = Vec::<RunError>::from(error);

            assert_eq!(errors.len(), 2);
            for (error, message) in errors.iter().zip(messages) {
                assert_eq!(error.code, CommonCode::Precondition);
                assert_eq!(error.message, message);
                assert!(error.detail.is_empty());
            }
        }
    }
}
