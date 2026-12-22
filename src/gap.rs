//! サブコマンド `gap`。つながりの欠けをすべて失敗の指摘にし、欠けに数えない一覧と到達率を情報として返す。

use crate::builtin::{QUALITY, REQUIREMENT, TEST_PLAN};
use crate::config::ConfigFile;
use crate::contract::{
    self,
    connection::{self, Reach, Summary},
};
use crate::generate::{self, GenerateError};
use crate::load::{self, LoadError, LoadedDoc, UnreadableError, ViolationError};
use crate::outturn::{GapInfo, ListedDocument, ReachRate, ResultItem, Strength};

/// 設定かモデルか item を読めないか、グラフが sara check の項目に違反している。
#[derive(Debug, thiserror::Error)]
pub enum GapError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    #[error(transparent)]
    Violation(#[from] ViolationError),
}

/// 欠けの item と、情報の一覧と到達率。
#[derive(Debug, Clone, PartialEq)]
pub struct Gaps {
    pub items: Vec<ResultItem>,
    pub info: GapInfo,
}

/// 設定から組み立てたモデルで item を読み、つながりの欠けと、情報の一覧と到達率を返す。
pub fn run(file: &ConfigFile) -> Result<Gaps, GapError> {
    let prepared = generate::prepare(file)?;
    let loaded = load::load(&prepared.model_yaml, &file.path, &prepared.roots())?;
    let conforming = load::conforming(load::readable(loaded)?)?;
    let (docs, graph) = (&conforming.docs, &conforming.graph);
    let items = connection::violations(&prepared.config, docs, graph)
        .into_iter()
        .filter_map(|violation| violation.into_item(file, Strength::Failure))
        .collect();
    let info = info_of(file, &connection::summary(docs, graph));
    Ok(Gaps { items, info })
}

fn info_of(file: &ConfigFile, summary: &Summary) -> GapInfo {
    let listed = |docs: &[&LoadedDoc]| {
        docs.iter()
            .map(|d| ListedDocument {
                id: d.doc.id.clone(),
                name: d.doc.name.clone(),
                file: contract::file_of(d, file),
            })
            .collect()
    };
    let rate = |type_id: &'static str, reach: Reach| ReachRate {
        type_id,
        total: reach.total,
        reached: reach.reached,
        ratio: reach.ratio(),
    };
    GapInfo {
        exempt: listed(&summary.exempt),
        exempt_quality: listed(&summary.exempt_quality),
        human_judgement: listed(&summary.human_judgement),
        reach: vec![
            rate(REQUIREMENT, summary.requirement),
            rate(TEST_PLAN, summary.test_plan),
            rate(QUALITY, summary.quality),
        ],
    }
}
