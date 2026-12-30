//! サブコマンド `fresh`。見直しの義務の契約に反する item をすべて失敗の指摘にする。

use crate::config::ConfigFile;
use crate::contract::freshness::{self, UnreadableStampsError};
use crate::generate::{self, GenerateError};
use crate::load::{self, LoadError, UnreadableError, ViolationError};
use crate::outturn::{FreshInfo, ResultItem, Strength};
use crate::time::Timestamp;

/// 設定かモデルか item を読めないか、グラフが sara check の項目に違反しているか、有効な item の時刻を読めない。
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
}

/// 見直しが要る item と、更新漏れを検査しなかったことの記録。
#[derive(Debug, Clone, PartialEq)]
pub struct Freshness {
    pub items: Vec<ResultItem>,
    pub info: FreshInfo,
}

/// 設定から組み立てたモデルで item を読み、有効な item の時刻を確かめてから、見直しが要る item を返す。
/// `now` より前の `stale_after` を期限切れにする。
pub fn run(file: &ConfigFile, now: &Timestamp) -> Result<Freshness, FreshError> {
    let prepared = generate::prepare(file)?;
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let conforming = load::conforming(load::readable(loaded)?)?;
    let (config, docs) = (&prepared.config, &conforming.docs);
    freshness::readable(docs)?;
    let mut violations = freshness::stale_violations(config, docs, &conforming.graph);
    violations.extend(freshness::item_violations(config, docs, now));
    let items = violations
        .into_iter()
        .filter_map(|violation| violation.into_item(file, Strength::Failure))
        .collect();
    let info = FreshInfo {
        generated_update_check_skipped: true,
    };
    Ok(Freshness { items, info })
}
