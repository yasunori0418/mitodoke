//! サブコマンド `verify`。渡された item か、対話で人が選んだ item に、拒む条件を確かめてから人の確認を記録し、
//! 記録したファイルをコミットする。
//! git は git のモジュールを通してだけ呼ぶ。

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::builtin;
use crate::config::{CommandStage, Config, ConfigFile};
use crate::contract;
use crate::contract::freshness::{self, UnreadableStampsError};
use crate::dialogue::{Answer, Dialogue, DialogueError, Edited, Viewed};
use crate::frontmatter::{self, VerifiedFormError};
use crate::generate::{self, GenerateError};
use crate::git::{self, GitError};
use crate::human_id::{self, HumanIdError};
use crate::load::{self, Conforming, LoadError, LoadedDoc, UnreadableError, ViolationError};
use crate::sara::{self, DocGraph, Edit, PatchError};
use crate::time;
use crate::walk::{Candidate, ROOT_TYPES, Walk};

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
    /// 設定のエディタで書かせる。
    Editor,
}

/// 記録が読む暗黙の入力。
#[derive(Debug, Clone, Copy)]
pub struct Environment<'a> {
    /// 端末からの実行か。
    pub terminal: bool,
    /// 設定のコマンドの作業ディレクトリで、item とコメントのファイルの相対パスの基点。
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
    /// エディタが割り込みで終わって何も書かなかったか、コミットの git が割り込みで終わってファイルを元の内容に戻した。
    Interrupted,
}

/// 対話の終わり方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// 最後まで終えたか、中断が選ばれたか、入力が終わったか、対象が無い。
    Finished,
    /// 入力待ちで割り込みを受けたか、ビューアかエディタが割り込みで終わった。
    Interrupted,
}

/// 対話の誤り。`errors` は 1 つ以上で、対話を止めた誤り、コミットの失敗の順に並ぶ。
#[derive(Debug, thiserror::Error)]
#[error("the dialogue ended with {} errors", errors.len())]
pub struct InteractError {
    pub errors: Vec<VerifyError>,
}

impl From<VerifyError> for InteractError {
    fn from(error: VerifyError) -> Self {
        Self {
            errors: vec![error],
        }
    }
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
    #[error("--editor needs editor_command in the config file")]
    EditorNotConfigured,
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
/// 元の内容に戻す。記録を書く直前（エディタを使うなら開く直前）までの SIGINT では、プロセスがその場で終わる。
pub fn run(
    file: &ConfigFile,
    request: Request<'_>,
    env: Environment<'_>,
    used: &mut Used,
) -> Result<Outcome, VerifyError> {
    let Opened {
        config, by, docs, ..
    } = open(file, env, used)?;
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
    let editor = match request.comment {
        CommentSource::Editor => {
            let editor = config.editor_command.as_ref();
            Some(editor.ok_or(VerifyError::EditorNotConfigured)?)
        }
        CommentSource::None | CommentSource::Message(_) | CommentSource::File(_) => None,
    };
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
    let (dialogue, comment) = match editor {
        Some(editor) => {
            let dialogue = Dialogue::start()?;
            match edited_comment(&dialogue, editor, &relative, &questions, env.working_dir)? {
                Edited::Text(comment) => (Some(dialogue), comment),
                Edited::Interrupted => return Ok(Outcome::Interrupted),
            }
        }
        None => (None, comment),
    };
    if read(&path)? != original {
        return Err(VerifyError::Changed { path });
    }
    // 書いたあとの SIGINT でプロセスが終わらないように、コミットが終わるまで受け続ける。
    let _dialogue = dialogue.map_or_else(Dialogue::start, Ok)?;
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
        // 戻せたときだけ、渡した割り込みの誤りがそのまま返る。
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
    config: Config,
    /// 書く `verified[].by`。
    by: String,
    docs: Vec<LoadedDoc>,
    graph: DocGraph,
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
    let Conforming { docs, graph } = load::conforming(load::readable(loaded)?)?;
    Ok(Opened {
        config: prepared.config,
        by,
        docs,
        graph,
    })
}

/// 対話で item を選ばせ、人が記録すると選んだ item に確認を書き、終わるときにファイルごとにコミットする。
/// 画面は標準出力に、設定に無いキーの警告は標準エラーに、その場で出す。
pub fn interact(file: &ConfigFile, env: Environment<'_>) -> Result<Ending, InteractError> {
    let opened = open(file, env, &mut Used::default())?;
    freshness::readable(&opened.docs).map_err(VerifyError::from)?;
    // 警告を出せなくても対話はできるので、書き込みの失敗では止めない。
    let _ = io::stderr().write_all(missing_command_warnings(&opened.config).as_bytes());
    let dialogue = Dialogue::start().map_err(VerifyError::from)?;
    let mut records = Vec::new();
    let chosen = record_chosen(&dialogue, file, &opened, env.working_dir, &mut records);
    let (ending, mut errors) = match chosen {
        Ok(()) => (Ending::Finished, Vec::new()),
        Err(Stop::Ended(ending)) => (ending, Vec::new()),
        Err(Stop::Failed(error)) => (Ending::Finished, vec![error]),
    };
    for record in records {
        if let Err(error) = commit_record(&dialogue, file, record) {
            errors.push(error);
        }
    }
    if errors.is_empty() {
        Ok(ending)
    } else {
        Err(InteractError { errors })
    }
}

/// 対話を最後まで進めずに止めた理由。
enum Stop {
    Ended(Ending),
    Failed(VerifyError),
}

impl From<VerifyError> for Stop {
    fn from(error: VerifyError) -> Self {
        Self::Failed(error)
    }
}

impl From<DialogueError> for Stop {
    fn from(error: DialogueError) -> Self {
        Self::Failed(error.into())
    }
}

/// 対話で確認の対象にする item 1 つ。
struct Target<'a> {
    doc: &'a LoadedDoc,
    path: PathBuf,
    /// 設定ファイルのあるディレクトリからの相対パス。
    relative: PathBuf,
    /// 書けることを確かめたときの中身。
    original: String,
}

/// 書いた記録 1 つの、コミットするファイルとメッセージ。
struct Record {
    path: PathBuf,
    relative: PathBuf,
    message: String,
}

/// 設定に無いコマンドのキーごとの警告。
fn missing_command_warnings(config: &Config) -> String {
    let warnings = [
        (
            &config.viewer_command,
            "viewer_command; items are printed to stdout",
        ),
        (
            &config.editor_command,
            "editor_command; comments are left empty",
        ),
    ];
    let missing = warnings.iter().filter(|(command, _)| command.is_none());
    missing
        .map(|(_, rest)| format!("warning: the config file does not set {rest}\n"))
        .collect()
}

/// 対象を選ばせて順に表示し、記録すると選ばれたものを書いて `records` に足す。
fn record_chosen(
    dialogue: &Dialogue,
    file: &ConfigFile,
    opened: &Opened,
    working_dir: &Path,
    records: &mut Vec<Record>,
) -> Result<(), Stop> {
    let docs = choose_docs(dialogue, file, opened)?;
    if docs.is_empty() {
        dialogue.show(b"nothing to verify\n")?;
        return Ok(());
    }
    let targets = recordable(file, &docs, &opened.by)?;
    for (n, target) in targets.iter().enumerate() {
        let (id, name) = (&target.doc.doc.id, &target.doc.doc.name);
        let (count, relative) = (targets.len(), target.relative.display());
        let heading = format!("[{}/{count}] {id} {name}\n{relative}\n", n + 1);
        dialogue.show(heading.as_bytes())?;
        show_item(dialogue, &opened.config, target, working_dir)?;
        let questions = review_questions(&opened.docs, &target.doc.doc.type_id);
        dialogue.show(questions.as_bytes())?;
        match choose(
            dialogue,
            None,
            &["record", "next", "stop"].map(String::from),
        )? {
            0 => {
                // 確かめたことになるのは、記録すると選んだ時点までの中身である。
                let at = now();
                let comment = match &opened.config.editor_command {
                    Some(editor) => {
                        let relative = &target.relative;
                        match edited_comment(dialogue, editor, relative, &questions, working_dir)? {
                            Edited::Text(comment) => comment,
                            Edited::Interrupted => return Err(Stop::Ended(Ending::Interrupted)),
                        }
                    }
                    None => String::new(),
                };
                records.push(record(target, &opened.by, &at, &comment)?);
            }
            1 => {}
            // 残るのは stop だけである。
            _ => return Err(Stop::Ended(Ending::Finished)),
        }
    }
    Ok(())
}

/// item を設定のビューアで開く。ビューアの設定が無ければ、ファイルの中身をそのまま表示する。
fn show_item(
    dialogue: &Dialogue,
    config: &Config,
    target: &Target<'_>,
    working_dir: &Path,
) -> Result<(), Stop> {
    let Some(viewer) = &config.viewer_command else {
        let content = &target.original;
        let newline = if content.ends_with('\n') { "" } else { "\n" };
        return Ok(dialogue.show(format!("{content}{newline}").as_bytes())?);
    };
    match dialogue.view(viewer, &target.path, working_dir)? {
        Viewed::Closed => Ok(()),
        Viewed::Interrupted => Err(Stop::Ended(Ending::Interrupted)),
    }
}

/// 設定のエディタでコメントを受け、保存された文面をコメントに整えて返す。
fn edited_comment(
    dialogue: &Dialogue,
    editor: &CommandStage,
    relative: &Path,
    questions: &str,
    working_dir: &Path,
) -> Result<Edited, DialogueError> {
    let initial = initial_text(relative, questions);
    Ok(match dialogue.edit(editor, &initial, working_dir)? {
        Edited::Text(text) => Edited::Text(without_comment_lines(&text)),
        Edited::Interrupted => Edited::Interrupted,
    })
}

/// 選ばれた候補の位置を返す。入力の終わりと割り込みでは対話を止める。
fn choose(dialogue: &Dialogue, heading: Option<&str>, choices: &[String]) -> Result<usize, Stop> {
    match dialogue.choose(heading, choices)? {
        Answer::Chosen(position) => Ok(position),
        Answer::End => Err(Stop::Ended(Ending::Finished)),
        Answer::Interrupted => Err(Stop::Ended(Ending::Interrupted)),
    }
}

/// 起点の型と、根と枝か、一覧の item を選ばせ、確認の対象を表示する順に返す。
fn choose_docs<'a>(
    dialogue: &Dialogue,
    file: &ConfigFile,
    opened: &'a Opened,
) -> Result<Vec<&'a LoadedDoc>, Stop> {
    let Opened {
        config,
        docs,
        graph,
        ..
    } = opened;
    let confirmed = freshness::confirmed(config, docs, graph);
    let walk = Walk::new(
        docs,
        &freshness::propagating_edges(config, graph),
        &confirmed,
    );
    let types = ROOT_TYPES.map(String::from);
    let type_id = ROOT_TYPES[choose(dialogue, Some("Start from:"), &types)?];
    if type_id == builtin::SOLUTION {
        let roots = walk.roots();
        let root = match roots.as_slice() {
            [] => return Ok(Vec::new()),
            [only] => only,
            several => {
                let labels: Vec<String> = several.iter().map(|c| label(file, c)).collect();
                &several[choose(dialogue, Some("Choose a solution:"), &labels)?]
            }
        };
        return choose_branch(dialogue, file, &walk, root.doc);
    }
    let listed = walk.listed(type_id);
    if listed.is_empty() {
        return Ok(listed);
    }
    let labels = listed.iter().map(|doc| {
        // 一覧に出るのは、確認済みでない item だけである。
        let confirmed = false;
        label(file, &Candidate { doc, confirmed })
    });
    let labels: Vec<String> = std::iter::once("all".to_string()).chain(labels).collect();
    Ok(match choose(dialogue, Some("Items to verify:"), &labels)? {
        0 => listed,
        n => vec![listed[n - 1]],
    })
}

/// 根から子を 1 段ずつ選ばせて枝を決め、確認の対象を表示する順に返す。子の候補が無ければ、選ばせずにその item で決まる。
fn choose_branch<'a>(
    dialogue: &Dialogue,
    file: &ConfigFile,
    walk: &Walk<'a>,
    root: &'a LoadedDoc,
) -> Result<Vec<&'a LoadedDoc>, Stop> {
    let mut current = root;
    let mut path = vec![root.doc.id.as_str()];
    loop {
        let children = walk.children(&current.doc.id);
        if children.is_empty() {
            break;
        }
        let heading = format!("Current item: {} {}", current.doc.id, current.doc.name);
        let labels = children.iter().map(|c| label(file, c));
        let labels: Vec<String> = std::iter::once("this item".to_string())
            .chain(labels)
            .collect();
        match choose(dialogue, Some(&heading), &labels)? {
            0 => break,
            n => current = children[n - 1].doc,
        }
        path.push(&current.doc.id);
    }
    Ok(walk.targets(&path))
}

/// 候補の item の表示。確認済みの item には印を付ける。
fn label(file: &ConfigFile, candidate: &Candidate<'_>) -> String {
    let doc = candidate.doc;
    let path = contract::file_of(doc, file);
    let mark = if candidate.confirmed {
        " [verified]"
    } else {
        ""
    };
    format!("{} {} ({}){mark}", doc.doc.id, doc.doc.name, path.display())
}

/// すべての item に `by` の確認を書けることと、未コミットの変更が無いことを確かめる。`docs` は 1 つ以上で渡す。
fn recordable<'a>(
    file: &ConfigFile,
    docs: &[&'a LoadedDoc],
    by: &str,
) -> Result<Vec<Target<'a>>, VerifyError> {
    let (mut targets, mut items) = (Vec::new(), Vec::new());
    for &doc in docs {
        let path = path_of(doc);
        let original = read(&path)?;
        if let Err(error) = recorded(doc, &original, by, &now()) {
            items.extend(error.items);
        }
        targets.push(Target {
            doc,
            relative: contract::file_of(doc, file),
            path,
            original,
        });
    }
    if !items.is_empty() {
        return Err(UnrecordableError { items }.into());
    }
    let files: Vec<PathBuf> = targets.iter().map(|t| t.relative.clone()).collect();
    let paths = git::uncommitted(&file.dir, &files)?;
    if !paths.is_empty() {
        return Err(UncommittedError { paths }.into());
    }
    Ok(targets)
}

/// `at` の時刻の確認をファイルに書く。コミットはしない。
fn record(target: &Target<'_>, by: &str, at: &str, comment: &str) -> Result<Record, VerifyError> {
    let Target {
        doc,
        path,
        relative,
        original,
    } = target;
    if read(path)? != *original {
        return Err(VerifyError::Changed { path: path.clone() });
    }
    write(path, &recorded(doc, original, by, at)?, original)?;
    Ok(Record {
        path: path.clone(),
        relative: relative.clone(),
        message: message(doc, comment),
    })
}

/// 記録したファイルをコミットして、そのことを表示する。失敗しても、書いた記録は残す。
fn commit_record(
    dialogue: &Dialogue,
    file: &ConfigFile,
    record: Record,
) -> Result<(), VerifyError> {
    let Record {
        path,
        relative,
        message,
    } = record;
    commit(&file.dir, &relative, &message)
        .map_err(|source| VerifyError::Commit { path, source })?;
    dialogue.show(format!("committed {}\n", relative.display()).as_bytes())?;
    Ok(())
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

/// 引数かファイルで渡されたコメントを読み、前後の空行を除いて返す。エディタで受けるコメントは、まだ無いので空になる。
fn comment(source: CommentSource<'_>, working_dir: &Path) -> Result<String, VerifyError> {
    let text = match source {
        CommentSource::None | CommentSource::Editor => String::new(),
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

/// エディタの初期の文面。item のパスと、表示した確認の問いを、コメントに含めない `#` の行として載せる。
fn initial_text(relative: &Path, questions: &str) -> String {
    let mut text = format!("\n# {}\n", relative.display());
    if !questions.is_empty() {
        text.push_str("#\n");
    }
    for line in questions.lines() {
        let space = if line.is_empty() { "" } else { " " };
        text.push_str(&format!("#{space}{line}\n"));
    }
    text
}

/// エディタの文面から、`#` で始まる行と前後の空行を除く。
fn without_comment_lines(text: &str) -> String {
    let lines = text.split_inclusive('\n');
    let kept: String = lines.filter(|line| !line.starts_with('#')).collect();
    without_outer_blank_lines(&kept).to_string()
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

    #[test]
    fn initial_text_holds_the_path_and_the_questions_as_comment_lines() {
        let path = Path::new("docs/a.md");
        for (questions, expected) in [
            ("", "\n# docs/a.md\n"),
            (
                "Review questions: x\n\n- a\n  # b\n\n",
                "\n# docs/a.md\n#\n# Review questions: x\n#\n# - a\n#   # b\n#\n",
            ),
        ] {
            let text = initial_text(path, questions);

            assert_eq!(text, expected);
            assert_eq!(without_comment_lines(&text), "");
        }
    }

    #[test]
    fn comment_lines_and_outer_blank_lines_are_removed_from_the_edited_text() {
        for (text, expected) in [
            ("", ""),
            ("#", ""),
            ("\n# a\n \n#\n", ""),
            ("a\n#b\nc", "a\nc"),
            (
                "\n# a\n\n b \n\n # c\nd # e\n\n# f\n\n",
                " b \n\n # c\nd # e",
            ),
            ("# a\r\n\r\nb\r\n# c\r\nd\r\n", "b\r\nd"),
        ] {
            assert_eq!(without_comment_lines(text), expected, "{text:?}");
        }
    }
}
