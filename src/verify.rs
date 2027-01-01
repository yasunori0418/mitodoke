//! サブコマンド `verify`。渡された item 1 つに、拒む条件を確かめてから人の確認を記録し、そのファイルをコミットする。
//! git は git のモジュールを通してだけ呼ぶ。

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::builtin;
use crate::config::ConfigFile;
use crate::contract::freshness::{self, UnreadableStampsError};
use crate::dialogue::{Dialogue, DialogueError};
use crate::frontmatter::{self, VerifiedFormError};
use crate::generate::{self, GenerateError};
use crate::git::{self, GitError};
use crate::human_id::{self, HumanIdError};
use crate::load::{self, LoadError, LoadedDoc, UnreadableError, ViolationError};
use crate::sara::{self, Edit, PatchError};
use crate::time;

/// 記録する item と、コミットの本文にするコメント。
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// item の ID かファイルのパス。
    pub item: &'a str,
    pub comment: CommentSource<'a>,
}

/// コメントの出どころ。
#[derive(Debug, Clone, Copy)]
pub enum CommentSource<'a> {
    None,
    Message(&'a str),
    /// 作業ディレクトリからの相対パスか絶対パス。
    File(&'a Path),
}

/// 記録が読む暗黙の入力。
#[derive(Debug, Clone, Copy)]
pub struct Environment<'a> {
    /// 端末からの実行か。
    pub terminal: bool,
    /// 識別子のコマンドの作業ディレクトリで、item とコメントのファイルの相対パスの基点。
    pub working_dir: &'a Path,
}

/// 記録が実際に使った暗黙の入力。記録が後の段で失敗しても、使った値は残る。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Used {
    pub human_id: Option<String>,
}

/// item を渡した実行の終わり方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// 記録してコミットした。パスは設定ファイルのあるディレクトリからの相対パスである。
    Recorded(PathBuf),
    /// コミットの git が割り込みで終わったので、ファイルを元の内容に戻した。
    Interrupted,
}

/// 記録の誤り。断りの無いパスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum VerifyError {
    #[error("verify needs stdin and stdout to be a terminal")]
    NotTerminal,
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    HumanId(#[from] HumanIdError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    #[error(transparent)]
    Violation(#[from] ViolationError),
    #[error("`{item}` is not the ID or the file of an item")]
    ItemNotFound { item: String },
    #[error("{id} ({}) is deprecated", path.display())]
    Deprecated { id: String, path: PathBuf },
    #[error(transparent)]
    Stamps(#[from] UnreadableStampsError),
    #[error(transparent)]
    Unrecordable(#[from] UnrecordableError),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    Uncommitted(#[from] UncommittedError),
    #[error("cannot read the comment file {}: {source}", path.display())]
    Comment {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the comment file {} is not UTF-8 text", path.display())]
    CommentNotUtf8 { path: PathBuf },
    #[error("cannot show the review questions: {source}")]
    Questions {
        #[source]
        source: io::Error,
    },
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// 拒む条件を確かめたあとで、item のファイルの中身が変わった。
    #[error("{} changed while verify was running", path.display())]
    Changed { path: PathBuf },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Dialogue(#[from] DialogueError),
    #[error("cannot commit {}: {source}", path.display())]
    Commit {
        path: PathBuf,
        #[source]
        source: GitError,
    },
    /// 書いたファイルを元の内容に戻せない。`cause` は、戻すことになった失敗の文である。
    #[error("{cause}; cannot restore {}: {source}", path.display())]
    Restore {
        path: PathBuf,
        cause: String,
        #[source]
        source: io::Error,
    },
}

/// 未コミットの変更がある。`paths` は 1 つ以上で、git リポジトリの根からの相対パスである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{} files have uncommitted changes", paths.len())]
pub struct UncommittedError {
    pub paths: Vec<PathBuf>,
}

/// 人の確認を書けない item がある。`items` は 1 つ以上である。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot record a verification in {} items", items.len())]
pub struct UnrecordableError {
    pub items: Vec<Unrecordable>,
}

/// 人の確認を書けない item 1 つ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{id} ({}): {reason}", path.display())]
pub struct Unrecordable {
    pub id: String,
    pub path: PathBuf,
    pub reason: UnrecordableReason,
}

/// item に人の確認を書けない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UnrecordableReason {
    #[error(transparent)]
    Verified(#[from] VerifiedFormError),
    #[error(transparent)]
    Patch(#[from] PatchError),
}

/// `request` の item に人の確認を記録してコミットする。失敗か中断で終わった実行は、item のファイルを変えないか、
/// 元の内容に戻す。記録を書く直前までの SIGINT では、プロセスがその場で終わる。
pub fn run(
    file: &ConfigFile,
    request: Request<'_>,
    env: Environment<'_>,
    used: &mut Used,
) -> Result<Outcome, VerifyError> {
    let Opened { by, docs } = open(file, env, used)?;
    let doc = find(&docs, request.item, env.working_dir);
    let doc = doc.ok_or_else(|| VerifyError::ItemNotFound {
        item: request.item.to_string(),
    })?;
    let path = path_of(doc);
    if !doc.is_active() {
        return Err(VerifyError::Deprecated {
            id: doc.doc.id.clone(),
            path,
        });
    }
    freshness::readable(&docs)?;
    let original = read(&path)?;
    recorded(doc, &original, &by, &now())?;
    let relative = file.relative(&path).unwrap_or_else(|| path.clone());
    let paths = git::uncommitted(&file.dir, std::slice::from_ref(&relative))?;
    if !paths.is_empty() {
        return Err(UncommittedError { paths }.into());
    }
    let comment = comment(request.comment, env.working_dir)?;
    let questions = review_questions(&docs, &doc.doc.type_id);
    let shown = io::stderr().write_all(questions.as_bytes());
    shown.map_err(|source| VerifyError::Questions { source })?;
    let at = now();
    if read(&path)? != original {
        return Err(VerifyError::Changed { path });
    }
    // 書いたあとの SIGINT でプロセスが終わらないように、コミットが終わるまで受け続ける。
    let _dialogue = Dialogue::start()?;
    write(&path, &recorded(doc, &original, &by, &at)?, &original)?;
    let cause = match commit(&file.dir, &relative, &message(doc, &comment)) {
        Ok(()) => return Ok(Outcome::Recorded(relative)),
        Err(error @ GitError::Interrupted { .. }) => VerifyError::Git(error),
        Err(source) => VerifyError::Commit {
            path: path.clone(),
            source,
        },
    };
    match restored(&path, &original, cause) {
        VerifyError::Git(GitError::Interrupted { .. }) => Ok(Outcome::Interrupted),
        error => Err(error),
    }
}

/// ファイル 1 つをコミットする。git が割り込みで終わっても、コミットが済んでいれば成功にする。
fn commit(dir: &Path, relative: &Path, message: &str) -> Result<(), GitError> {
    let committed = git::commit(dir, relative, message);
    if let Err(GitError::Interrupted { .. }) = committed
        && git::uncommitted(dir, &[relative.to_path_buf()])?.is_empty()
    {
        return Ok(());
    }
    committed
}

/// 記録を始めるのに要るもの。
struct Opened {
    /// 書く `verified[].by`。
    by: String,
    docs: Vec<LoadedDoc>,
}

/// 端末からの実行であることを確かめ、設定と人の識別子と item を読む。
fn open(file: &ConfigFile, env: Environment<'_>, used: &mut Used) -> Result<Opened, VerifyError> {
    if !env.terminal {
        return Err(VerifyError::NotTerminal);
    }
    let prepared = generate::prepare(file)?;
    let by = human_id::human_id(&prepared.config.human_id_command, env.working_dir)?;
    used.human_id = Some(by.clone());
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let docs = load::conforming(load::readable(loaded)?)?.docs;
    Ok(Opened { by, docs })
}

/// ID が完全に一致する item を探し、無ければ、作業ディレクトリからの相対パスか絶対パスが指すファイルの item を探す。
/// パスは、シンボリックリンクを解決して比べる。
fn find<'a>(docs: &'a [LoadedDoc], item: &str, working_dir: &Path) -> Option<&'a LoadedDoc> {
    docs.iter().find(|d| d.doc.id == item).or_else(|| {
        let target = working_dir.join(item).canonicalize().ok()?;
        let is_target = |d: &&LoadedDoc| path_of(d).canonicalize().is_ok_and(|p| p == target);
        docs.iter().find(is_target)
    })
}

fn path_of(doc: &LoadedDoc) -> PathBuf {
    doc.doc.root.join(&doc.doc.path)
}

/// `verified[].at` に書く形の現在時刻。
fn now() -> String {
    let (now, offset) = time::read_clock();
    time::write(&now, offset)
}

/// 文書の文字列に、`by` の確認を `at` の時刻で書いた文字列を返す。
fn recorded(
    doc: &LoadedDoc,
    content: &str,
    by: &str,
    at: &str,
) -> Result<String, UnrecordableError> {
    let path = path_of(doc);
    let patched = || -> Result<String, UnrecordableReason> {
        let current = sara::entry_of(content, "verified");
        let edit = Edit::Set {
            key: "verified".to_string(),
            entry: frontmatter::record_verification(current.as_deref(), by, at)?,
        };
        Ok(sara::patch(content, &[edit], &path)?)
    };
    patched().map_err(|reason| UnrecordableError {
        items: vec![Unrecordable {
            id: doc.doc.id.clone(),
            path: path.clone(),
            reason,
        }],
    })
}

/// 型の確認の問いを、有効な `quality` の ID の順につないだ表示にする。問いが無ければ空の文字列になる。
fn review_questions(docs: &[LoadedDoc], type_id: &str) -> String {
    let asks = |d: &&LoadedDoc| {
        let target = d.doc.fields.get("review_question_for");
        d.doc.type_id == builtin::QUALITY && d.is_active() && target.is_some_and(|t| t == type_id)
    };
    let mut qualities: Vec<&LoadedDoc> = docs.iter().filter(asks).collect();
    qualities.sort_by(|a, b| a.doc.id.cmp(&b.doc.id));
    let shown = qualities.iter().map(|d| {
        let question = question_of(d.body.as_deref().unwrap_or_default());
        format!("Review questions: {}\n\n{question}\n\n", d.doc.name)
    });
    shown.collect()
}

/// `quality` の本文のうち問いとして出す範囲。最初の「## 仕様」節の中身で、節が無ければ本文の全体になる。
fn question_of(body: &str) -> String {
    let mut lines = body.lines().skip_while(|line| *line != "## 仕様");
    let question: Vec<&str> = match lines.next() {
        Some(_) => lines.take_while(|line| !line.starts_with("## ")).collect(),
        None => body.lines().collect(),
    };
    without_outer_blank_lines(&question.join("\n")).to_string()
}

/// 渡されたコメントを読み、前後の空行を除いて返す。
fn comment(source: CommentSource<'_>, working_dir: &Path) -> Result<String, VerifyError> {
    let text = match source {
        CommentSource::None => String::new(),
        CommentSource::Message(text) => text.to_string(),
        CommentSource::File(path) => {
            let path = working_dir.join(path);
            match fs::read(&path).map(String::from_utf8) {
                Ok(Ok(text)) => text,
                Ok(Err(_)) => return Err(VerifyError::CommentNotUtf8 { path }),
                Err(source) => return Err(VerifyError::Comment { path, source }),
            }
        }
    };
    Ok(without_outer_blank_lines(&text).to_string())
}

/// 前後の空行と、最後の行の改行を除く。空白だけの行も空行に数える。
fn without_outer_blank_lines(text: &str) -> &str {
    let is_blank = |line: &&str| line.trim().is_empty();
    let lines = text.split_inclusive('\n');
    let head: usize = lines.take_while(is_blank).map(str::len).sum();
    let text = &text[head..];
    let lines = text.split_inclusive('\n').rev();
    let tail: usize = lines.take_while(is_blank).map(str::len).sum();
    text[..text.len() - tail].trim_end_matches(['\r', '\n'])
}

/// コミットのメッセージ。件名のあとに、コメントがあれば空行とコメントを続ける。
fn message(doc: &LoadedDoc, comment: &str) -> String {
    let name = doc.doc.path.file_name().unwrap_or_default();
    let name = name.to_string_lossy();
    let stem = name.strip_suffix(".md").unwrap_or(&name);
    let subject = format!("docs({}): {stem}\n", doc.doc.type_id);
    if comment.is_empty() {
        subject
    } else {
        format!("{subject}\n{comment}\n")
    }
}

fn read(path: &Path) -> Result<String, VerifyError> {
    fs::read_to_string(path).map_err(|source| VerifyError::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// いまのファイルに `content` を上書きする。途中で失敗したら `original` を書き戻す。
fn write(path: &Path, content: &str, original: &str) -> Result<(), VerifyError> {
    let error = |source| VerifyError::Write {
        path: path.to_path_buf(),
        source,
    };
    let opened = File::options().write(true).truncate(true).open(path);
    let mut file = opened.map_err(error)?;
    file.write_all(content.as_bytes())
        .map_err(|source| restored(path, original, error(source)))
}

/// 書いたファイルを元の内容に戻し、`cause` を返す。戻せなければ、両方の失敗を持つ誤りを返す。
fn restored(path: &Path, original: &str, cause: VerifyError) -> VerifyError {
    match fs::write(path, original) {
        Ok(()) => cause,
        Err(source) => VerifyError::Restore {
            path: path.to_path_buf(),
            cause: cause.to_string(),
            source,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_is_the_first_specification_section_or_the_whole_body() {
        for (body, expected) in [
            (
                "# a\n\n## 仕様\n\n- x\n\n### b\n\n- y\n\n## c\n\nz\n",
                "- x\n\n### b\n\n- y",
            ),
            ("## 仕様\n- x\n## 仕様\n- y\n", "- x"),
            ("# a\n## 仕様\n- x", "- x"),
            ("# a\n## 仕様\n\n## b\n- y\n", ""),
            ("# a\n## 仕様", ""),
            // 見出しは行の全体で決め、コードフェンスは見分けない。
            (
                "# a\n## 仕様の外\n### 仕様\n- x\n",
                "# a\n## 仕様の外\n### 仕様\n- x",
            ),
            ("## 仕様\n```\n## x\n```\n", "```"),
            ("\n# a\n\n- x\n\n", "# a\n\n- x"),
            ("", ""),
        ] {
            assert_eq!(question_of(body), expected, "{body:?}");
        }
    }

    #[test]
    fn outer_blank_lines_are_removed_and_other_lines_are_kept() {
        for (text, expected) in [
            ("", ""),
            (" \n\t\n\r\n", ""),
            ("a", "a"),
            ("  a  \n", "  a  "),
            ("\n \t\n# a\n\n  b \n \n\n", "# a\n\n  b "),
            ("\r\na\r\n\r\nb\r\n\r\n", "a\r\n\r\nb"),
        ] {
            assert_eq!(without_outer_blank_lines(text), expected, "{text:?}");
        }
    }
}
