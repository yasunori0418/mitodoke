//! サブコマンド `index` の受け入れテスト。ビルドしたバイナリを fixture の写しで実行する。

#[allow(dead_code, reason = "this file uses no pseudo-terminal helpers")]
mod common;

use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use common::{BIN, Run, fixture, mitodoke};
use serde_json::Value;

/// fixture が生成する index.md のすべて。設定ファイルのあるディレクトリからの相対パスの順に並べる。
const GENERATED: [&str; 15] = [
    "docs/adr/index.md",
    "docs/design/index.md",
    "docs/infrastructure/index.md",
    "docs/quality/index.md",
    "docs/requirements/index.md",
    "docs/risks/index.md",
    "docs/solution/index.md",
    "docs/specs/index.md",
    "docs/test/cli/index.md",
    "docs/test/empty/index.md",
    "docs/test/general/index.md",
    "docs/test/index.md",
    "docs/test-plan/index.md",
    "docs/ubiquitous-language/index.md",
    "docs/use-cases/index.md",
];

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

fn items(v: &Value) -> &Vec<Value> {
    assert_eq!(v["results"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["results"][0]["subject"]["name"], "documents", "{v}");
    v["results"][0]["result"]["items"].as_array().unwrap()
}

/// item の `kind`・`label`・`status` と、`changes[]` の `kind` の組。
fn summary(v: &Value) -> Vec<(String, String, String, Option<String>)> {
    let changes = v["results"][0]["result"]["changes"].as_array();
    items(v)
        .iter()
        .map(|item| {
            let change = changes
                .and_then(|cs| cs.iter().find(|c| c["itemId"] == item["id"]))
                .map(|c| c["kind"].as_str().unwrap().to_string());
            let text = |key: &str| item[key].as_str().unwrap().to_string();
            (text("kind"), text("label"), text("status"), change)
        })
        .collect()
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// 設定ファイルのあるディレクトリの下の index.md を、相対パスの順に返す。
fn index_files(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, found);
            } else if path.file_name().is_some_and(|n| n == "index.md") {
                found.push(path.strip_prefix(base).unwrap().display().to_string());
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, dir, &mut found);
    found.sort_by(|a, b| Path::new(a).cmp(Path::new(b)));
    found
}

/// 実行した mitodoke が名指す絶対パス。作業ディレクトリのシンボリックリンクは解決された形になる。
fn absolute(dir: &Path, name: &str) -> String {
    dir.canonicalize().unwrap().join(name).display().to_string()
}

/// exit code 2 の `--json` の結果が、結果を持たず、読んだ設定ファイルを記録することを確かめ、`errors[]` を返す。
fn errors(dir: &Path, run: &Run) -> Vec<Value> {
    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(run);
    assert_eq!(v["results"], Value::Array(Vec::new()), "{v}");
    assert_eq!(
        v["info"]["configFile"],
        absolute(dir, "mitodoke.yaml"),
        "{v}"
    );
    v["errors"].as_array().unwrap().clone()
}

/// index を 1 度実行して生成した fixture の写しを作る。
fn indexed() -> tempfile::TempDir {
    let dir = fixture("index");
    let run = mitodoke(dir.path(), &["index"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    dir
}

#[test]
fn index_writes_each_location_category_and_test_root_from_config() {
    let dir = fixture("index");

    let run = mitodoke(dir.path(), &["--json", "index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["command"], "index");
    assert_eq!(v["dryRun"], false);
    let written: Vec<_> = summary(&v);
    let expected: Vec<_> = GENERATED
        .iter()
        .map(|p| {
            (
                "file".to_string(),
                (*p).to_string(),
                "success".to_string(),
                Some("add".to_string()),
            )
        })
        .collect();
    assert_eq!(written, expected);
    assert_eq!(index_files(dir.path()), GENERATED);
}

#[test]
fn index_reads_model_built_from_config_not_committed_model_yaml() {
    let dir = fixture("index");
    let committed = ["model.yaml", "sara.toml"].map(|name| read(dir.path(), name));

    let run = mitodoke(dir.path(), &["index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(
        ["model.yaml", "sara.toml"].map(|name| read(dir.path(), name)),
        committed
    );
    assert_eq!(
        read(dir.path(), "docs/specs/index.md"),
        "# Specs\n\n## Inactive items (`deprecated`)\n\n* [仕様 s](./s.md)\n"
    );
}

#[test]
fn sectioned_type_lists_sections_in_config_order_then_inactive_items() {
    let dir = indexed();

    assert_eq!(
        read(dir.path(), "docs/requirements/index.md"),
        "# Requirements\n\n## Scope\n\n* [要件 \\[B\\]](./B.md) - 段落の1 行目とnext line.\n* [要件 a](./a.md) - 説明 a 続き\n\n## Commands\n\n* [要件 d](./d.md) - First line second line日本語\n\n## Inactive items (`deprecated`)\n\n* [要件 c](./c.md)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/design/index.md"),
        "# Design\n\n## Design scope\n\n* [設計 d](./d.md)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/risks/index.md"),
        "# Risks\n\n## general\n\n* [リスク 2](./r2.md)\n\n## cli\n\n* [リスク 1](./r1.md)\n"
    );
    assert_eq!(read(dir.path(), "docs/solution/index.md"), "# Solution\n");
}

#[test]
fn lines_show_adr_status_and_term_names_in_configured_languages() {
    let dir = indexed();

    assert_eq!(
        read(dir.path(), "docs/adr/index.md"),
        "# Architecture decision records\n\n* [決定 a](./a.md) (stable)\n* [決定 b](./b.md) - 説明 b (draft)\n\n## Inactive items (`deprecated`)\n\n* [決定 z](./z.md) (deprecated)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/ubiquitous-language/index.md"),
        "# Ubiquitous language\n\n* [both（両方 \\[x\\]、les deux）](./both.md)\n* [fr only（seul）](./fr.md)\n* [none](./none.md)\n"
    );
}

#[test]
fn categories_always_show_both_headings_and_test_root_follows_category_order() {
    let dir = indexed();

    assert_eq!(
        read(dir.path(), "docs/test/general/index.md"),
        "# general\n\n## Test conditions (`test_condition`)\n\n* [条件](./tc.md)\n\n## Test cases (`test_case`)\n\n## Inactive items (`deprecated`)\n\n* [ケース](./case.md)\n* [古い条件](./tc-old.md)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/test/cli/index.md"),
        "# cli\n\n## Test conditions (`test_condition`)\n\n## Test cases (`test_case`)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/test/index.md"),
        "# Test conditions and test cases\n\n* [general](./general/index.md)\n* [cli](./cli/index.md)\n* [empty](./empty/index.md)\n"
    );
}

#[test]
fn index_writes_only_files_that_differ() {
    let dir = indexed();
    // 書き直しを時刻の刻みに依らずに見分けるため、すべての更新時刻を過去にしておく。
    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    for name in GENERATED {
        let file = fs::File::options()
            .write(true)
            .open(dir.path().join(name))
            .unwrap();
        file.set_modified(past).unwrap();
    }
    let rewritten = || -> Vec<&str> {
        GENERATED
            .into_iter()
            .filter(|name| {
                let metadata = fs::metadata(dir.path().join(name)).unwrap();
                metadata.modified().unwrap() != past
            })
            .collect()
    };

    let same = mitodoke(dir.path(), &["index"]);
    assert_eq!(
        (same.code, same.stdout.as_str()),
        (Some(0), "No findings.\n"),
        "{same:?}"
    );
    assert_eq!(rewritten(), Vec::<&str>::new());

    fs::write(dir.path().join("docs/adr/index.md"), "# old\n").unwrap();
    fs::remove_file(dir.path().join("docs/test/index.md")).unwrap();
    let run = mitodoke(dir.path(), &["--json", "index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let file = |label: &str, change: &str| {
        (
            "file".to_string(),
            label.to_string(),
            "success".to_string(),
            Some(change.to_string()),
        )
    };
    assert_eq!(
        summary(&envelope(&run)),
        [
            file("docs/adr/index.md", "modify"),
            file("docs/test/index.md", "add")
        ]
    );
    assert_eq!(rewritten(), ["docs/adr/index.md", "docs/test/index.md"]);
}

#[test]
fn check_reports_differing_missing_and_leftover_files_without_writing() {
    let dir = indexed();
    let clean = mitodoke(dir.path(), &["index", "--check"]);
    assert_eq!(
        (clean.code, clean.stdout.as_str()),
        (Some(0), "No findings.\n"),
        "{clean:?}"
    );
    fs::write(dir.path().join("docs/adr/index.md"), "# old\n").unwrap();
    fs::remove_file(dir.path().join("docs/test/index.md")).unwrap();
    for leftover in [
        "docs/requirements/nested/index.md",
        "docs/requirements/nested/deep/index.md",
        "docs/test/removed/index.md",
        "docs/test/general/nested/deep/index.md",
        "docs/index.md",
    ] {
        fs::create_dir_all(dir.path().join(leftover).parent().unwrap()).unwrap();
        fs::write(dir.path().join(leftover), "# left\n").unwrap();
    }

    let run = mitodoke(dir.path(), &["--json", "index", "--check"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["dryRun"], true);
    let outdated = |label: &str, change: Option<&str>| {
        (
            "outdated_file".to_string(),
            label.to_string(),
            "failed".to_string(),
            change.map(str::to_string),
        )
    };
    assert_eq!(
        summary(&v),
        [
            outdated("docs/adr/index.md", Some("modify")),
            outdated("docs/test/index.md", Some("add")),
            outdated("docs/requirements/nested/deep/index.md", None),
            outdated("docs/requirements/nested/index.md", None),
            outdated("docs/test/general/nested/deep/index.md", None),
            outdated("docs/test/removed/index.md", None),
        ]
    );
    let messages: Vec<_> = items(&v)
        .iter()
        .map(|i| i["error"]["message"].clone())
        .collect();
    assert_eq!(
        messages,
        [
            "differs from the generated content",
            "does not exist",
            "is not a generated file",
            "is not a generated file",
            "is not a generated file",
            "is not a generated file",
        ]
    );
    assert_eq!(read(dir.path(), "docs/adr/index.md"), "# old\n");
    assert!(!dir.path().join("docs/test/index.md").exists());
}

#[test]
fn check_before_first_index_reports_every_file_as_missing() {
    let dir = fixture("index");

    let run = mitodoke(dir.path(), &["--json", "index", "--check"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    let expected = GENERATED.map(|label| {
        (
            "outdated_file".to_string(),
            label.to_string(),
            "failed".to_string(),
            Some("add".to_string()),
        )
    });
    assert_eq!(summary(&envelope(&run)), expected);
    assert_eq!(index_files(dir.path()), Vec::<String>::new());
}

#[test]
fn check_does_not_follow_linked_directory() {
    let dir = indexed();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("index.md"), "# outside\n").unwrap();
    symlink(outside.path(), dir.path().join("docs/design/linked")).unwrap();

    let run = mitodoke(dir.path(), &["index", "--check"]);

    assert_eq!(
        (run.code, run.stdout.as_str()),
        (Some(0), "No findings.\n"),
        "{run:?}"
    );
}

#[test]
fn section_value_without_heading_stops_before_writing_any_file() {
    for status in ["stable", "deprecated"] {
        let dir = fixture("index");
        let bad = dir.path().join("docs/requirements/bad.md");
        fs::write(
            &bad,
            format!("---\nid: \"REQ-00000000-0000-4000-8000-000000000099\"\ntype: requirement\nname: \"x\"\nsection: bogus\nstatus: {status}\n---\n# x\n"),
        )
        .unwrap();

        let text = mitodoke(dir.path(), &["index"]);
        let json = mitodoke(dir.path(), &["--json", "index"]);
        let check = mitodoke(dir.path(), &["index", "--check"]);

        assert_eq!(check.code, Some(2), "{check:?}");
        assert_eq!(check.stderr, text.stderr);
        assert_eq!(text.code, Some(2), "{text:?}");
        assert!(text.stdout.is_empty(), "{text:?}");
        let bad = absolute(dir.path(), "docs/requirements/bad.md");
        assert!(text.stderr.contains(&bad), "{text:?}");
        assert!(text.stderr.contains("bogus"), "{text:?}");
        let errors = errors(dir.path(), &json);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0]["code"], "E_INPUT");
        assert_eq!(errors[0]["detail"]["path"], bad);
        assert_eq!(index_files(dir.path()), Vec::<String>::new());
    }
}

#[test]
fn every_unreadable_file_is_reported_and_check_also_stops() {
    let dir = indexed();
    fs::write(dir.path().join("docs/adr/index.md"), "# old\n").unwrap();
    for (name, content) in [
        ("docs/design/broken.md", "---\nid: [\n---\n"),
        (
            "docs/specs/unknown.md",
            "---\nid: \"X-1\"\ntype: nosuch\nname: \"x\"\n---\n",
        ),
    ] {
        fs::write(dir.path().join(name), content).unwrap();
    }

    for args in [
        &["--json", "index"][..],
        &["--json", "index", "--check"][..],
    ] {
        let run = mitodoke(dir.path(), args);

        let errors = errors(dir.path(), &run);
        assert_eq!(errors.len(), 2, "{errors:?}");
        for (name, cause) in [
            ("docs/design/broken.md", "YAML"),
            ("docs/specs/unknown.md", "nosuch"),
        ] {
            let path = absolute(dir.path(), name);
            let error = errors
                .iter()
                .find(|e| e["detail"]["path"] == path)
                .unwrap_or_else(|| panic!("{path}: {errors:?}"));
            assert_eq!(error["code"], "E_INPUT");
            let message = error["message"].as_str().unwrap();
            let reason = message
                .strip_prefix(&format!("cannot read {path}: "))
                .unwrap_or_else(|| panic!("{message}"));
            assert!(reason.contains(cause), "{message}");
        }
    }
    assert_eq!(read(dir.path(), "docs/adr/index.md"), "# old\n");
}

#[test]
fn config_option_resolves_locations_from_config_directory_and_records_it() {
    let dir = fixture("index");
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    // 作業ディレクトリの設定を読めば誤りになる。
    fs::write(work.join("mitodoke.yaml"), "unknown: 1\n").unwrap();

    let run = mitodoke(&work, &["--json", "--config", "../mitodoke.yaml", "index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let v = envelope(&run);
    assert_eq!(
        v["info"]["configFile"],
        absolute(dir.path(), "mitodoke.yaml")
    );
    let labels: Vec<_> = summary(&v)
        .into_iter()
        .map(|(_, label, _, _)| label)
        .collect();
    assert_eq!(labels, GENERATED);
    assert_eq!(index_files(dir.path()), GENERATED);
}

#[test]
fn missing_config_and_missing_scan_root() {
    let empty = tempfile::tempdir().unwrap();
    let missing = mitodoke(empty.path(), &["--json", "index"]);
    assert_eq!(missing.code, Some(2), "{missing:?}");
    let v = envelope(&missing);
    assert_eq!(v["results"], Value::Array(Vec::new()), "{v}");
    assert_eq!(v["errors"][0]["code"], "E_NOTFOUND");
    assert!(v["info"].get("configFile").is_none(), "{v}");

    let dir = fixture("config-model");
    let run = mitodoke(dir.path(), &["index"]);
    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(
        read(dir.path(), "docs/requirements/index.md"),
        "# Requirements\n"
    );
    assert_eq!(
        read(dir.path(), "docs/test/general/index.md"),
        "# general\n\n## Test conditions (`test_condition`)\n\n## Test cases (`test_case`)\n"
    );
    assert_eq!(
        read(dir.path(), "docs/test/index.md"),
        "# Test conditions and test cases\n\n* [general](./general/index.md)\n* [cli](./cli/index.md)\n"
    );
}

#[test]
fn help_and_unknown_option() {
    let empty = tempfile::tempdir().unwrap();
    for args in [
        &["index", "--help"][..],
        &["index", "-h"],
        &["index", "--check", "--help"],
        &["--json", "index", "--help"],
        &["index", "--help", "--nope"],
        &["--json", "index", "--help", "--nope"],
    ] {
        let run = mitodoke(empty.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(
            run.stdout.contains("Usage: mitodoke index [--check]"),
            "{args:?}: {run:?}"
        );
    }

    let dir = fixture("index");
    for (args, cause) in [
        (&["index", "--nope"][..], "'--nope'"),
        (&["index", "--nope", "--help"], "'--nope'"),
        (&["index", "extra"], "'extra'"),
    ] {
        let run = mitodoke(dir.path(), args);
        let json = mitodoke(dir.path(), &[args, &["--json"]].concat());

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(
            run.stderr.lines().next().unwrap().contains(cause),
            "{args:?}: {run:?}"
        );
        assert_eq!(json.code, Some(2), "{args:?}: {json:?}");
        assert_eq!(envelope(&json)["errors"][0]["code"], "E_INPUT", "{args:?}");
    }
    assert_eq!(index_files(dir.path()), Vec::<String>::new());
}

/// ロケールを変えて mitodoke を実行する。
fn mitodoke_in(dir: &Path, args: &[&str], locale: &str) -> Run {
    let output = Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .env("LANG", locale)
        .env("LC_ALL", locale)
        .env("LANGUAGE", locale)
        .stdin(Stdio::null())
        .output()
        .expect("start mitodoke");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[test]
fn check_text_names_each_file_and_the_difference() {
    let dir = indexed();
    fs::write(dir.path().join("docs/adr/index.md"), "# old\n").unwrap();
    fs::create_dir_all(dir.path().join("docs/test/removed")).unwrap();
    fs::write(dir.path().join("docs/test/removed/index.md"), "# left\n").unwrap();

    let run = mitodoke(dir.path(), &["index", "--check"]);

    assert_eq!(run.code, Some(1), "{run:?}");
    assert_eq!(
        run.stdout,
        "## outdated_file\n\
         docs/adr/index.md\tdocs/adr/index.md\t\tE_MITODOKE_OUTDATED_FILE\tdiffers from the generated content\n\
         docs/test/removed/index.md\tdocs/test/removed/index.md\t\tE_MITODOKE_OUTDATED_FILE\tis not a generated file\n\
         ## changes\n\
         modify\tdocs/adr/index.md\n"
    );
}

#[test]
fn text_output_and_diagnostics_stay_english_under_other_locales() {
    let dir = indexed();
    fs::write(dir.path().join("docs/adr/index.md"), "# old\n").unwrap();
    let broken = fixture("index");
    fs::write(
        broken.path().join("docs/design/broken.md"),
        "---\nid: [\n---\n",
    )
    .unwrap();

    for (dir, args) in [
        (dir.path(), &["index", "--check"][..]),
        (dir.path(), &["index", "--help"]),
        (broken.path(), &["index"]),
    ] {
        let c = mitodoke_in(dir, args, "C");
        assert!(c.stdout.is_ascii(), "{args:?}: {c:?}");
        assert!(c.stderr.is_ascii(), "{args:?}: {c:?}");
        for locale in ["ja_JP.UTF-8", "de_DE.UTF-8"] {
            let other = mitodoke_in(dir, args, locale);
            assert_eq!(
                (other.code, &other.stdout, &other.stderr),
                (c.code, &c.stdout, &c.stderr),
                "{args:?} {locale}"
            );
        }
    }
    let error = mitodoke_in(broken.path(), &["index"], "ja_JP.UTF-8");
    assert_eq!(error.code, Some(2), "{error:?}");
    assert!(error.stderr.starts_with("error: cannot read "), "{error:?}");
}

#[test]
fn missing_config_exits_two_and_parent_config_is_not_read() {
    let dir = fixture("index");
    let sub = dir.path().join("docs");

    for args in [
        &["--json", "index"][..],
        &["--json", "index", "--check"],
        &["--json", "--config", "other.yaml", "index"],
    ] {
        let run = mitodoke(&sub, args);

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        let v = envelope(&run);
        assert_eq!(v["errors"][0]["code"], "E_NOTFOUND", "{args:?}");
        assert!(v.get("info").is_none(), "{args:?}: {v}");
        assert_eq!(index_files(dir.path()), Vec::<String>::new());
    }
}

#[test]
fn unreadable_config_is_not_recorded_but_invalid_config_is() {
    let dir = fixture("index");
    let config = dir.path().join("mitodoke.yaml");

    fs::set_permissions(&config, Permissions::from_mode(0o000)).unwrap();
    let unreadable = mitodoke(dir.path(), &["--json", "index"]);
    fs::set_permissions(&config, Permissions::from_mode(0o644)).unwrap();
    fs::write(&config, "unknown: 1\n").unwrap();
    let invalid = mitodoke(dir.path(), &["--json", "index"]);

    assert_eq!(unreadable.code, Some(2), "{unreadable:?}");
    let v = envelope(&unreadable);
    assert_eq!(v["errors"][0]["code"], "E_PERMISSION");
    assert!(v.get("info").is_none(), "{v}");
    let config = absolute(dir.path(), "mitodoke.yaml");
    assert_only_error(
        dir.path(),
        &invalid,
        "E_INPUT",
        &format!("invalid config file {config}: "),
    );
    assert_eq!(index_files(dir.path()), Vec::<String>::new());
}

#[test]
fn duplicate_identifier_does_not_stop_index() {
    let dir = fixture("index");
    let copy = read(dir.path(), "docs/requirements/a.md");
    fs::write(dir.path().join("docs/requirements/a-copy.md"), copy).unwrap();

    let run = mitodoke(dir.path(), &["index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    let written = read(dir.path(), "docs/requirements/index.md");
    for file in ["a.md", "a-copy.md"] {
        assert!(
            written.contains(&format!("* [要件 a](./{file})")),
            "{written}"
        );
    }
}

#[test]
fn item_of_another_type_under_location_is_not_listed() {
    let dir = fixture("index");
    let requirement = read(dir.path(), "docs/requirements/a.md").replace("要件 a", "置き違い");
    for (name, id) in [
        ("docs/design/misplaced.md", "90"),
        ("docs/test/general/misplaced.md", "91"),
    ] {
        let item = requirement.replace("000000000001", &format!("0000000000{id}"));
        fs::write(dir.path().join(name), item).unwrap();
    }

    let run = mitodoke(dir.path(), &["index"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    for name in GENERATED {
        assert!(!read(dir.path(), name).contains("misplaced.md"), "{name}");
    }
}

/// `--json` の結果が、共通コードと文の始まりの合う誤り 1 つだけを持つことを確かめる。
fn assert_only_error(dir: &Path, run: &Run, code: &str, message: &str) {
    let errors = errors(dir, run);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["code"], code, "{errors:?}");
    let actual = errors[0]["message"].as_str().unwrap();
    assert!(actual.starts_with(message), "{actual}");
}

#[test]
fn unreadable_index_file_stops_before_writing_any_file() {
    let dir = fixture("index");
    let blocked = dir.path().join("docs/risks/index.md");
    fs::create_dir(&blocked).unwrap();

    for args in [
        &["--json", "index"][..],
        &["--json", "index", "--check"][..],
    ] {
        let run = mitodoke(dir.path(), args);

        assert_only_error(
            dir.path(),
            &run,
            "E_IO",
            &format!(
                "cannot read {}: ",
                absolute(dir.path(), "docs/risks/index.md")
            ),
        );
        assert_eq!(index_files(dir.path()), Vec::<String>::new());
    }
}

#[test]
fn unreadable_directory_under_location_stops_check() {
    let dir = indexed();
    let locked = dir.path().join("docs/design/.locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, Permissions::from_mode(0o000)).unwrap();

    let check = mitodoke(dir.path(), &["--json", "index", "--check"]);
    let write = mitodoke(dir.path(), &["index"]);

    fs::set_permissions(&locked, Permissions::from_mode(0o755)).unwrap();
    assert_only_error(
        dir.path(),
        &check,
        "E_PERMISSION",
        &format!(
            "cannot read {}: ",
            absolute(dir.path(), "docs/design/.locked")
        ),
    );
    assert_eq!(write.code, Some(0), "{write:?}");
}

#[test]
fn unwritable_file_exits_two_and_keeps_the_files_written_before_it() {
    let dir = fixture("index");
    let blocked = "docs/risks/index.md";
    let locked = dir.path().join("docs/risks");
    fs::set_permissions(&locked, Permissions::from_mode(0o555)).unwrap();

    let run = mitodoke(dir.path(), &["--json", "index"]);

    fs::set_permissions(&locked, Permissions::from_mode(0o755)).unwrap();
    assert_only_error(
        dir.path(),
        &run,
        "E_PERMISSION",
        &format!("cannot write {}: ", absolute(dir.path(), blocked)),
    );
    let before = GENERATED.iter().take_while(|name| **name != blocked);
    assert_eq!(index_files(dir.path()), before.copied().collect::<Vec<_>>());
}
