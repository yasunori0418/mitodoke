#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod builtin;
mod cli;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod config;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod frontmatter;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod generate;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod load;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod outturn;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod sara;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod terminal;
#[cfg(test)]
mod testutil;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "サブコマンドが使い始めるまで呼び出し元が無い")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "単体のテストが使わない公開の項目がある")
)]
mod time;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let working_dir = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(error) => {
            eprintln!("error: cannot read the working directory: {error}");
            return ExitCode::from(2);
        }
    };
    let output = cli::run(&args, &working_dir);
    print!("{}", output.stdout);
    eprint!("{}", output.stderr);
    ExitCode::from(output.exit_code)
}
