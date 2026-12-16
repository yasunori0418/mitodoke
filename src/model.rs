//! サブコマンド `model`。設定から model.yaml と sara.toml を生成し、設定ファイルのあるディレクトリに書く。
//! `--check` では書かずに、生成した内容と違うファイルと無いファイルを報告する。

use std::io;
use std::path::{Path, PathBuf};

use crate::config::ConfigFile;
use crate::generate::{self, GenerateError, Generated, MODEL_FILE, SARA_TOML_FILE};
use crate::outturn::{Change, ResultItem};

/// 生成できないか、生成物のファイルを読み書きできない。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum ModelCommandError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error("cannot read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// 書くはずの変更 1 つ。
struct Planned {
    name: PathBuf,
    path: PathBuf,
    content: String,
    change: Change,
}

/// 生成し、`check` が偽なら違うファイルだけを書く。書いたファイルか差分のあるファイルを item にして返す。
pub fn run(file: &ConfigFile, check: bool) -> Result<Vec<ResultItem>, ModelCommandError> {
    generate::generate(file)
        .map_err(ModelCommandError::from)
        .and_then(|generated| plan(&file.dir, generated))
        .and_then(|planned| apply(planned, check))
}

/// 2 つの生成物を今のファイルと比べ、違うものと無いものだけを書くはずの変更にする。
fn plan(dir: &Path, generated: Generated) -> Result<Vec<Planned>, ModelCommandError> {
    let mut planned = Vec::new();
    for (name, content) in [
        (MODEL_FILE, generated.model_yaml),
        (SARA_TOML_FILE, generated.sara_toml),
    ] {
        let path = dir.join(name);
        if let Some(change) = change_of(&path, &content)? {
            planned.push(Planned {
                name: PathBuf::from(name),
                path,
                content,
                change,
            });
        }
    }
    Ok(planned)
}

/// 生成した内容をファイルに書くときの変更。同じ内容なら `None` を返す。比較はバイト列で行う。
fn change_of(path: &Path, content: &str) -> Result<Option<Change>, ModelCommandError> {
    match std::fs::read(path) {
        Ok(current) if current == content.as_bytes() => Ok(None),
        Ok(_) => Ok(Some(Change::Modify)),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(Some(Change::Add)),
        Err(source) => Err(ModelCommandError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// `check` なら差分の item にし、そうでなければ書いて書いたファイルの item にする。
fn apply(planned: Vec<Planned>, check: bool) -> Result<Vec<ResultItem>, ModelCommandError> {
    planned
        .into_iter()
        .map(|p| {
            if check {
                return Ok(ResultItem::outdated_file(p.name, p.change));
            }
            std::fs::write(&p.path, &p.content)
                .map(|()| ResultItem::file(p.name, p.change))
                .map_err(|source| ModelCommandError::Write {
                    path: p.path,
                    source,
                })
        })
        .collect()
}
