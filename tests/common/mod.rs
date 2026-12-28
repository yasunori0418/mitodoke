//! 受け入れテストの補助。fixture を一時ディレクトリに写してビルドしたバイナリを実行する補助と、
//! 疑似端末で実行する補助を持つ。

use std::fs::{self, File};
use std::io::Read;
use std::os::fd::{FromRawFd, OwnedFd};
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

/// `dir` を作業ディレクトリにして mitodoke を実行する。標準入力は空にし、標準出力と標準エラーはパイプで受ける。
pub fn mitodoke(dir: &Path, args: &[&str]) -> Run {
    mitodoke_env(dir, args, &[])
}

/// `mitodoke` に環境変数を足して実行する。
pub fn mitodoke_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Run {
    let output = Command::new(BIN)
        .args(args)
        .current_dir(dir)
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
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env_remove(GENERATED_BY_ENV)
        .envs(env.iter().copied())
        .stdin(Stdio::from(slave.try_clone().expect("clone slave")))
        .stdout(Stdio::from(slave))
        .stderr(Stdio::piped())
        .spawn()
        .expect("start program");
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

/// 子プロセスの標準入力と標準出力が端末かを確かめるのに使うシェル。PATH から探す。
pub fn sh() -> PathBuf {
    PathBuf::from("sh")
}
