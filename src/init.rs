//! サブコマンド `init`。作業ディレクトリか `--config` のパスに、初期の mitodoke.yaml を書く。
//! すでに何かがあるパスには書かない。

use std::fs::OpenOptions;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::config;
use crate::outturn::{Change, ResultItem};

/// `init` が書く設定ファイルの内容。書き換えずに `model` が読める。
pub const TEMPLATE: &str = r#"# mitodoke configuration. Run `mitodoke model` to generate model.yaml and sara.toml from this file.

# Where the items of each type live, relative to this file, and the title of the index.md there.
locations:
  solution:
    path: docs/solution
    title: Solution
  use_case:
    path: docs/use-cases
    title: Use cases
  requirement:
    path: docs/requirements
    title: Requirements
  design:
    path: docs/design
    title: Design
  quality:
    path: docs/quality
    title: Quality
  test_plan:
    path: docs/test-plan
    title: Test plan
  infrastructure:
    path: docs/infrastructure
    title: Infrastructure
  risk:
    path: docs/risks
    title: Risks
  adr:
    path: docs/adr
    title: Architecture decision records
  ubiquitous_term:
    path: docs/ubiquitous-language
    title: Ubiquitous language

# Test categories. Test conditions and test cases live in docs/test/<category>/.
# The section of a risk is one of these categories.
test_categories:
  - general

# Days from the start of an item to its stale_after, by type.
stale_after_days:
  solution: 90

# Section values of each type and the heading of each section in index.md.
# sections:
#   requirement:
#     - value: commands
#       heading: Commands

# Languages of the extra name fields of ubiquitous_term (name_<language>).
# term_languages:
#   - ja

# The table that derives the level of a risk from its score axes. Without it, this table is used.
# risk_matrix:
#   axes: [likelihood, impact]
#   rows:
#     - [high, high, high]
#     - [high, medium, high]
#     - [high, low, medium]
#     - [medium, high, high]
#     - [medium, medium, medium]
#     - [medium, low, low]
#     - [low, high, medium]
#     - [low, medium, low]
#     - [low, low, low]

# Custom types, relations and fields, written as in the model.yaml of sara.
# An entry with the id of a built-in type adds fields and relations to that type.
# custom:
#   item_types:
#     - id: infrastructure
#       fields:
#         - name: dod
#           display_name: Definition of Done
#           field_type: !list text
#   relations:
#     - id: implements
#       display_name: Implements
#       inverse: is_implemented_by
#       direction: upstream
#       primary: true
#     - id: is_implemented_by
#       display_name: Is implemented by
#       inverse: implements
#       direction: downstream
#       primary: false

# Custom relations along which staleness propagates. Each must be an upstream relation in custom.
# propagating_relations:
#   - implements
"#;

/// 初期の設定ファイルを書けない。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    /// 書く先にファイル・ディレクトリ・シンボリックリンクのどれかがある。
    #[error("{} already exists; init does not overwrite it", path.display())]
    Exists { path: PathBuf },
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// 初期の設定ファイルを書き、書いたファイルの item を返す。
pub fn run(working_dir: &Path, config: Option<&Path>) -> Result<Vec<ResultItem>, TemplateError> {
    let path = config::path_of(working_dir, config);
    write_template(&path).map(|()| {
        let name = path.file_name().map(PathBuf::from).unwrap_or_default();
        vec![ResultItem::file(name, Change::Add)]
    })
}

fn write_template(path: &Path) -> Result<(), TemplateError> {
    if path.symlink_metadata().is_ok() {
        return Err(TemplateError::Exists {
            path: path.to_path_buf(),
        });
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|source| match source.kind() {
            io::ErrorKind::AlreadyExists => TemplateError::Exists {
                path: path.to_path_buf(),
            },
            _ => TemplateError::Write {
                path: path.to_path_buf(),
                source,
            },
        })?;
    file.write_all(TEMPLATE.as_bytes())
        .map_err(|source| TemplateError::Write {
            path: path.to_path_buf(),
            source,
        })
}
