//! サブコマンド `fresh`。見直しの義務の契約に反する item をすべて失敗の指摘にする。

use crate::config::ConfigFile;
use crate::contract::freshness::{self, UnreadableStampsError};
use crate::contract::generated_update::{
    self, BASE_SUFFIXES, GeneratedUpdateError, UnreadableDesignsError,
};
use crate::generate::{self, GenerateError};
use crate::git::{self, GitError};
use crate::load::{self, LoadError, UnreadableError, ViolationError};
use crate::outturn::{FreshInfo, ResultItem, Strength};
use crate::time::Timestamp;

/// 設定かモデルか item を読めないか、グラフが sara check の項目に違反しているか、有効な item の時刻を読めないか、
/// 基準のリビジョンと比べられない。
#[derive(Debug, thiserror::Error)]
pub enum FreshError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    #[error(transparent)]
    Violation(#[from] ViolationError),
    #[error(transparent)]
    Stamps(#[from] UnreadableStampsError),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    GeneratedUpdate(#[from] GeneratedUpdateError),
    #[error(transparent)]
    Designs(#[from] UnreadableDesignsError),
}

/// 見直しが要る item と、更新漏れを検査しなかったことの記録。
#[derive(Debug, Clone, PartialEq)]
pub struct Freshness {
    pub items: Vec<ResultItem>,
    pub info: FreshInfo,
}

/// 設定から組み立てたモデルで item を読み、有効な item の時刻を確かめてから、見直しが要る item を返す。
/// `now` より前の `stale_after` を期限切れにする。更新漏れは、基準のリビジョン `base` を渡したときだけ検査する。
pub fn run(
    file: &ConfigFile,
    now: &Timestamp,
    base: Option<&str>,
) -> Result<Freshness, FreshError> {
    let prepared = generate::prepare(file)?;
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let conforming = load::conforming(load::readable(loaded)?)?;
    let (config, docs) = (&prepared.config, &conforming.docs);
    freshness::readable(docs)?;
    let mut violations = freshness::stale_violations(config, docs, &conforming.graph);
    if let Some(revision) = base {
        let commit = git::merge_base(&file.dir, revision)?;
        let base = git::read_base(&file.dir, &commit, &BASE_SUFFIXES)?;
        let update = generated_update::violations(file, config, docs, &base)?;
        violations.extend(update.readable()?);
    }
    violations.extend(freshness::item_violations(config, docs, now));
    let items = violations
        .into_iter()
        .filter_map(|violation| violation.into_item(file, Strength::Failure))
        .collect();
    let info = FreshInfo {
        generated_update_check_skipped: base.is_none(),
    };
    Ok(Freshness { items, info })
}
