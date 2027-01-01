//! git のモジュール。基準のリビジョンと HEAD の merge-base のファイルの内容と、作業ツリーとの差分に出たパスを
//! 読み、渡されたファイルの未コミットの変更を調べ、ファイル 1 つをコミットする。
//! ファイルの列を受ける関数が git を呼ぶ回数は、ファイルの数に依らない。

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;

use crate::command::Ended;

/// 端末の割り込みのシグナルの番号と、割り込みを受けた子が返す exit code。
const SIGINT: i32 = 2;
const INTERRUPTED: i32 = 130;

/// 基準の側のファイル。パスは、読んだときの作業ディレクトリからの相対パスである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Base {
    /// 選んだファイルの内容。
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    /// 作業ツリーとの差分に出たパスから、中身が同じファイルを除いたもの。git が追跡していないファイルは含まない。
    pub changed: BTreeSet<PathBuf>,
}

/// 基準のリビジョンを決められないか、git が失敗した。
#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("cannot resolve the base revision `{revision}` to a commit")]
    UnknownRevision { revision: String },
    #[error("the base revision `{revision}` has no merge base with HEAD")]
    NoMergeBase { revision: String },
    /// git を起動できないか、パイプの読み書きに失敗した。
    #[error("cannot run git: {source}")]
    Run {
        #[source]
        source: io::Error,
    },
    /// git が exit code 130 か SIGINT で終わった。コミットだけが返し、コミットが済んだかは `uncommitted` で確かめる。
    #[error("git {command} was interrupted")]
    Interrupted { command: &'static str },
    /// ほかの終わり方と、読めない出力。`command` は git のサブコマンドの名前である。
    #[error("git {command} failed: {message}")]
    Failed {
        command: &'static str,
        message: String,
    },
}

/// 基準のリビジョンと HEAD の merge-base のコミットの ID を返す。
pub fn merge_base(working_dir: &Path, revision: &str) -> Result<String, GitError> {
    merge_base_with(|| git(working_dir), revision)
}

/// コミットにある通常のファイルのうち、名前が接尾辞のどれかで終わるものの内容と、作業ツリーとの差分のパスを読む。
/// 作業ディレクトリの下のファイルだけを見る。
pub fn read_base(working_dir: &Path, commit: &str, suffixes: &[&str]) -> Result<Base, GitError> {
    read_base_with(|| git(working_dir), working_dir, commit, suffixes)
}

/// 渡されたファイルのうち、未コミットの変更のあるものを返す。追跡していないファイルと ignore されたファイルも数える。
/// `files` は作業ディレクトリからの相対パスで渡す。返すパスは git リポジトリの根からの相対パスで、パスの順に並ぶ。
pub fn uncommitted(working_dir: &Path, files: &[PathBuf]) -> Result<Vec<PathBuf>, GitError> {
    uncommitted_with(git(working_dir), files)
}

/// ファイル 1 つの変更だけをコミットする。ほかのファイルのステージ済みの変更は含めずに残す。
/// hook と署名は利用者の設定のままにし、標準エラーは引き継ぐ。
pub fn commit(working_dir: &Path, file: &Path, message: &str) -> Result<(), GitError> {
    commit_with(git(working_dir), file, message)
}

fn git(working_dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(working_dir);
    command
}

fn merge_base_with(git: impl Fn() -> Command, revision: &str) -> Result<String, GitError> {
    let unknown = || GitError::UnknownRevision {
        revision: revision.to_string(),
    };
    let commit = format!("{revision}^{{commit}}");
    let args = [
        "rev-parse",
        "--verify",
        "--quiet",
        "--end-of-options",
        &commit,
    ];
    let output = run(git(), &args, "")?;
    let commit = match output.status.code() {
        Some(0) => commit_id(&output.stdout).ok_or_else(unknown)?,
        Some(1) => return Err(unknown()),
        Some(128) if output.stderr.is_empty() => return Err(unknown()),
        _ => return Err(failed("rev-parse", &output)),
    };
    let output = run(git(), &["merge-base", &commit, "HEAD"], "")?;
    match output.status.code() {
        Some(0) => commit_id(&output.stdout).ok_or_else(|| unreadable("merge-base")),
        Some(1) => Err(GitError::NoMergeBase {
            revision: revision.to_string(),
        }),
        _ => Err(failed("merge-base", &output)),
    }
}

fn read_base_with(
    git: impl Fn() -> Command,
    working_dir: &Path,
    commit: &str,
    suffixes: &[&str],
) -> Result<Base, GitError> {
    let tree = succeeded("ls-tree", run(git(), &["ls-tree", "-r", "-z", commit], "")?)?;
    let mut selected = Vec::new();
    for entry in entries(&tree) {
        let (mode, object, path) = tree_entry(entry).ok_or_else(|| unreadable("ls-tree"))?;
        let named = suffixes.iter().any(|s| path.ends_with(s.as_bytes()));
        if named && matches!(mode, "100644" | "100755") {
            selected.push((path_of(path), object));
        }
    }
    let args = [
        "--no-optional-locks",
        // 更新時刻だけが変わったファイルがあっても、git に index を書き直させない。
        "-c",
        "diff.autoRefreshIndex=false",
        "diff",
        "--no-ext-diff",
        "--name-only",
        "--no-renames",
        "--relative",
        "-z",
        commit,
        "--",
    ];
    let diff = succeeded("diff", run(git(), &args, "")?)?;
    let objects: String = selected.iter().map(|(_, id)| format!("{id}\n")).collect();
    let contents = succeeded("cat-file", run(git(), &["cat-file", "--batch"], &objects)?)?;
    let mut rest = contents.as_slice();
    let mut files = BTreeMap::new();
    for (path, object) in selected {
        let (content, after) = blob(object, rest).map_err(|message| GitError::Failed {
            command: "cat-file",
            message,
        })?;
        files.insert(path, content.to_vec());
        rest = after;
    }
    // 更新時刻かモードだけが変わったファイルは、中身が同じなので除く。作業ツリーの側を読めなければ残す。
    let same_content = |path: &PathBuf| {
        let content = files.get(path);
        content.is_some_and(|base| fs::read(working_dir.join(path)).is_ok_and(|now| now == *base))
    };
    let changed = entries(&diff)
        .map(path_of)
        .filter(|path| !same_content(path))
        .collect();
    Ok(Base { files, changed })
}

fn uncommitted_with(mut git: Command, files: &[PathBuf]) -> Result<Vec<PathBuf>, GitError> {
    git.args([
        "--no-optional-locks",
        "--literal-pathspecs",
        "status",
        "--porcelain=v1",
        "-z",
        "--ignored",
        "--untracked-files=all",
        "--no-renames",
        "--",
    ]);
    git.args(files);
    let status = succeeded("status", run(git, &[], "")?)?;
    // 要素は、2 文字の状態と空白のあとにパスが続く。index からだけ消したファイルは 2 つの要素に出る。
    let paths = entries(&status).map(|entry| entry.get(3..).map(path_of));
    let paths: Option<BTreeSet<PathBuf>> = paths.collect();
    let paths = paths.ok_or_else(|| unreadable("status"))?;
    Ok(paths.into_iter().collect())
}

fn commit_with(mut git: Command, file: &Path, message: &str) -> Result<(), GitError> {
    let run_error = |source| GitError::Run { source };
    let mut child = git
        .args(["--literal-pathspecs", "commit", "--quiet", "--only"])
        .args(["--cleanup=verbatim", "--file=-", "--"])
        .arg(file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(run_error)?;
    let mut stdin = child.stdin.take().expect("standard input is piped");
    let written = stdin.write_all(message.as_bytes());
    drop(stdin);
    let output = child.wait_with_output().map_err(run_error)?;
    let status = output.status;
    if status.code() == Some(INTERRUPTED) || status.signal() == Some(SIGINT) {
        return Err(GitError::Interrupted { command: "commit" });
    }
    // hook の失敗などで git がメッセージを読まずに終わったときは、書き込みの誤りでなく git の失敗を返す。
    succeeded("commit", output)?;
    written.map_err(run_error)
}

/// git を起動し、標準入力に `input` を書いて、出力と終わり方を受ける。
fn run(mut command: Command, args: &[&str], input: &str) -> Result<Output, GitError> {
    let run_error = |source| GitError::Run { source };
    let mut child = command
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(run_error)?;
    let mut stdin = child.stdin.take().expect("standard input is piped");
    // 書き終える前に出力のパイプが埋まっても止まらないように、別のスレッドで書く。
    let (written, output) = thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output();
        let written = writer.join().expect("writing to git does not panic");
        (written, output)
    });
    let output = output.map_err(run_error)?;
    // git が失敗して読むのをやめたときは、書き込みの誤りでなく git の失敗を返す。
    if output.status.success() {
        written.map_err(run_error)?;
    }
    Ok(output)
}

fn succeeded(command: &'static str, output: Output) -> Result<Vec<u8>, GitError> {
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(failed(command, &output))
    }
}

/// 標準エラーの最初の行を文にする。標準エラーが空なら、終わり方を文にする。
fn failed(command: &'static str, output: &Output) -> GitError {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let message = match stderr.lines().next() {
        Some(line) => line.strip_prefix("fatal: ").unwrap_or(line).to_string(),
        None => {
            let signal = || Ended::Signal(output.status.signal().unwrap_or(-1));
            let ended = output.status.code().map_or_else(signal, Ended::Code);
            ended.to_string()
        }
    };
    GitError::Failed { command, message }
}

fn unreadable(command: &'static str) -> GitError {
    GitError::Failed {
        command,
        message: "unexpected output".to_string(),
    }
}

/// 出力がコミットの ID 1 つだけの行なら返す。
fn commit_id(stdout: &[u8]) -> Option<String> {
    let id = std::str::from_utf8(stdout).ok()?.strip_suffix('\n')?;
    let hex = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then(|| id.to_string())
}

/// NUL で終わる要素の列を分ける。
fn entries(output: &[u8]) -> impl Iterator<Item = &[u8]> {
    output.split(|b| *b == 0).filter(|entry| !entry.is_empty())
}

/// `ls-tree` の要素を、モード・オブジェクトの ID・パスに分ける。
fn tree_entry(entry: &[u8]) -> Option<(&str, &str, &[u8])> {
    let tab = entry.iter().position(|b| *b == b'\t')?;
    let mut fields = std::str::from_utf8(&entry[..tab]).ok()?.split(' ');
    let (mode, _, object) = (fields.next()?, fields.next()?, fields.next()?);
    Some((mode, object, &entry[tab + 1..]))
}

fn path_of(bytes: &[u8]) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(bytes))
}

/// `cat-file --batch` の出力の先頭から、頼んだオブジェクトの内容と、残りの出力を分ける。
fn blob<'a>(object: &str, output: &'a [u8]) -> Result<(&'a [u8], &'a [u8]), String> {
    let end = output.iter().position(|b| *b == b'\n');
    let (header, rest) = output.split_at(end.unwrap_or(output.len()));
    let header = String::from_utf8_lossy(header);
    if header.ends_with(" missing") {
        return Err(header.into_owned());
    }
    let content = || {
        let size = header.strip_prefix(object)?.strip_prefix(" blob ")?;
        let (content, after) = rest.get(1..)?.split_at_checked(size.parse().ok()?)?;
        Some((content, after.strip_prefix(b"\n")?))
    };
    content().ok_or_else(|| "unexpected output".to_string())
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::time::SystemTime;

    use tempfile::TempDir;

    use super::*;

    /// 自分のリポジトリと利用者の設定に依らない git。
    fn isolated(dir: &Path) -> Command {
        let mut command = git(dir);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }
        command
            .env_remove("XDG_CONFIG_HOME")
            .env("HOME", dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
        command
    }

    /// git を実行し、成功を確かめて標準出力の 1 行目を返す。
    fn call(dir: &Path, args: &[&str]) -> String {
        let user = ["-c", "user.name=test", "-c", "user.email=test@example.com"];
        let output = isolated(dir).args(user).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        stdout.lines().next().unwrap_or_default().to_string()
    }

    fn commit(dir: &Path) -> String {
        call(dir, &["add", "-A"]);
        call(dir, &["commit", "-q", "--allow-empty", "-m", "x"]);
        call(dir, &["rev-parse", "HEAD"])
    }

    fn write(dir: &Path, path: &str, content: &str) {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn repository() -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        call(dir.path(), &["init", "-q", "-b", "main"]);
        for (key, value) in [
            ("user.name", "test"),
            ("user.email", "test@example.com"),
            ("maintenance.auto", "false"),
        ] {
            call(dir.path(), &["config", key, value]);
        }
        dir
    }

    fn merge_base_in(dir: &Path, revision: &str) -> Result<String, GitError> {
        merge_base_with(|| isolated(dir), revision)
    }

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn merge_base_is_the_commit_where_the_branches_split() {
        let dir = repository();
        let split = commit(dir.path());
        call(dir.path(), &["checkout", "-q", "-b", "work"]);
        let work = commit(dir.path());
        call(dir.path(), &["checkout", "-q", "main"]);
        write(dir.path(), "a.md", "a");
        let main = commit(dir.path());
        call(dir.path(), &["tag", "-a", "-m", "x", "annotated", "work"]);

        for (revision, expected) in [
            ("work", &split),
            ("annotated", &split),
            (work.as_str(), &split),
            ("HEAD", &main),
        ] {
            assert_eq!(&merge_base_in(dir.path(), revision).unwrap(), expected);
        }
    }

    #[test]
    fn revision_that_names_no_commit_is_unknown() {
        let dir = repository();
        commit(dir.path());
        for revision in [
            "nosuch",
            "HEAD^{tree}",
            "HEAD@{99999}",
            "^HEAD",
            "HEAD..HEAD",
            "--all",
            "",
        ] {
            let error = merge_base_in(dir.path(), revision).unwrap_err();

            assert!(
                matches!(&error, GitError::UnknownRevision { revision: r } if r == revision),
                "{revision}: {error:?}"
            );
            assert_eq!(
                error.to_string(),
                format!("cannot resolve the base revision `{revision}` to a commit")
            );
        }
    }

    #[test]
    fn unrelated_history_has_no_merge_base_and_unborn_branch_fails() {
        let dir = repository();
        commit(dir.path());
        call(dir.path(), &["checkout", "-q", "--orphan", "other"]);

        let unborn = merge_base_in(dir.path(), "main").unwrap_err();
        write(dir.path(), "a.md", "a");
        commit(dir.path());
        let unrelated = merge_base_in(dir.path(), "main").unwrap_err();

        assert!(
            matches!(
                &unborn,
                GitError::Failed {
                    command: "merge-base",
                    ..
                }
            ),
            "{unborn:?}"
        );
        assert!(matches!(unrelated, GitError::NoMergeBase { .. }));
        assert_eq!(
            unrelated.to_string(),
            "the base revision `main` has no merge base with HEAD"
        );
    }

    #[test]
    fn git_that_does_not_start_or_finds_no_repository_is_an_error() {
        let dir = tempfile::tempdir().unwrap();

        let outside = merge_base_in(dir.path(), "HEAD").unwrap_err();
        let missing = merge_base_with(|| Command::new("mitodoke-no-such-git"), "HEAD").unwrap_err();

        assert!(
            outside
                .to_string()
                .starts_with("git rev-parse failed: not a git repository"),
            "{outside}"
        );
        assert!(matches!(missing, GitError::Run { .. }), "{missing:?}");
        assert!(missing.to_string().starts_with("cannot run git: "));
    }

    #[test]
    fn failure_without_message_names_how_git_ended() {
        let dir = tempfile::tempdir().unwrap();
        for (script, ended) in [
            ("exit 3", "exited with status 3"),
            ("kill -KILL $$", "was terminated by signal 9"),
        ] {
            let stopped = || {
                let mut command = Command::new("sh");
                command.current_dir(dir.path()).args(["-c", script]);
                command
            };

            let error = merge_base_with(stopped, "HEAD").unwrap_err();

            assert_eq!(error.to_string(), format!("git rev-parse failed: {ended}"));
        }
    }

    #[test]
    fn base_files_and_changed_paths_are_relative_to_the_working_directory() {
        let dir = repository();
        for name in [
            "same.md",
            "日本 語.md",
            "deleted.md",
            "old.md",
            "x.json",
            "x.txt",
        ] {
            write(dir.path(), &format!("sub/{name}"), name);
        }
        write(dir.path(), "sub/deep/run.md", "run");
        let run = dir.path().join("sub/deep/run.md");
        fs::set_permissions(&run, fs::Permissions::from_mode(0o755)).unwrap();
        write(dir.path(), "outside.md", "outside");
        symlink("same.md", dir.path().join("sub/link.md")).unwrap();
        let base = commit(dir.path());
        write(dir.path(), "sub/日本 語.md", "changed");
        call(dir.path(), &["mv", "sub/old.md", "sub/new.md"]);
        commit(dir.path());
        write(dir.path(), "sub/x.txt", "changed");
        write(dir.path(), "sub/untracked.md", "");
        write(dir.path(), "outside.md", "changed");
        fs::remove_file(dir.path().join("sub/deleted.md")).unwrap();
        let sub = dir.path().join("sub");

        let read = read_base_with(|| isolated(&sub), &sub, &base, &[".md", ".json"]).unwrap();

        let names = [
            "deep/run.md",
            "deleted.md",
            "old.md",
            "same.md",
            "x.json",
            "日本 語.md",
        ];
        assert_eq!(
            read.files.keys().cloned().collect::<Vec<_>>(),
            paths(&names)
        );
        assert_eq!(read.files[Path::new("日本 語.md")], "日本 語.md".as_bytes());
        assert_eq!(read.files[Path::new("deep/run.md")], b"run");
        let changed = ["deleted.md", "new.md", "old.md", "x.txt", "日本 語.md"];
        assert_eq!(
            read.changed.into_iter().collect::<Vec<_>>(),
            paths(&changed)
        );
    }

    #[test]
    fn files_with_the_same_content_are_not_changed_and_the_index_is_not_rewritten() {
        let dir = repository();
        for name in ["time.md", "mode.md", "changed.md"] {
            write(dir.path(), name, name);
        }
        let base = commit(dir.path());
        write(dir.path(), "changed.md", "changed");
        let mode = fs::Permissions::from_mode(0o755);
        fs::set_permissions(dir.path().join("mode.md"), mode).unwrap();
        let time = File::options().write(true).open(dir.path().join("time.md"));
        time.unwrap().set_modified(SystemTime::UNIX_EPOCH).unwrap();
        let index = || fs::read(dir.path().join(".git/index")).unwrap();
        let before = index();

        let read = read_base_with(|| isolated(dir.path()), dir.path(), &base, &[".md"]).unwrap();

        assert_eq!(Vec::from_iter(read.changed), paths(&["changed.md"]));
        assert!(index() == before, "the index was rewritten");
    }

    #[test]
    fn many_files_are_read_without_blocking_and_no_file_is_an_empty_base() {
        let dir = repository();
        // 書く側と読む側のどちらも、パイプの容量（64 KiB）を超える。
        let content = |n: u32| format!("{n}\n{}", "x".repeat(100));
        for n in 0..2000 {
            write(dir.path(), &format!("{n:04}.md"), &content(n));
        }
        let base = commit(dir.path());

        let read = read_base_with(|| isolated(dir.path()), dir.path(), &base, &[".md"]).unwrap();
        let none = read_base_with(|| isolated(dir.path()), dir.path(), &base, &[".json"]).unwrap();

        assert_eq!(read.files.len(), 2000);
        for (n, read) in (0..).zip(read.files.values()) {
            assert_eq!(read, content(n).as_bytes());
        }
        assert_eq!(none, Base::default());
    }

    #[test]
    fn missing_object_and_unknown_commit_are_failures() {
        let dir = repository();
        write(dir.path(), "a.md", "a");
        let base = commit(dir.path());
        let object = call(dir.path(), &["rev-parse", "HEAD:a.md"]);
        let path = format!(".git/objects/{}/{}", &object[..2], &object[2..]);
        fs::remove_file(dir.path().join(path)).unwrap();

        let read =
            |commit: &str| read_base_with(|| isolated(dir.path()), dir.path(), commit, &[".md"]);
        let missing = read(&base).unwrap_err();
        let unknown = read(&"0".repeat(40)).unwrap_err();

        assert_eq!(
            missing.to_string(),
            format!("git cat-file failed: {object} missing")
        );
        assert!(
            matches!(
                unknown,
                GitError::Failed {
                    command: "ls-tree",
                    ..
                }
            ),
            "{unknown:?}"
        );
    }

    fn uncommitted_in(dir: &Path, names: &[&str]) -> Vec<PathBuf> {
        uncommitted_with(isolated(dir), &paths(names)).unwrap()
    }

    #[test]
    fn uncommitted_lists_changed_untracked_and_ignored_files_from_the_root() {
        let dir = repository();
        for name in [
            "same", "changed", "staged", "deleted", "unstaged", "old", "[ab]", "other",
        ] {
            write(dir.path(), &format!("sub/{name}.md"), name);
        }
        write(dir.path(), ".gitignore", "/sub/ignored/\n");
        commit(dir.path());
        // 利用者の設定に依らず、追跡していないファイルを数える。
        call(dir.path(), &["config", "status.showUntrackedFiles", "no"]);
        write(dir.path(), "sub/changed.md", "x");
        write(dir.path(), "sub/staged.md", "x");
        call(dir.path(), &["add", "sub/staged.md"]);
        fs::remove_file(dir.path().join("sub/deleted.md")).unwrap();
        call(dir.path(), &["rm", "-q", "--cached", "sub/unstaged.md"]);
        call(dir.path(), &["mv", "sub/old.md", "sub/new.md"]);
        write(dir.path(), "sub/a.md", "a");
        write(dir.path(), "sub/日本 語/x.md", "x");
        write(dir.path(), "sub/ignored/x.md", "x");
        write(dir.path(), "sub/other.md", "x");
        let sub = dir.path().join("sub");

        for (name, uncommitted) in [
            ("same.md", false),
            ("changed.md", true),
            ("staged.md", true),
            ("deleted.md", true),
            ("unstaged.md", true),
            ("new.md", true),
            // パスは glob として読まない。
            ("[ab].md", false),
            ("日本 語/x.md", true),
            ("ignored/x.md", true),
        ] {
            let expected = uncommitted.then(|| Path::new("sub").join(name));
            assert_eq!(uncommitted_in(&sub, &[name]), Vec::from_iter(expected));
        }
        let several = uncommitted_in(&sub, &["same.md", "changed.md", "a.md"]);
        assert_eq!(several, paths(&["sub/a.md", "sub/changed.md"]));
    }

    #[test]
    fn uncommitted_outside_a_repository_is_a_failure() {
        let dir = tempfile::tempdir().unwrap();

        let error = uncommitted_with(isolated(dir.path()), &paths(&["a.md"])).unwrap_err();

        let message = error.to_string();
        assert!(
            message.starts_with("git status failed: not a git repository"),
            "{message}"
        );
    }

    #[test]
    fn commit_holds_only_the_file_and_keeps_the_message_as_given() {
        let dir = repository();
        for name in ["sub/[ab].md", "sub/b.md", "c.md"] {
            write(dir.path(), name, name);
        }
        commit(dir.path());
        call(dir.path(), &["config", "commit.cleanup", "strip"]);
        write(dir.path(), "sub/[ab].md", "x");
        write(dir.path(), "sub/b.md", "x");
        write(dir.path(), "c.md", "x");
        call(dir.path(), &["add", "c.md"]);
        let sub = dir.path().join("sub");
        let message = "docs(design): a\n\n# 見出し\n\n\n本文\n";

        // パスは glob として読まず、b.md を含めない。
        commit_with(isolated(&sub), Path::new("[ab].md"), message).unwrap();

        let output = |args: &[&str]| {
            let output = isolated(dir.path()).args(args).output().unwrap();
            String::from_utf8(output.stdout).unwrap()
        };
        assert_eq!(
            output(&["log", "-1", "--format=%B"]),
            format!("{message}\n")
        );
        assert_eq!(
            output(&["show", "--format=", "--name-only", "HEAD"]),
            "sub/[ab].md\n"
        );
        assert_eq!(output(&["status", "--porcelain"]), "M  c.md\n M sub/b.md\n");
    }

    #[test]
    fn commit_fails_without_a_change_and_when_a_hook_fails() {
        let dir = repository();
        write(dir.path(), "a.md", "a");
        let head = commit(dir.path());
        let commit_a = |message: &str| {
            let result = commit_with(isolated(dir.path()), Path::new("a.md"), message);
            result.unwrap_err().to_string()
        };

        let unchanged = commit_a("x");
        write(dir.path(), "a.md", "b");
        write(dir.path(), ".git/hooks/pre-commit", "#!/bin/sh\nexit 3\n");
        let hook = dir.path().join(".git/hooks/pre-commit");
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
        // git が読まずに終わっても、パイプの容量を超えるメッセージの書き込みの誤りにしない。
        let refused = commit_a(&"x".repeat(1 << 20));

        assert_eq!(unchanged, "git commit failed: exited with status 1");
        assert_eq!(refused, "git commit failed: exited with status 1");
        assert_eq!(call(dir.path(), &["rev-parse", "HEAD"]), head);
    }

    #[test]
    fn interrupted_commit_is_told_apart_from_other_failures() {
        let dir = tempfile::tempdir().unwrap();
        for (script, interrupted) in [
            ("exit 130", true),
            ("kill -INT $$", true),
            ("exit 2", false),
            ("kill -TERM $$", false),
        ] {
            let mut command = Command::new("sh");
            command.current_dir(dir.path()).args(["-c", script]);

            let error = commit_with(command, Path::new("a.md"), "x").unwrap_err();

            let found = matches!(error, GitError::Interrupted { command: "commit" });
            assert_eq!(found, interrupted, "{script}: {error:?}");
        }
        let error = GitError::Interrupted { command: "commit" };
        assert_eq!(error.to_string(), "git commit was interrupted");
    }
}
