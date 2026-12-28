//! サブコマンド `init` の受け入れテスト。ビルドしたバイナリを空の一時ディレクトリで実行する。

#[allow(
    dead_code,
    reason = "this file uses neither the fixture nor the pseudo-terminal helpers"
)]
mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::{BIN, Run, mitodoke};
use serde_json::Value;

fn envelope(run: &Run) -> Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {run:?}"))
}

/// 書いたファイルの item。`results[]` が documents の 1 つの要素で、その item と変更が 1 つだけであることも確かめる。
fn written(v: &Value) -> &Value {
    assert_eq!(v["results"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["results"][0]["subject"]["name"], "documents", "{v}");
    let result = &v["results"][0]["result"];
    assert_eq!(result["items"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(result["changes"].as_array().unwrap().len(), 1, "{v}");
    let item = &result["items"][0];
    assert_eq!(result["changes"][0]["kind"], "add", "{v}");
    assert_eq!(result["changes"][0]["itemId"], item["id"], "{v}");
    assert_eq!(item["kind"], "file", "{v}");
    assert_eq!(item["status"], "success", "{v}");
    item
}

/// ディレクトリの下のファイルとディレクトリを、ディレクトリからの相対パスで並べる。
fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            found.push(path.strip_prefix(dir).unwrap().to_path_buf());
            if path.is_dir() {
                stack.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn init_creates_only_the_config_file() {
    let dir = tempfile::tempdir().unwrap();

    let run = mitodoke(dir.path(), &["--json", "init"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(entries(dir.path()), [PathBuf::from("mitodoke.yaml")]);
    let v = envelope(&run);
    assert_eq!(v["command"], "init");
    assert_eq!(v["dryRun"], false);
    assert!(v.get("info").is_none(), "{v}");
    assert_eq!(written(&v)["label"], "mitodoke.yaml");
}

#[test]
fn init_text_lists_the_written_file() {
    let dir = tempfile::tempdir().unwrap();

    let run = mitodoke(dir.path(), &["init"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert!(
        run.stdout.contains("## changes\nadd\tmitodoke.yaml"),
        "{run:?}"
    );
    assert!(run.stderr.is_empty(), "{run:?}");
}

#[test]
fn model_reads_the_created_config_without_edits() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(mitodoke(dir.path(), &["init"]).code, Some(0));

    let run = mitodoke(dir.path(), &["model"]);
    let check = mitodoke(dir.path(), &["model", "--check"]);

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(check.code, Some(0), "{check:?}");
    let toml = fs::read_to_string(dir.path().join("sara.toml")).unwrap();
    assert!(toml.contains("paths = [\"docs\"]"), "{toml}");
}

/// 1 つのパスの種類と内容。リンクは指す先をたどらない。
#[derive(Debug, PartialEq, Eq)]
enum Entry {
    File(Vec<u8>),
    Directory,
    Link(PathBuf),
}

/// ディレクトリの下のすべてのパスと、その種類と内容。
fn snapshot(dir: &Path) -> Vec<(PathBuf, Entry)> {
    entries(dir)
        .into_iter()
        .map(|name| {
            let path = dir.join(&name);
            let kind = path.symlink_metadata().unwrap().file_type();
            let entry = if kind.is_symlink() {
                Entry::Link(fs::read_link(&path).unwrap())
            } else if kind.is_dir() {
                Entry::Directory
            } else {
                Entry::File(fs::read(&path).unwrap())
            };
            (name, entry)
        })
        .collect()
}

#[test]
fn init_refuses_existing_file_directory_or_link_without_changing_it() {
    for name in ["file", "directory", "link", "dangling link"] {
        for (path, options) in [
            ("mitodoke.yaml", &[][..]),
            ("product.yaml", &["--config", "product.yaml"]),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let target = dir.path().join(path);
            match name {
                "file" => fs::write(&target, "locations: {}\n").unwrap(),
                "directory" => {
                    fs::create_dir(&target).unwrap();
                    fs::write(target.join("inside.yaml"), "kept\n").unwrap();
                }
                "link" => {
                    fs::write(dir.path().join("linked.yaml"), "kept\n").unwrap();
                    symlink("linked.yaml", &target).unwrap();
                }
                _ => symlink("missing.yaml", &target).unwrap(),
            }
            let before = snapshot(dir.path());

            let run = mitodoke(dir.path(), &[options, &["init"]].concat());
            let json = mitodoke(dir.path(), &[options, &["init", "--json"]].concat());

            assert_eq!(snapshot(dir.path()), before, "{name} {path}");
            assert_eq!(run.code, Some(2), "{name} {path}: {run:?}");
            assert!(run.stdout.is_empty(), "{name} {path}: {run:?}");
            assert!(
                run.stderr.contains(&format!(
                    "/{path} already exists; init does not overwrite it"
                )),
                "{name}: {run:?}"
            );
            assert_eq!(json.code, Some(2), "{name} {path}: {json:?}");
            let v = envelope(&json);
            assert_eq!(v["command"], "init", "{name} {path}");
            assert_eq!(v["dryRun"], false, "{name} {path}");
            assert_eq!(v["errors"][0]["code"], "E_PRECONDITION", "{name} {path}");
            assert_eq!(v["results"], Value::Array(Vec::new()), "{name} {path}");
            assert!(v.get("info").is_none(), "{name} {path}: {v}");
        }
    }
}

#[test]
fn init_writes_to_the_config_option_path() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("conf")).unwrap();

    let run = mitodoke(
        dir.path(),
        &["--json", "--config", "conf/product.yaml", "init"],
    );

    assert_eq!(run.code, Some(0), "{run:?}");
    assert_eq!(
        entries(dir.path()),
        [PathBuf::from("conf"), PathBuf::from("conf/product.yaml")]
    );
    let v = envelope(&run);
    assert_eq!(written(&v)["label"], "product.yaml");
    assert!(v.get("info").is_none(), "{v}");
    // text の行は item の key と label で始まる。
    let text_dir = tempfile::tempdir().unwrap();
    fs::create_dir(text_dir.path().join("conf")).unwrap();
    let text = mitodoke(text_dir.path(), &["--config", "conf/product.yaml", "init"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.stdout.contains("\nproduct.yaml\tproduct.yaml"),
        "{text:?}"
    );
    let model = mitodoke(dir.path(), &["--config", "conf/product.yaml", "model"]);
    assert_eq!(model.code, Some(0), "{model:?}");
    assert!(dir.path().join("conf/model.yaml").is_file());
}

#[test]
fn init_into_missing_directory_exits_two_with_notfound() {
    let dir = tempfile::tempdir().unwrap();

    let run = mitodoke(
        dir.path(),
        &["--json", "--config", "no/mitodoke.yaml", "init"],
    );

    assert_eq!(run.code, Some(2), "{run:?}");
    let v = envelope(&run);
    assert_eq!(v["results"], Value::Array(Vec::new()));
    assert_eq!(v["errors"][0]["code"], "E_NOTFOUND");
    assert!(v.get("info").is_none(), "{v}");
    assert!(
        v["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("no/mitodoke.yaml")
    );
    assert!(entries(dir.path()).is_empty());
}

#[test]
fn init_help_and_argument_errors() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &["init", "--help"][..],
        &["init", "-h"],
        &["--json", "init", "--help"],
        &["init", "--help", "--nope"],
        &["--json", "init", "--help", "--nope"],
    ] {
        let run = mitodoke(dir.path(), args);

        assert_eq!(run.code, Some(0), "{args:?}: {run:?}");
        assert!(run.stdout.contains("Usage: mitodoke init"), "{run:?}");
        // 説明は端末の幅で折り返されるので、空白をそろえてから比べる。
        let help = run.stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            help.contains("Use this config file instead of mitodoke.yaml in the working directory"),
            "{run:?}"
        );
    }
    for (args, cause) in [
        (&["init", "extra"][..], "'extra'"),
        (&["init", "--check"], "'--check'"),
        (&["init", "--nope", "--help"], "'--nope'"),
    ] {
        let run = mitodoke(dir.path(), args);
        let json = mitodoke(dir.path(), &[args, &["--json"]].concat());

        assert_eq!(run.code, Some(2), "{args:?}: {run:?}");
        assert!(
            run.stderr.lines().next().unwrap().contains(cause),
            "{run:?}"
        );
        assert_eq!(json.code, Some(2), "{args:?}: {json:?}");
        assert_eq!(envelope(&json)["errors"][0]["code"], "E_INPUT", "{args:?}");
    }
    assert!(entries(dir.path()).is_empty());
}

/// 実行環境の言語を `locale` にしてバイナリを実行する。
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
fn text_output_and_diagnostics_stay_english_under_other_locales() {
    for args in [&["init"][..], &["init", "--help"], &["init", "extra"]] {
        let english_dir = tempfile::tempdir().unwrap();
        let english = mitodoke_in(english_dir.path(), args, "C");
        assert!(english.stdout.is_ascii(), "{args:?}: {english:?}");
        assert!(english.stderr.is_ascii(), "{args:?}: {english:?}");
        for locale in ["ja_JP.UTF-8", "de_DE.UTF-8"] {
            let other_dir = tempfile::tempdir().unwrap();

            let other = mitodoke_in(other_dir.path(), args, locale);

            assert_eq!(other.code, english.code, "{args:?} {locale}");
            assert_eq!(other.stdout, english.stdout, "{args:?} {locale}");
            assert_eq!(other.stderr, english.stderr, "{args:?} {locale}");
            assert_eq!(
                snapshot(other_dir.path()),
                snapshot(english_dir.path()),
                "{args:?} {locale}"
            );
        }
    }
    // 診断は書く先のパスを含むので、同じディレクトリで比べる。
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("mitodoke.yaml"), "kept\n").unwrap();
    let english = mitodoke_in(dir.path(), &["init"], "C");
    assert_eq!(english.code, Some(2), "{english:?}");
    assert!(english.stderr.starts_with("error: "), "{english:?}");
    assert!(
        english
            .stderr
            .contains("already exists; init does not overwrite it"),
        "{english:?}"
    );
    for locale in ["ja_JP.UTF-8", "de_DE.UTF-8"] {
        let other = mitodoke_in(dir.path(), &["init"], locale);

        assert_eq!(other.code, english.code, "{locale}");
        assert_eq!(other.stderr, english.stderr, "{locale}");
    }
}
