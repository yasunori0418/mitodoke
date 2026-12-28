//! 設定の出どころ（列挙のコマンドと一覧のファイル）を読み、テスト資産の一覧を作る。
//! 除外は当てず、重複は出どころの列に残して呼ぶ側に任せる。

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::command::{self, CommandError};
use crate::config::{Config, ConfigFile};

/// テスト資産 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAsset {
    /// 資産識別子。書かれたままの文字列で、パスとして解釈しない。
    pub resource: String,
    pub kind: String,
    /// テスト名。出た順に並び、空のテスト名は空の文字列で持つ。
    pub tests: Vec<String>,
    /// 資産が出た出どころ。読んだ順に重なりなく並び、2 つ以上なら重複である。
    pub sources: Vec<Source>,
}

/// 一覧の出どころ。`index` は設定の列の中の位置で、0 から数える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// `command` は先頭の段のコマンド。
    Command { index: usize, command: String },
    /// `path` は絶対パス。
    File { index: usize, path: PathBuf },
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command { index, command } => {
                write!(f, "test_asset_commands[{index}] (`{command}`)")
            }
            Self::File { index, path } => {
                write!(f, "test_asset_files[{index}] ({})", path.display())
            }
        }
    }
}

/// 一覧を作れなかった理由。見つけた誤りをすべて持つ。
#[derive(Debug, thiserror::Error)]
#[error("cannot build the test asset inventory: {} problems", problems.len())]
pub struct InventoryError {
    /// 読んだ順に並び、種別の食い違いは最後に並ぶ。
    pub problems: Vec<InventoryProblem>,
}

/// 一覧を作れなくした誤り 1 つ。`line` は長さ 0 の行も数えた、1 からの行番号である。
#[derive(Debug, thiserror::Error)]
pub enum InventoryProblem {
    #[error("{source_at}: {error}")]
    Command {
        source_at: Source,
        error: CommandError,
    },
    #[error("{source_at}: cannot be read: {error}")]
    Read { source_at: Source, error: io::Error },
    #[error("{source_at}: is not UTF-8")]
    NotUtf8 { source_at: Source },
    #[error("{source_at} line {line}: has {count} columns, not 3")]
    Columns {
        source_at: Source,
        line: usize,
        count: usize,
    },
    #[error("{source_at} line {line}: has an empty asset identifier")]
    EmptyResource { source_at: Source, line: usize },
    #[error("{source_at} line {line}: has an empty kind")]
    EmptyKind { source_at: Source, line: usize },
    /// 同じ資産識別子の、読んだ順で最初の行と種別が違う。
    #[error(
        "{source_at} line {line}: gives `{resource}` the kind `{kind}`, \
         but {first_at} line {first_line} gives `{first_kind}`"
    )]
    KindMismatch {
        source_at: Source,
        line: usize,
        resource: String,
        kind: String,
        first_kind: String,
        first_at: Source,
        first_line: usize,
    },
}

/// すべての出どころを設定の順に 1 回ずつ読み、除外を当てる前の一覧を資産識別子の順に返す。
/// 作業ディレクトリとパスの基点は、設定ファイルのあるディレクトリである。
pub fn read(file: &ConfigFile, config: &Config) -> Result<Vec<TestAsset>, InventoryError> {
    let commands = config.test_asset_commands.iter().enumerate();
    let commands = commands.map(|(index, stages)| {
        let command = stages.first().map(|stage| stage.command.clone());
        let source_at = Source::Command {
            index,
            command: command.unwrap_or_default(),
        };
        match command::run(stages, &file.dir) {
            Ok(content) => read_lines(&source_at, &content),
            Err(error) => (
                Vec::new(),
                vec![InventoryProblem::Command { source_at, error }],
            ),
        }
    });
    let files = config.test_asset_files.iter().enumerate();
    let files = files.map(|(index, path)| {
        let path = file.dir.join(path);
        let content = fs::read(&path);
        let source_at = Source::File { index, path };
        match content {
            Ok(content) => read_lines(&source_at, &content),
            Err(error) => (
                Vec::new(),
                vec![InventoryProblem::Read { source_at, error }],
            ),
        }
    });
    let (lines, problems): (Vec<_>, Vec<_>) = commands.chain(files).unzip();
    let (assets, mismatches) = merge(lines.into_iter().flatten());
    let mut problems: Vec<_> = problems.into_iter().flatten().collect();
    problems.extend(mismatches);
    if problems.is_empty() {
        Ok(assets)
    } else {
        Err(InventoryError { problems })
    }
}

/// 形の正しい行 1 つ。
struct Line {
    source_at: Source,
    number: usize,
    resource: String,
    kind: String,
    test: String,
}

/// 出どころ 1 つの中身を LF で行に分け、長さ 0 の行を飛ばして、正しい行と誤りに分ける。
/// 行は列の数、資産識別子、種別の順に確かめ、最初の誤りだけを挙げる。
fn read_lines(source_at: &Source, content: &[u8]) -> (Vec<Line>, Vec<InventoryProblem>) {
    let mut lines = Vec::new();
    let mut problems = Vec::new();
    let Ok(text) = std::str::from_utf8(content) else {
        let source_at = source_at.clone();
        return (lines, vec![InventoryProblem::NotUtf8 { source_at }]);
    };
    for (row, line) in text.split('\n').zip(1..) {
        if row.is_empty() {
            continue;
        }
        let source_at = source_at.clone();
        let columns: Vec<&str> = row.split('\t').collect();
        match columns[..] {
            ["", _, _] => problems.push(InventoryProblem::EmptyResource { source_at, line }),
            [_, "", _] => problems.push(InventoryProblem::EmptyKind { source_at, line }),
            [resource, kind, test] => lines.push(Line {
                source_at,
                number: line,
                resource: resource.to_string(),
                kind: kind.to_string(),
                test: test.to_string(),
            }),
            _ => problems.push(InventoryProblem::Columns {
                source_at,
                line,
                count: columns.len(),
            }),
        }
    }
    (lines, problems)
}

/// 行を資産ごとにまとめ、資産識別子の順の資産と、種別の食い違いを返す。種別は資産の最初の行と比べ、違う行ごとに誤りを 1 つ作る。
fn merge(lines: impl Iterator<Item = Line>) -> (Vec<TestAsset>, Vec<InventoryProblem>) {
    let mut mismatches = Vec::new();
    // 値は資産と、その最初の行の番号。最初の行の出どころは、資産の出どころの先頭である。
    let mut assets: BTreeMap<String, (TestAsset, usize)> = BTreeMap::new();
    for line in lines {
        let (asset, first_line) = assets.entry(line.resource.clone()).or_insert_with(|| {
            let asset = TestAsset {
                resource: line.resource.clone(),
                kind: line.kind.clone(),
                tests: Vec::new(),
                sources: vec![line.source_at.clone()],
            };
            (asset, line.number)
        });
        if asset.kind != line.kind {
            mismatches.push(InventoryProblem::KindMismatch {
                source_at: line.source_at,
                line: line.number,
                resource: line.resource,
                kind: line.kind,
                first_kind: asset.kind.clone(),
                first_at: asset.sources[0].clone(),
                first_line: *first_line,
            });
            continue;
        }
        asset.tests.push(line.test);
        if !asset.sources.contains(&line.source_at) {
            asset.sources.push(line.source_at);
        }
    }
    let assets = assets.into_values().map(|(asset, _)| asset).collect();
    (assets, mismatches)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::{config, init};

    /// `files` を置いた一時ディレクトリの初期の設定に `keys` を足し、一覧を読む。
    fn read_with(
        files: &[(&str, &[u8])],
        keys: &str,
    ) -> (tempfile::TempDir, Result<Vec<TestAsset>, InventoryError>) {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in files {
            fs::write(dir.path().join(name), content).unwrap();
        }
        init::run(dir.path(), None).unwrap();
        let file = config::locate(dir.path(), None).unwrap();
        let text = fs::read_to_string(&file.path).unwrap();
        fs::write(&file.path, format!("{text}\n{keys}")).unwrap();
        let config = config::read(&file).unwrap();
        let result = read(&file, &config);
        (dir, result)
    }

    /// `content` を中身にした一覧のファイル 1 つを読む。
    fn read_list(content: &str) -> (tempfile::TempDir, Result<Vec<TestAsset>, InventoryError>) {
        read_with(
            &[("list.tsv", content.as_bytes())],
            "test_asset_files: [list.tsv]\n",
        )
    }

    fn at_command(index: usize, command: &str) -> Source {
        Source::Command {
            index,
            command: command.to_string(),
        }
    }

    fn at_file(index: usize, dir: &Path, name: &str) -> Source {
        Source::File {
            index,
            path: dir.join(name),
        }
    }

    fn asset(resource: &str, kind: &str, tests: &[&str], sources: &[Source]) -> TestAsset {
        TestAsset {
            resource: resource.to_string(),
            kind: kind.to_string(),
            tests: tests.iter().map(|t| (*t).to_string()).collect(),
            sources: sources.to_vec(),
        }
    }

    /// 誤りの文の列。一時ディレクトリのパスは `<dir>` に置き換える。
    fn messages(dir: &Path, result: Result<Vec<TestAsset>, InventoryError>) -> Vec<String> {
        let dir = dir.to_str().unwrap();
        let problems = result.unwrap_err().problems;
        let texts = problems.iter().map(ToString::to_string);
        texts.map(|text| text.replace(dir, "<dir>")).collect()
    }

    #[test]
    fn lines_are_read_as_written_and_grouped_in_identifier_order() {
        let (dir, result) = read_list(concat!(
            "src/b.rs\tunit\tsecond\n",
            "\n",
            "src/b.rs\tunit\tfirst\n",
            "./src/b.rs\tmanual procedure\t\n",
            "# note\tcharter\ta b\r\n",
            "src/a.rs\tunit\tlast",
        ));

        let list = [at_file(0, dir.path(), "list.tsv")];
        assert_eq!(
            result.unwrap(),
            [
                asset("# note", "charter", &["a b\r"], &list),
                asset("./src/b.rs", "manual procedure", &[""], &list),
                asset("src/a.rs", "unit", &["last"], &list),
                asset("src/b.rs", "unit", &["second", "first"], &list),
            ]
        );
    }

    #[test]
    fn malformed_lines_report_their_first_problem_with_the_line_number() {
        for (line, problem) in [
            ("a\tunit", "has 2 columns, not 3"),
            ("# comment", "has 1 columns, not 3"),
            ("\r", "has 1 columns, not 3"),
            ("a\tunit\tx\ty", "has 4 columns, not 3"),
            ("\tunit", "has 2 columns, not 3"),
            ("\tunit\tx", "has an empty asset identifier"),
            ("\t\tx", "has an empty asset identifier"),
            ("a\t\tx", "has an empty kind"),
        ] {
            let (dir, result) = read_list(&format!("ok\tunit\tx\n\n{line}\n"));

            assert_eq!(
                messages(dir.path(), result),
                [format!(
                    "test_asset_files[0] (<dir>/list.tsv) line 3: {problem}"
                )],
                "{line:?}"
            );
        }
    }

    #[test]
    fn each_line_differing_from_the_first_kind_is_a_mismatch() {
        let (dir, result) = read_list("a\tunit\tx\na\tmanual\ty\na\tunit\tz\na\tcharter\tw\n");

        let list = "test_asset_files[0] (<dir>/list.tsv)";
        assert_eq!(
            messages(dir.path(), result),
            [
                format!(
                    "{list} line 2: gives `a` the kind `manual`, but {list} line 1 gives `unit`"
                ),
                format!(
                    "{list} line 4: gives `a` the kind `charter`, but {list} line 1 gives `unit`"
                ),
            ]
        );
    }

    #[test]
    fn failed_commands_are_named_with_their_source() {
        for (stages, message) in [
            (
                "{command: sh, args: [-c, exit 3]}",
                "test_asset_commands[0] (`sh`): `sh` exited with status 3",
            ),
            (
                "{command: printf, args: [a]}, {command: 'false'}",
                "test_asset_commands[0] (`printf`): `false` exited with status 1",
            ),
            (
                "{command: sh, args: [-c, kill -TERM $$]}, {command: cat}",
                "test_asset_commands[0] (`sh`): `sh` was terminated by signal 15",
            ),
            (
                "{command: printf, args: [a]}, {command: sh, args: [-c, kill -PIPE $$]}",
                "test_asset_commands[0] (`printf`): `sh` was terminated by signal 13",
            ),
        ] {
            let (dir, result) = read_with(&[], &format!("test_asset_commands: [[{stages}]]\n"));

            assert_eq!(messages(dir.path(), result), [message], "{stages}");
        }

        let keys = "test_asset_commands: [[{command: mitodoke-no-such-command}]]\n";
        let (_dir, result) = read_with(&[], keys);
        let problems = result.unwrap_err().problems;
        let [problem @ InventoryProblem::Command { error, .. }] = &problems[..] else {
            panic!("not one command problem: {problems:?}");
        };
        assert!(matches!(error, CommandError::Run { source, .. }
            if source.kind() == io::ErrorKind::NotFound));
        let start = "test_asset_commands[0] (`mitodoke-no-such-command`): \
                     cannot run `mitodoke-no-such-command`: ";
        assert!(problem.to_string().starts_with(start), "{problem}");
    }

    #[test]
    fn unreadable_files_keep_the_io_error_and_non_utf8_contents_are_rejected() {
        let (dir, result) = read_with(
            &[("bad.tsv", b"a\tunit\t\xff\nb\n")],
            "test_asset_commands: [[{command: printf, args: ['\\377']}]]\n\
             test_asset_files: [missing.tsv, bad.tsv, .]\n",
        );

        let problems = result.unwrap_err().problems;
        let [command, missing, bad, directory] = &problems[..] else {
            panic!("not four problems: {problems:?}");
        };
        assert_eq!(
            command.to_string(),
            "test_asset_commands[0] (`printf`): is not UTF-8"
        );
        assert!(matches!(missing, InventoryProblem::Read { error, .. }
            if error.kind() == io::ErrorKind::NotFound));
        let path = dir.path().display();
        let start = format!("test_asset_files[0] ({path}/missing.tsv): cannot be read: ");
        assert!(missing.to_string().starts_with(&start), "{missing}");
        assert_eq!(
            bad.to_string(),
            format!("test_asset_files[1] ({path}/bad.tsv): is not UTF-8")
        );
        assert!(matches!(directory, InventoryProblem::Read { error, .. }
            if error.kind() == io::ErrorKind::IsADirectory));
    }

    #[test]
    fn problems_of_all_sources_follow_reading_order_with_mismatches_last() {
        let (dir, result) = read_with(
            &[
                ("one.tsv", b"a\tmanual\tx\nb\n\n\tunit\tx\n"),
                ("two.tsv", b"c\t\tx\na\tcharter\tx\n"),
            ],
            "test_asset_commands:\n\
             \x20 - [{command: printf, args: ['a\\tunit\\tx\\nb\\n']}]\n\
             \x20 - [{command: 'false'}]\n\
             test_asset_files: [one.tsv, two.tsv]\n",
        );

        let error = result.unwrap_err();
        assert_eq!(
            error.to_string(),
            "cannot build the test asset inventory: 7 problems"
        );
        let printf = "test_asset_commands[0] (`printf`)";
        let one = "test_asset_files[0] (<dir>/one.tsv)";
        let two = "test_asset_files[1] (<dir>/two.tsv)";
        assert_eq!(
            messages(dir.path(), Err(error)),
            [
                format!("{printf} line 2: has 1 columns, not 3"),
                "test_asset_commands[1] (`false`): `false` exited with status 1".to_string(),
                format!("{one} line 2: has 1 columns, not 3"),
                format!("{one} line 4: has an empty asset identifier"),
                format!("{two} line 1: has an empty kind"),
                format!(
                    "{one} line 1: gives `a` the kind `manual`, but {printf} line 1 gives `unit`"
                ),
                format!(
                    "{two} line 2: gives `a` the kind `charter`, but {printf} line 1 gives `unit`"
                ),
            ]
        );
    }

    #[test]
    fn asset_listed_by_several_sources_keeps_each_source_once() {
        let print = r"[{command: printf, args: ['a\tunit\tx\na\tunit\ty\n']}]";
        let list: (&str, &[u8]) = ("list.tsv", b"a\tunit\tx\na\tunit\ty\n");
        let other: (&str, &[u8]) = ("other.tsv", b"a\tunit\tz\n");
        let sources_of = |keys: &str| {
            let (dir, result) = read_with(&[list, other], keys);
            let mut assets = result.unwrap();
            assert_eq!(assets.len(), 1, "{keys}");
            let asset = assets.remove(0);
            (dir, asset.tests, asset.sources)
        };

        let (dir, tests, sources) = sources_of("test_asset_files: [list.tsv]\n");
        assert_eq!(tests, ["x", "y"]);
        assert_eq!(sources, [at_file(0, dir.path(), "list.tsv")]);

        let (_dir, tests, sources) =
            sources_of(&format!("test_asset_commands: [{print}, {print}]\n"));
        assert_eq!(tests, ["x", "y", "x", "y"]);
        assert_eq!(sources, [at_command(0, "printf"), at_command(1, "printf")]);

        for second in ["list.tsv", "other.tsv"] {
            let (dir, _, sources) =
                sources_of(&format!("test_asset_files: [list.tsv, {second}]\n"));
            let expected = [
                at_file(0, dir.path(), "list.tsv"),
                at_file(1, dir.path(), second),
            ];
            assert_eq!(sources, expected);
        }

        let (dir, tests, sources) = sources_of(&format!(
            "test_asset_commands: [{print}]\ntest_asset_files: [other.tsv]\n"
        ));
        assert_eq!(tests, ["x", "y", "z"]);
        let expected = [at_command(0, "printf"), at_file(0, dir.path(), "other.tsv")];
        assert_eq!(sources, expected);
    }

    #[test]
    fn commands_and_files_are_based_on_the_config_directory() {
        let (dir, result) = read_with(
            &[("one.tsv", b"a\tunit\tx\n"), ("two.tsv", b"b\tunit\ty\n")],
            "test_asset_commands: [[{command: cat, args: [one.tsv]}]]\n\
             test_asset_files: [two.tsv]\n",
        );

        assert_eq!(
            result.unwrap(),
            [
                asset("a", "unit", &["x"], &[at_command(0, "cat")]),
                asset("b", "unit", &["y"], &[at_file(0, dir.path(), "two.tsv")]),
            ]
        );
    }

    #[test]
    fn no_configured_source_gives_an_empty_inventory() {
        let (_dir, result) = read_with(&[], "");

        assert_eq!(result.unwrap(), []);
    }
}
