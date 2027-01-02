//! 端末との対話。候補を番号の行入力で選ばせ、標準入力と SIGINT を 1 つの受け口で待つ。
//! 設定のビューアとエディタを、端末を渡して起動する。
//! signal-hook の型はこのモジュールの外へ出さない。

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use signal_hook::consts::SIGINT;
use signal_hook::flag;
use signal_hook::iterator::Signals;

use crate::command::{CommandError, Ended};
use crate::config::CommandStage;

/// 割り込みを受けた子が返す exit code。
const INTERRUPTED: i32 = 130;

/// 端末とのやりとりの誤り。
#[derive(Debug, thiserror::Error)]
pub enum DialogueError {
    #[error("cannot handle SIGINT: {source}")]
    Signal {
        #[source]
        source: io::Error,
    },
    #[error("cannot read from the terminal: {source}")]
    Read {
        #[source]
        source: io::Error,
    },
    #[error("cannot write to the terminal: {source}")]
    Write {
        #[source]
        source: io::Error,
    },
    /// コメントの一時ファイルを作れないか、書けないか、読めない。UTF-8 でない文面を含む。
    #[error("cannot use the temporary file of the comment: {source}")]
    Comment {
        #[source]
        source: io::Error,
    },
    /// ビューアかエディタを起動できないか、失敗した。
    #[error(transparent)]
    Command(#[from] CommandError),
}

/// 候補を選ばせた結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// 選ばれた候補の、0 から数える位置。
    Chosen(usize),
    /// 入力の終わり。
    End,
    /// SIGINT を受けた。
    Interrupted,
}

/// ビューアの終わり方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewed {
    Closed,
    /// exit code 130 か SIGINT で終わった。
    Interrupted,
}

/// エディタの終わり方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edited {
    /// 保存された文面の全体。
    Text(String),
    /// exit code 130 か SIGINT で終わった。
    Interrupted,
}

/// 入力待ちを終わらせるもの。
enum Event {
    /// 読んだ 1 行。改行で終わらなければ、そこで入力が終わった。
    Line(io::Result<Vec<u8>>),
    Interrupt,
}

/// 端末とのやりとり。始めたあとは、SIGINT を受けてもプロセスは終わらない。
pub struct Dialogue {
    /// 入力を 1 行頼む口。頼まれていない間は標準入力を読まない。
    ask: Sender<()>,
    events: Receiver<Event>,
    /// SIGINT を受けた時点で立つ旗。立ったあとに、同じ SIGINT の知らせが `events` に届く。
    interrupted: Arc<AtomicBool>,
}

impl Dialogue {
    /// SIGINT を受け始め、入力を読むスレッドを始める。やめても SIGINT の既定の動作には戻らない。
    pub fn start() -> Result<Self, DialogueError> {
        let error = |source| DialogueError::Signal { source };
        let (dialogue, events) = Self::reading(BufReader::new(io::stdin()));
        // 知らせが届いたときには旗が立っているように、旗を先に登録する。
        flag::register(SIGINT, Arc::clone(&dialogue.interrupted)).map_err(error)?;
        let mut signals = Signals::new([SIGINT]).map_err(error)?;
        thread::spawn(move || {
            for _ in signals.forever() {
                if events.send(Event::Interrupt).is_err() {
                    break;
                }
            }
        });
        Ok(dialogue)
    }

    /// 渡された読み手から読む対話と、受け口へ送る側を返す。
    fn reading(mut reader: impl BufRead + Send + 'static) -> (Self, Sender<Event>) {
        let (ask, asked) = mpsc::channel();
        let (send, events) = mpsc::channel();
        let lines = send.clone();
        thread::spawn(move || {
            for () in asked {
                let mut line = Vec::new();
                let read = reader.read_until(b'\n', &mut line);
                if lines.send(Event::Line(read.map(|_| line))).is_err() {
                    break;
                }
            }
        });
        let interrupted = Arc::default();
        let dialogue = Self {
            ask,
            events,
            interrupted,
        };
        (dialogue, send)
    }

    /// 標準出力に書いて流し切る。
    pub fn show(&self, text: &[u8]) -> Result<(), DialogueError> {
        show_on(&mut io::stdout(), text)
    }

    /// 設定のビューアに、絶対パスで渡された `file` を開かせて、終わりを待つ。
    pub fn view(
        &self,
        command: &CommandStage,
        file: &Path,
        working_dir: &Path,
    ) -> Result<Viewed, DialogueError> {
        self.interrupted.store(false, Ordering::SeqCst);
        // 標準入出力は渡さなければ引き継がれるので、子は端末をそのまま使う。
        let status = Command::new(&command.command)
            .args(&command.args)
            .arg(file)
            .current_dir(working_dir)
            .status();
        self.discard_interrupts();
        let name = || command.command.clone();
        let status = status.map_err(|source| CommandError::Run {
            command: name(),
            source,
        })?;
        let viewed = viewed(status).map_err(|ended| CommandError::Failed {
            command: name(),
            ended,
        })?;
        Ok(viewed)
    }

    /// 設定のエディタに、`initial` を書いた一時ファイルを開かせて、保存された文面を返す。一時ファイルは残さない。
    pub fn edit(
        &self,
        command: &CommandStage,
        initial: &str,
        working_dir: &Path,
    ) -> Result<Edited, DialogueError> {
        let error = |source| DialogueError::Comment { source };
        let file = tempfile::Builder::new()
            .prefix("mitodoke-")
            .suffix(".txt")
            .tempfile()
            .map_err(error)?
            .into_temp_path();
        fs::write(&file, initial).map_err(error)?;
        Ok(match self.view(command, &file, working_dir)? {
            // 別のファイルに置き換えて保存するエディタがあるので、パスから読む。
            Viewed::Closed => Edited::Text(fs::read_to_string(&file).map_err(error)?),
            Viewed::Interrupted => Edited::Interrupted,
        })
    }

    /// 旗が立っていれば、その SIGINT の知らせを待って、届いている知らせとともに捨てる。
    fn discard_interrupts(&self) {
        if self.interrupted.load(Ordering::SeqCst) {
            self.events.recv().expect("the signal thread is running");
            while self.events.try_recv().is_ok() {}
        }
    }

    /// 見出しと番号を付けた候補を出し、番号が入力されるまで訊く。
    pub fn choose(
        &self,
        heading: Option<&str>,
        choices: &[String],
    ) -> Result<Answer, DialogueError> {
        self.choose_on(&mut io::stdout(), heading, choices)
    }

    fn choose_on(
        &self,
        out: &mut impl Write,
        heading: Option<&str>,
        choices: &[String],
    ) -> Result<Answer, DialogueError> {
        let heading = heading.map(|h| format!("{h}\n")).unwrap_or_default();
        let lines = choices.iter().enumerate();
        let lines: String = lines
            .map(|(n, choice)| format!("  {}) {choice}\n", n + 1))
            .collect();
        show_on(out, format!("{heading}{lines}").as_bytes())?;
        loop {
            show_on(out, b"> ")?;
            self.ask.send(()).expect("the input thread is running");
            let line = match self.events.recv().expect("the input thread is running") {
                Event::Line(line) => line.map_err(|source| DialogueError::Read { source })?,
                Event::Interrupt => {
                    show_on(out, b"\n")?;
                    return Ok(Answer::Interrupted);
                }
            };
            // 番号が入力されていても、Enter の前に入力が終われば選んだことにしない。
            if !line.ends_with(b"\n") {
                show_on(out, b"\n")?;
                return Ok(Answer::End);
            }
            if let Some(position) = position_of(&line, choices.len()) {
                return Ok(Answer::Chosen(position));
            }
            let again = format!("enter a number from 1 to {}\n", choices.len());
            show_on(out, again.as_bytes())?;
        }
    }
}

fn show_on(out: &mut impl Write, text: &[u8]) -> Result<(), DialogueError> {
    let written = out.write_all(text).and_then(|()| out.flush());
    written.map_err(|source| DialogueError::Write { source })
}

/// ビューアかエディタの終わり方を判定する。失敗なら、その終わり方を返す。
fn viewed(status: ExitStatus) -> Result<Viewed, Ended> {
    match (status.code(), status.signal()) {
        (Some(0), _) => Ok(Viewed::Closed),
        (Some(INTERRUPTED), _) | (None, Some(SIGINT)) => Ok(Viewed::Interrupted),
        (Some(code), _) => Err(Ended::Code(code)),
        (None, signal) => Err(Ended::Signal(signal.unwrap_or(-1))),
    }
}

/// 入力の行が 1 から `count` までの番号なら、0 から数える位置を返す。番号は、前後の空白を除いた 10 進の数字だけである。
fn position_of(line: &[u8], count: usize) -> Option<usize> {
    let text = std::str::from_utf8(line).ok()?.trim();
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let number: usize = text.parse().ok()?;
    (1..=count).contains(&number).then(|| number - 1)
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    fn choices() -> Vec<String> {
        ["a", "b", "c"].map(String::from).to_vec()
    }

    /// `input` を標準入力の代わりに読んで選ばせ、結果と画面を返す。
    fn choose(input: impl Read + Send + 'static) -> (Result<Answer, DialogueError>, String) {
        let (dialogue, _events) = Dialogue::reading(BufReader::new(input));
        let mut out = Vec::new();
        let answer = dialogue.choose_on(&mut out, Some("Choose:"), &choices());
        (answer, String::from_utf8(out).unwrap())
    }

    #[test]
    fn position_is_a_decimal_number_of_a_choice() {
        for (line, expected) in [
            (&b"1\n"[..], Some(0)),
            (b"3\n", Some(2)),
            (b" \t2 \r\n", Some(1)),
            (b"02\n", Some(1)),
            (b"0\n", None),
            (b"4\n", None),
            (b"\n", None),
            (b" \n", None),
            (b"+1\n", None),
            (b"-1\n", None),
            (b"1 2\n", None),
            (b"1.\n", None),
            (b"a\n", None),
            ("１\n".as_bytes(), None),
            (b"1\xff\n", None),
            (b"99999999999999999999999\n", None),
        ] {
            assert_eq!(position_of(line, 3), expected, "{line:?}");
        }
        assert_eq!(position_of(b"1\n", 0), None);
    }

    #[test]
    fn other_input_is_asked_again_from_the_prompt() {
        let (answer, screen) = choose(&b"x\n\xff\n\n2\n3\n"[..]);

        assert_eq!(answer.unwrap(), Answer::Chosen(1));
        let again = "> enter a number from 1 to 3\n".repeat(3);
        let expected = format!("Choose:\n  1) a\n  2) b\n  3) c\n{again}> ");
        assert_eq!(screen, expected);
    }

    #[test]
    fn input_that_ends_before_a_line_break_chooses_nothing() {
        // 番号があっても、改行の前に入力が終われば選んだことにしない。
        for input in ["", "2", "x\n2"] {
            let (answer, screen) = choose(input.as_bytes());

            assert_eq!(answer.unwrap(), Answer::End, "{input:?}");
            // 続く出力が、入力を促す行につながらないようにする。
            assert!(screen.ends_with("\n> \n"), "{screen:?}");
        }
    }

    #[test]
    fn failed_read_and_write_are_errors() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("x"))
            }
        }

        let (read, _) = choose(Broken);
        let (dialogue, _events) = Dialogue::reading(io::empty());
        let written = dialogue.choose_on(&mut [0u8; 4].as_mut_slice(), None, &choices());

        assert_eq!(
            read.unwrap_err().to_string(),
            "cannot read from the terminal: x"
        );
        let message = written.unwrap_err().to_string();
        assert!(
            message.starts_with("cannot write to the terminal: "),
            "{message}"
        );
    }

    #[test]
    fn interrupt_received_while_writing_ends_the_next_wait() {
        let (dialogue, events) = Dialogue::reading(io::empty());
        events.send(Event::Interrupt).unwrap();

        let mut screen = Vec::new();
        let answer = dialogue.choose_on(&mut screen, None, &choices());

        assert_eq!(answer.unwrap(), Answer::Interrupted);
        assert!(screen.ends_with(b"\n> \n"), "{screen:?}");
    }

    #[test]
    fn command_is_judged_by_how_it_ended() {
        // 待ち受けの状態の、上の 8 ビットが exit code で、下の 7 ビットがシグナルの番号である。
        for (status, expected) in [
            (0, Ok(Viewed::Closed)),
            (130 << 8, Ok(Viewed::Interrupted)),
            (2, Ok(Viewed::Interrupted)),
            (1 << 8, Err(Ended::Code(1))),
            (2 << 8, Err(Ended::Code(2))),
            (129 << 8, Err(Ended::Code(129))),
            (15, Err(Ended::Signal(15))),
            (9, Err(Ended::Signal(9))),
        ] {
            let status = ExitStatus::from_raw(status);
            assert_eq!(viewed(status), expected, "{status:?}");
        }
    }

    #[test]
    fn interrupts_received_while_a_command_runs_are_discarded() {
        let (dialogue, events) = Dialogue::reading(&b"2\n"[..]);
        events.send(Event::Interrupt).unwrap();
        dialogue.interrupted.store(true, Ordering::SeqCst);
        events.send(Event::Interrupt).unwrap();

        dialogue.discard_interrupts();

        let answer = dialogue.choose_on(&mut Vec::new(), None, &choices());
        assert_eq!(answer.unwrap(), Answer::Chosen(1));
    }

    #[test]
    fn interrupt_reported_after_the_command_ended_is_waited_for() {
        let (dialogue, events) = Dialogue::reading(&b"2\n"[..]);
        dialogue.interrupted.store(true, Ordering::SeqCst);
        let late = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(50));
            events.send(Event::Interrupt).unwrap();
            events
        });

        dialogue.discard_interrupts();

        let _events = late.join().unwrap();
        let answer = dialogue.choose_on(&mut Vec::new(), None, &choices());
        assert_eq!(answer.unwrap(), Answer::Chosen(1));
    }

    #[test]
    fn interrupt_received_before_a_command_ends_the_next_wait() {
        let (dialogue, events) = Dialogue::reading(io::empty());
        events.send(Event::Interrupt).unwrap();

        dialogue.discard_interrupts();

        let answer = dialogue.choose_on(&mut Vec::new(), None, &choices());
        assert_eq!(answer.unwrap(), Answer::Interrupted);
    }
}
