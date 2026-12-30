//! 契約のモジュール。契約は設定の宣言、読み込んだ item と辺、現在時刻を受けて違反の列を返し、強さを持たない。
//! 強さは呼ぶ側が決め、違反を結果の item にするときに渡す。

pub mod connection;
pub mod freshness;
pub mod frontmatter;
pub mod generated_update;
pub mod item;
pub mod link;
pub mod test_asset;
pub mod test_design;

use std::path::PathBuf;

use crate::config::ConfigFile;
use crate::frontmatter::Frontmatter;
use crate::load::LoadedDoc;
use crate::outturn::{Finding, ResultItem, Strength, Target, Upstream};

/// 契約に反したもの。
#[derive(Debug, Clone, PartialEq)]
pub enum Subject<'a> {
    Document(&'a LoadedDoc),
    /// 文書の ID で表せないファイルの絶対パス。
    File(PathBuf),
    /// 文書の ID を持たない値。
    Value(&'static str),
    /// テスト資産の資産識別子。
    TestAsset(String),
}

/// 1 つの対象が 1 つの契約に反したこと。
#[derive(Debug, Clone, PartialEq)]
pub struct Violation<'a> {
    pub contract: &'static str,
    pub subject: Subject<'a>,
    pub message: String,
    /// 再確認待ちの違反に添える、基準時刻より新しい上流。ほかの契約では空にする。
    pub upstreams: Vec<Upstream>,
}

impl Violation<'_> {
    /// 渡された強さの指摘を持つ結果の item にする。
    pub fn into_item(self, file: &ConfigFile, strength: Strength) -> Option<ResultItem> {
        let target = match self.subject {
            Subject::Document(doc) => Target::Document {
                id: doc.doc.id.clone(),
                name: doc.doc.name.clone(),
                file: file_of(doc, file),
            },
            Subject::File(path) => Target::File {
                path: file.relative(&path).unwrap_or(path),
            },
            Subject::Value(value) => Target::Value {
                value: value.to_string(),
            },
            Subject::TestAsset(resource) => Target::Value { value: resource },
        };
        let finding = Finding {
            strength,
            message: self.message,
        };
        let item = ResultItem::contract(self.contract, target, vec![finding])?;
        Some(ResultItem {
            upstreams: self.upstreams,
            ..item
        })
    }
}

/// 文書ごとの指摘の文を、契約の違反にして文書の順に返す。frontmatter を読めなかった文書は、
/// 読み飛ばしとして報告されるので調べない。
fn readable_document_violations<'a>(
    contract: &'static str,
    docs: &'a [LoadedDoc],
    messages: impl Fn(&'a LoadedDoc, &'a Frontmatter) -> Vec<String>,
) -> Vec<Violation<'a>> {
    docs.iter()
        .filter_map(|doc| Some((doc, doc.frontmatter.as_ref()?)))
        .flat_map(|(doc, fm)| {
            messages(doc, fm).into_iter().map(move |message| Violation {
                contract,
                subject: Subject::Document(doc),
                message,
                upstreams: Vec::new(),
            })
        })
        .collect()
}

/// 文書のファイルの、設定ファイルのあるディレクトリからの相対パス。その外の文書は絶対パスのままにする。
pub fn file_of(doc: &LoadedDoc, file: &ConfigFile) -> PathBuf {
    let path = doc.doc.root.join(&doc.doc.path);
    file.relative(&path).unwrap_or(path)
}
