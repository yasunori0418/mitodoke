//! 端末からの実行の判定。標準入力と標準出力の両方が端末である実行を、端末からの実行とする。

use std::io::IsTerminal;

/// 標準入力と標準出力が端末かどうかから、端末からの実行かを判定する。
pub fn is_terminal_run(stdin_is_terminal: bool, stdout_is_terminal: bool) -> bool {
    stdin_is_terminal && stdout_is_terminal
}

/// このプロセスの標準入力と標準出力を調べて、端末からの実行かを返す。
pub fn current_run_is_terminal() -> bool {
    is_terminal_run(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_run_needs_both_stdin_and_stdout() {
        assert!(is_terminal_run(true, true));
        assert!(!is_terminal_run(true, false));
        assert!(!is_terminal_run(false, true));
        assert!(!is_terminal_run(false, false));
    }
}
