//! 受け入れテストの補助。fixture を一時ディレクトリに写してビルドしたバイナリを実行する補助と、
//! 疑似端末で実行する補助と、テストの中で git を呼ぶ補助と、mitodoke が git を呼ぶ回数を数える補助を持つ。

use std::fs::{self, File};
use std::io::Read;
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// ビルドした mitodoke のバイナリのパス。
pub const BIN: &str = env!("CARGO_BIN_EXE_mitodoke");

/// 実行の結果。
#[derive(Debug)]
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// `tests/fixtures/<name>/` を一時ディレクトリに写して返す。
pub fn fixture(name: &str) -> tempfile::TempDir {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let dir = tempfile::tempdir().expect("create temporary directory");
    copy_tree(&source, dir.path());
    dir
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).expect("read fixture") {
        let entry = entry.expect("read fixture entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("read entry type").is_dir() {
            fs::create_dir_all(&target).expect("create directory");
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

/// `generated.by` を渡す環境変数。実行する補助はどれも、テストが渡さない限りこれを消す。
pub const GENERATED_BY_ENV: &str = "MITODOKE_GENERATED_BY";

/// 子プロセスの作業ディレクトリを `dir` にし、git が自分のリポジトリと利用者の設定を読まない環境変数にする。
fn isolate(command: &mut Command, dir: &Path) {
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    command
        .current_dir(dir)
        .env_remove("XDG_CONFIG_HOME")
        .env("HOME", dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
}

/// `dir` で git を実行し、成功を確かめる。
#[allow(dead_code, reason = "some test files do not call git")]
pub fn git(dir: &Path, args: &[&str]) {
    git_output(dir, args);
}

/// `git` と同じに実行し、パイプで受けた標準出力を返す。ASCII でないパスも引用符で囲まずに出す。
#[allow(dead_code, reason = "some test files do not call git")]
pub fn git_output(dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    isolate(&mut command, dir);
    let output = command
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("start git");
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// `dir` を git リポジトリにし、いまのファイルのすべてをブランチ `main` の最初のコミットにする。
/// コミットに要る設定はリポジトリに書き、mitodoke が起動する git にも効かせる。
#[allow(dead_code, reason = "some test files do not call git")]
pub fn git_repository(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    for (key, value) in [
        ("user.name", "test"),
        ("user.email", "test@example.com"),
        // コミットのあとに裏で動く処理が、.git の中のファイルを変えないようにする。
        ("maintenance.auto", "false"),
    ] {
        git(dir, &["config", key, value]);
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "base"]);
}

/// 呼ばれるたびに 1 行を記録してから本物の git を起動する、`git` という名前のコマンド。
#[allow(dead_code, reason = "only the tests of the base revision call git")]
pub struct CountingGit {
    dir: tempfile::TempDir,
}

#[allow(dead_code, reason = "only the tests of the base revision call git")]
impl CountingGit {
    /// コマンドを、テストのリポジトリの外の一時ディレクトリに置く。
    pub fn new() -> Self {
        let path = std::env::var_os("PATH").expect("read PATH");
        let real = std::env::split_paths(&path)
            .map(|dir| dir.join("git"))
            .find(|file| file.is_file())
            .expect("find git in PATH");
        let dir = tempfile::tempdir().expect("create temporary directory");
        let calls = dir.path().join("calls");
        let script = format!(
            "#!/bin/sh\necho run >> '{}'\nexec '{}' \"$@\"\n",
            calls.display(),
            real.display()
        );
        let command = dir.path().join("git");
        fs::write(&command, script).expect("write the counting git");
        fs::set_permissions(&command, fs::Permissions::from_mode(0o755))
            .expect("make the counting git executable");
        fs::write(calls, "").expect("create the call record");
        Self { dir }
    }

    /// `PATH` の先頭にこのコマンドを置いて mitodoke を実行し、結果と、その実行が git を呼んだ回数を返す。
    pub fn mitodoke(&self, dir: &Path, args: &[&str]) -> (Run, usize) {
        let before = self.calls();
        let path = std::env::var_os("PATH").expect("read PATH");
        let dirs =
            std::iter::once(self.dir.path().to_path_buf()).chain(std::env::split_paths(&path));
        let path = std::env::join_paths(dirs).expect("join PATH");
        let path = path.to_str().expect("PATH is UTF-8");
        let run = mitodoke_env(dir, args, &[("PATH", path)]);
        (run, self.calls() - before)
    }

    fn calls(&self) -> usize {
        let calls = fs::read_to_string(self.dir.path().join("calls"));
        calls.expect("read the call record").lines().count()
    }
}

/// `dir` を作業ディレクトリにして mitodoke を実行する。標準入力は空にし、標準出力と標準エラーはパイプで受ける。
pub fn mitodoke(dir: &Path, args: &[&str]) -> Run {
    mitodoke_env(dir, args, &[])
}

/// `mitodoke` に環境変数を足して実行する。
pub fn mitodoke_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let mut command = Command::new(BIN);
    isolate(&mut command, dir);
    let output = command
        .args(args)
        .env_remove(GENERATED_BY_ENV)
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .output()
        .expect("start mitodoke");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// 標準入力と標準出力を疑似端末にしてプログラムを実行する。標準エラーはパイプで受ける。
/// `stdout` には端末に出た文字が CRLF のまま入る。
pub fn in_pty(program: &Path, args: &[&str], dir: &Path) -> Run {
    in_pty_env(program, args, dir, &[])
}

/// `in_pty` に環境変数を足して実行する。`MITODOKE_GENERATED_BY` は渡さない限り消す。
pub fn in_pty_env(program: &Path, args: &[&str], dir: &Path, env: &[(&str, &str)]) -> Run {
    let (master, slave) = open_pty();
    let mut command = Command::new(program);
    isolate(&mut command, dir);
    let mut child = command
        .args(args)
        .env_remove(GENERATED_BY_ENV)
        .envs(env.iter().copied())
        .stdin(Stdio::from(slave.try_clone().expect("clone slave")))
        .stdout(Stdio::from(slave))
        .stderr(Stdio::piped())
        .spawn()
        .expect("start program");
    // Command が持つ slave を閉じないと、読む側が終わりを受け取らない。
    drop(command);
    let reader = std::thread::spawn(move || {
        let mut master = File::from(master);
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        // slave がすべて閉じると Linux では EIO が返るので、誤りも終わりとして扱う。
        while let Ok(n) = master.read(&mut chunk) {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
        }
        buf
    });
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        pipe.read_to_string(&mut stderr)
            .expect("read standard error");
    }
    let status = child.wait().expect("wait for exit");
    let stdout = reader.join().expect("read pseudo-terminal");
    Run {
        code: status.code(),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr,
    }
}

/// 疑似端末を開き、master と slave を返す。
fn open_pty() -> (OwnedFd, OwnedFd) {
    let (mut master, mut slave) = (-1, -1);
    // SAFETY: openpty は渡した 2 つの int に fd を書くだけで、名前・端末の設定・窓の大きさは渡さない。
    let rc = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0, "openpty: {}", std::io::Error::last_os_error());
    // SAFETY: openpty が成功したので 2 つの fd は開いていて、ほかに持ち主がいない。
    unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
}

/// 子プロセスの標準入力と標準出力が端末かを確かめるのに使うシェル。PATH から探す。
pub fn sh() -> PathBuf {
    PathBuf::from("sh")
}
