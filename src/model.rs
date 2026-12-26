//! サブコマンド `model`。設定から model.yaml と sara.toml を生成し、設定ファイルのあるディレクトリに書く。
//! `--check` では書かずに、生成した内容と違うファイルと無いファイルを報告する。

use std::io;
use std::path::{Path, PathBuf};

use crate::config::ConfigFile;
use crate::generate::{self, GenerateError, Generated, MODEL_FILE, SARA_TOML_FILE};
use crate::outturn::{Change, ResultItem, Strength};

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
                return Ok(ResultItem::outdated_file(
                    p.name,
                    p.change,
                    Strength::Failure,
                ));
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

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn generated() -> Generated {
        Generated {
            model_yaml: "model\n".to_string(),
            sara_toml: "toml\n".to_string(),
        }
    }

    #[test]
    fn plan_lists_only_missing_and_differing_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(MODEL_FILE), "model\n").unwrap();

        let planned = plan(dir.path(), generated()).unwrap();
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].name, PathBuf::from(SARA_TOML_FILE));
        assert_eq!(planned[0].change, Change::Add);

        fs::write(dir.path().join(SARA_TOML_FILE), "old\n").unwrap();
        let planned = plan(dir.path(), generated()).unwrap();
        assert_eq!(planned[0].change, Change::Modify);
        fs::write(dir.path().join(SARA_TOML_FILE), "toml\n").unwrap();
        assert!(plan(dir.path(), generated()).unwrap().is_empty());
    }

    #[test]
    fn plan_compares_bytes() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(MODEL_FILE), "model").unwrap();
        fs::write(dir.path().join(SARA_TOML_FILE), b"toml\xff\n").unwrap();

        let planned = plan(dir.path(), generated()).unwrap();

        let changes: Vec<Change> = planned.iter().map(|p| p.change).collect();
        assert_eq!(changes, [Change::Modify, Change::Modify]);
    }

    #[test]
    fn plan_fails_on_unreadable_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(MODEL_FILE)).unwrap();

        let error = plan(dir.path(), generated()).err().unwrap();

        assert!(matches!(error, ModelCommandError::Read { .. }), "{error:?}");
    }

    #[test]
    fn apply_writes_or_reports_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let planned = || {
            vec![Planned {
                name: PathBuf::from(MODEL_FILE),
                path: dir.path().join(MODEL_FILE),
                content: "model\n".to_string(),
                change: Change::Add,
            }]
        };

        let checked = apply(planned(), true).unwrap();
        assert!(!dir.path().join(MODEL_FILE).exists());
        assert_eq!(checked[0].kind, "outdated_file");

        let written = apply(planned(), false).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join(MODEL_FILE)).unwrap(),
            "model\n"
        );
        assert_eq!(
            written[0],
            ResultItem::file(PathBuf::from(MODEL_FILE), Change::Add)
        );
    }
}
