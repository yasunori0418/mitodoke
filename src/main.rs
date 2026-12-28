mod builtin;
mod check;
mod cli;
mod command;
mod config;
mod contract;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no callers until subcommands start using it")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "some public items are not used by unit tests")
)]
mod frontmatter;
mod gap;
mod generate;
mod human_id;
mod index;
mod init;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no callers until check starts using it")
)]
mod inventory;
mod load;
mod model;
mod new;
mod outturn;
mod placement;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no callers until subcommands start using it")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "some public items are not used by unit tests")
)]
mod sara;
mod terminal;
mod test_design;
#[cfg(test)]
mod testutil;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no callers until subcommands start using it")
)]
#[cfg_attr(
    test,
    allow(dead_code, reason = "some public items are not used by unit tests")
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
