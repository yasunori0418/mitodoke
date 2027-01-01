//! サブコマンド `init`。作業ディレクトリか `--config` のパスに、初期の mitodoke.yaml を書く。
//! すでに何かがあるパスには書かない。

use std::fs::{self, File, OpenOptions};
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

# The command that prints your identifier for human:<id>. It runs without a shell, in the working
# directory. List more stages to pipe the output of each stage into the next one.
# human_id_command:
#   - command: gh
#     args: [api, user, --jq, .login]

# The command that shows an item in the dialogue of verify. It runs without a shell, in the working
# directory, with the path of the item file as its last argument. Without it, the file is printed.
# viewer_command:
#   command: less
#   args: [-R]

# The command that opens an editor for the comment of a verification. It runs like viewer_command, but
# its last argument is the path of a temporary file that holds the comment.
# editor_command:
#   command: vi

# Quality characteristics that need no risk. Each entry gives one characteristic and the reason
# that it is out of scope.
# quality_characteristic_exclusions:
#   - quality_characteristic: safety
#     reason: The product does not control anything that can harm people or property.

# The strength of an inspection of check: failure or report. Inspections not listed here keep
# their default. Files that cannot be read always fail.
# inspection_strengths:
#   unmitigated_risk: failure

# Commands that list the test assets. Each line of their output is an asset identifier, a kind and a
# test name, separated by tabs. They run without a shell, in the directory of this file. Each command
# is a list of stages, piped like those of human_id_command.
# test_asset_commands:
#   - - command: list-tests
#       args: [--format, tsv]

# Files that list more test assets, in the same form. The paths are relative to this file.
# test_asset_files:
#   - docs/manual-tests.tsv

# Listed test assets that need no test case. Each entry gives one asset identifier and the reason.
# test_asset_exclusions:
#   - resource: tests/common/mod.rs
#     reason: Helpers shared by the tests. It holds no test of its own.

# Lines that start with one of these strings do not count as a change of the body when an item is
# checked for a change without an update of its generated.at.
# generated_update_excluded_prefixes:
#   - "- Status:"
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
    write_new(path, |file| file.write_all(TEMPLATE.as_bytes()))
}

/// ファイルを新しく作って `write` で書く。書けなければ作ったファイルを消し、書き込みの誤りを返す。
fn write_new(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<(), TemplateError> {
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
    write(&mut file).map_err(|source| {
        // 消せなくても、返すのは書き込みの誤りにする。
        let _ = fs::remove_file(path);
        TemplateError::Write {
            path: path.to_path_buf(),
            source,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outturn::Strength;
    use crate::{builtin, generate};

    #[test]
    fn write_template_refuses_any_existing_entry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(config::FILE_NAME);
        write_template(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), TEMPLATE);

        fs::write(&path, "kept\n").unwrap();
        assert!(matches!(
            write_template(&path),
            Err(TemplateError::Exists { .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), "kept\n");
        let link = dir.path().join("link.yaml");
        std::os::unix::fs::symlink(dir.path().join("missing"), &link).unwrap();
        assert!(matches!(
            write_template(&link),
            Err(TemplateError::Exists { .. })
        ));
        let nested = dir.path().join("no/mitodoke.yaml");
        assert!(matches!(
            write_template(&nested),
            Err(TemplateError::Write { source, .. }) if source.kind() == io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn failed_write_removes_the_created_file_and_keeps_the_first_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(config::FILE_NAME);

        let partial = write_new(&path, |file| {
            file.write_all(b"locations:\n")?;
            Err(io::Error::from(io::ErrorKind::StorageFull))
        });

        assert!(matches!(
            partial,
            Err(TemplateError::Write { path: p, source })
                if p == path && source.kind() == io::ErrorKind::StorageFull
        ));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);

        // 先に消しておき、失敗のあとの削除も失敗させる。
        let unremovable = write_new(&path, |_| {
            fs::remove_file(&path)?;
            Err(io::Error::from(io::ErrorKind::StorageFull))
        });

        assert!(matches!(
            unremovable,
            Err(TemplateError::Write { source, .. }) if source.kind() == io::ErrorKind::StorageFull
        ));
        write_template(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), TEMPLATE);
    }

    #[test]
    fn template_is_read_and_generated_without_edits() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(config::FILE_NAME), TEMPLATE).unwrap();
        let file = config::locate(dir.path(), None).unwrap();

        let generated = generate::generate(&file).unwrap();
        let config = config::read(&file).unwrap();

        assert!(generated.model_yaml.starts_with(generate::HEADER));
        assert!(generated.sara_toml.contains("paths = [\"docs\"]"));
        assert_eq!(config.test_categories, ["general"]);
        assert_eq!(config.stale_after_days["solution"], 90);
        assert!(config.sections.is_empty());
        assert!(config.term_languages.is_empty());
        assert_eq!(config.risk_matrix, None);
        assert!(config.propagating_relations.is_empty());
        assert!(config.custom.item_types.is_empty() && config.custom.additions.is_empty());
    }

    #[test]
    fn template_places_every_builtin_type_under_docs_with_english_titles() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(config::FILE_NAME), TEMPLATE).unwrap();
        let config = config::read(&config::locate(dir.path(), None).unwrap()).unwrap();

        let located: Vec<(&str, &str, &str)> = config
            .locations
            .iter()
            .map(|(t, l)| (t.as_str(), l.path.to_str().unwrap(), l.title.as_str()))
            .collect();
        assert_eq!(
            located,
            [
                ("adr", "docs/adr", "Architecture decision records"),
                ("design", "docs/design", "Design"),
                ("infrastructure", "docs/infrastructure", "Infrastructure"),
                ("quality", "docs/quality", "Quality"),
                ("requirement", "docs/requirements", "Requirements"),
                ("risk", "docs/risks", "Risks"),
                ("solution", "docs/solution", "Solution"),
                ("test_plan", "docs/test-plan", "Test plan"),
                (
                    "ubiquitous_term",
                    "docs/ubiquitous-language",
                    "Ubiquitous language"
                ),
                ("use_case", "docs/use-cases", "Use cases"),
            ]
        );
        assert_eq!(
            located.len(),
            builtin::TYPES.len() - builtin::FIXED_LOCATION_TYPES.len()
        );
    }

    /// 例の行のコメントの印を外す。例の行は、キーで始まる行と字下げで始まる行である。
    fn uncomment(text: &str) -> String {
        text.lines()
            .map(|line| {
                let Some(rest) = line.strip_prefix("# ") else {
                    return line;
                };
                let key = rest.split_once(':').is_some_and(|(k, _)| {
                    !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                });
                if key || rest.starts_with(' ') {
                    rest
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn commented_examples_are_valid_when_uncommented() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(config::FILE_NAME), uncomment(TEMPLATE)).unwrap();
        let file = config::locate(dir.path(), None).unwrap();

        generate::generate(&file).unwrap();
        let config = config::read(&file).unwrap();

        assert_eq!(config.sections["requirement"][0].value, "commands");
        assert_eq!(config.term_languages, ["ja"]);
        let rows = &config.risk_matrix.as_ref().unwrap().rows;
        assert_eq!(rows.len(), 9);
        assert!(
            builtin::DEFAULT_RISK_MATRIX
                .iter()
                .zip(rows)
                .all(|(d, r)| d[..] == r[..])
        );
        assert_eq!(config.custom.additions[0].type_id, "infrastructure");
        assert_eq!(config.propagating_relations, ["implements"]);
        assert_eq!(config.human_id_command[0].command, "gh");
        assert_eq!(
            config.human_id_command[0].args,
            ["api", "user", "--jq", ".login"]
        );
        let viewer = config.viewer_command.unwrap();
        assert_eq!(
            (viewer.command.as_str(), &viewer.args[..]),
            ("less", &["-R".to_string()][..])
        );
        let editor = config.editor_command.unwrap();
        assert_eq!((editor.command.as_str(), &editor.args[..]), ("vi", &[][..]));
        assert_eq!(
            config.quality_characteristic_exclusions[0].quality_characteristic,
            "safety"
        );
        assert_eq!(
            config.inspection_strengths["unmitigated_risk"],
            Strength::Failure
        );
        assert_eq!(config.test_asset_commands[0][0].command, "list-tests");
        assert_eq!(config.test_asset_commands[0][0].args, ["--format", "tsv"]);
        assert_eq!(
            config.test_asset_files,
            [Path::new("docs/manual-tests.tsv")]
        );
        assert_eq!(
            config.test_asset_exclusions[0].resource,
            "tests/common/mod.rs"
        );
        assert_eq!(config.generated_update_excluded_prefixes, ["- Status:"]);
    }
}
