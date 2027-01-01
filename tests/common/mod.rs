//! 受け入れテストの補助。fixture を一時ディレクトリに写してビルドしたバイナリを実行する補助と、
//! 疑似端末で実行する補助と、疑似端末で動いている途中の mitodoke へ入力とシグナルを送る補助と、
//! テストの中で git を呼ぶ補助と、mitodoke が git を呼ぶ回数を数える補助を持つ。

use std::fs::{self, File};
use std::io::{Read, Write as _};
use std::os::fd::{AsRawFd as _, FromRawFd, OwnedFd};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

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

/// 端末が、送った入力を出力に写さないようにする。最後の入力の写しは、読んだ子がすぐ終わると落ちることがある。
fn stop_echo(slave: &OwnedFd) {
    let fd = slave.as_raw_fd();
    let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();
    // SAFETY: fd は開いている端末で、settings は、tcgetattr が成功して書いたあとにだけ読む。
    let rc = unsafe {
        let mut rc = libc::tcgetattr(fd, settings.as_mut_ptr());
        if rc == 0 {
            let settings = settings.assume_init_mut();
            settings.c_lflag &= !libc::ECHO;
            rc = libc::tcsetattr(fd, libc::TCSANOW, settings);
        }
        rc
    };
    assert_eq!(rc, 0, "termios: {}", std::io::Error::last_os_error());
}

/// `PtySession` が、画面の文と実行の終わりを待つ時間の上限。
const PTY_TIMEOUT: Duration = Duration::from_secs(30);

/// `PtySession` の標準エラーのつなぎ先。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PtyStderr {
    /// 標準入力と標準出力と同じ疑似端末。
    Terminal,
    Piped,
}

/// 疑似端末を制御端末にして動かしている途中の mitodoke。端末の出力には、送った入力は入らない。
pub struct PtySession {
    child: Child,
    master: File,
    chunks: Receiver<Vec<u8>>,
    stderr: Option<JoinHandle<String>>,
    output: Vec<u8>,
    /// 端末の出力のうち、`wait_for` が待ち終えた長さ。
    waited: usize,
}

impl PtySession {
    /// 新しいセッションで mitodoke を起動する。端末に送った Ctrl-C は、そのセッションの中だけで SIGINT になる。
    pub fn start(dir: &Path, args: &[&str], env: &[(&str, &str)], stderr: PtyStderr) -> Self {
        let (master, slave) = open_pty();
        stop_echo(&slave);
        let mut command = Command::new(BIN);
        isolate(&mut command, dir);
        command
            .args(args)
            .env_remove(GENERATED_BY_ENV)
            .envs(env.iter().copied())
            .stdin(Stdio::from(slave.try_clone().expect("clone slave")))
            .stdout(Stdio::from(slave.try_clone().expect("clone slave")))
            .stderr(match stderr {
                PtyStderr::Terminal => Stdio::from(slave),
                PtyStderr::Piped => Stdio::piped(),
            });
        // SAFETY: 渡した関数は fork のあとの子で、async-signal-safe な setsid と ioctl だけを呼ぶ。
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = command.spawn().expect("start mitodoke");
        // Command が持つ slave を閉じないと、読む側が終わりを受け取らない。
        drop(command);
        let stderr = child.stderr.take().map(|mut pipe| {
            thread::spawn(move || {
                let mut text = String::new();
                pipe.read_to_string(&mut text).expect("read standard error");
                text
            })
        });
        let (send, chunks) = mpsc::channel();
        let mut reader = File::from(master.try_clone().expect("clone master"));
        thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            // slave がすべて閉じると Linux では EIO が返るので、誤りも終わりとして扱う。
            while let Ok(n @ 1..) = reader.read(&mut chunk) {
                if send.send(chunk[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            master: File::from(master),
            chunks,
            stderr,
            output: Vec::new(),
            waited: 0,
        }
    }

    /// まだ待っていない端末の出力に `text` が出るまで待つ。時間の上限まで出なければテストを止める。
    pub fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + PTY_TIMEOUT;
        loop {
            let mut unread = self.output[self.waited..].windows(text.len());
            if let Some(at) = unread.position(|w| w == text.as_bytes()) {
                self.waited += at + text.len();
                return;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match self.chunks.recv_timeout(left) {
                Ok(chunk) => self.output.extend(chunk),
                Err(error) => self.abort(&format!("{text:?} did not appear ({error})")),
            }
        }
    }

    /// 端末に入力を送る。
    pub fn send(&mut self, input: &str) {
        let sent = self.master.write_all(input.as_bytes());
        sent.expect("write to the pseudo-terminal");
    }

    /// mitodoke のプロセスだけに SIGINT を送る。
    pub fn interrupt(&self) {
        let pid = libc::pid_t::try_from(self.child.id()).expect("process ID fits in pid_t");
        // SAFETY: kill はメモリに触れない。子はまだ待っていないので、ID はほかのプロセスに移っていない。
        let rc = unsafe { libc::kill(pid, libc::SIGINT) };
        assert_eq!(rc, 0, "kill: {}", std::io::Error::last_os_error());
    }

    /// 実行の終わりを待ち、結果を返す。時間の上限まで終わらなければテストを止める。
    pub fn finish(mut self) -> Run {
        let deadline = Instant::now() + PTY_TIMEOUT;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("wait for exit") {
                break status;
            }
            if Instant::now() >= deadline {
                self.abort("mitodoke did not exit");
            }
            thread::sleep(Duration::from_millis(5));
        };
        // 読むスレッドは、端末の出力の終わりで送る側を閉じる。
        while let Ok(chunk) = self.chunks.recv_timeout(PTY_TIMEOUT) {
            self.output.extend(chunk);
        }
        let stderr = self.stderr.take();
        Run {
            code: status.code(),
            stdout: String::from_utf8_lossy(&self.output).into_owned(),
            stderr: stderr.map_or_else(String::new, |s| s.join().expect("read standard error")),
        }
    }

    /// mitodoke を残さずに、それまでの端末の出力を示してテストを止める。
    fn abort(&mut self, message: &str) -> ! {
        // 先に終わっていれば失敗するが、止める理由は変わらない。
        let _ = self.child.kill();
        panic!("{message}: {}", String::from_utf8_lossy(&self.output));
    }
}

/// 子プロセスの標準入力と標準出力が端末かを確かめるのに使うシェル。PATH から探す。
pub fn sh() -> PathBuf {
    PathBuf::from("sh")
}
