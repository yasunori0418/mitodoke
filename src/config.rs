//! 設定のモジュール。読む設定ファイルを決め、設定ファイルのあるディレクトリからの相対パスを作る。

use std::io;
use std::path::{Component, Path, PathBuf};

/// `--config` を省いたときに作業ディレクトリで読む設定ファイルの名前。
pub const FILE_NAME: &str = "mitodoke.yaml";

/// 読む設定ファイル。パスはシンボリックリンクを解決しない絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigFile {
    /// 設定ファイルの絶対パス。
    pub path: PathBuf,
    /// 設定ファイルのあるディレクトリの絶対パス。
    pub dir: PathBuf,
}

/// 設定ファイルを決められないか、読めないか、検証で拒んだ理由。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// 選んだパスに通常のファイルが無い。
    #[error("config file not found: {}", path.display())]
    NotFound { path: PathBuf },
    /// 設定ファイルを読めない。
    #[error("cannot read the config file {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// YAML として読めないか、規則を破る設定である。
    #[error("invalid config file {}: {message}", path.display())]
    Invalid { path: PathBuf, message: String },
}

/// 読む設定ファイルを決める。`config` があればそのパス、無ければ作業ディレクトリの `mitodoke.yaml` を選ぶ。
/// 上のディレクトリは探さず、ファイルの中身は読まない。`working_dir` は絶対パスで渡す。
pub fn locate(working_dir: &Path, config: Option<&Path>) -> Result<ConfigFile, ConfigError> {
    debug_assert!(working_dir.is_absolute());
    let chosen = config.unwrap_or(Path::new(FILE_NAME));
    let path = fold(&working_dir.join(chosen));
    if !path.is_file() {
        return Err(ConfigError::NotFound { path });
    }
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    Ok(ConfigFile { path, dir })
}

impl ConfigFile {
    /// 絶対パスを、設定ファイルのあるディレクトリからの相対パスにする。ディレクトリの外なら `None` を返す。
    /// 渡されたパスの `.` と `..` は先に畳むので、`..` で始まる相対パスは返さない。
    pub fn relative(&self, path: &Path) -> Option<PathBuf> {
        fold(path)
            .strip_prefix(&self.dir)
            .ok()
            .map(Path::to_path_buf)
    }
}

/// `.` と `..` を文字の上で畳む。ファイルシステムは見ないので、シンボリックリンクは解決しない。
fn fold(path: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                folded.pop();
            }
            other => folded.push(other),
        }
    }
    folded
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn tree(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        dir
    }

    fn assert_not_found(result: Result<ConfigFile, ConfigError>, expected: PathBuf) {
        match result {
            Err(ConfigError::NotFound { path }) => assert_eq!(path, expected),
            other => panic!("NotFound でない: {other:?}"),
        }
    }

    #[test]
    fn option_selects_file_in_another_directory() {
        let root = tree(&["work/mitodoke.yaml", "other/custom.yaml"]);
        let work = root.path().join("work");
        let other = root.path().join("other/custom.yaml");

        let config = locate(&work, Some(&other)).unwrap();

        assert_eq!(config.path, other);
        assert_eq!(config.dir, root.path().join("other"));
    }

    #[test]
    fn without_option_selects_working_directory_file() {
        let root = tree(&["work/mitodoke.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, None).unwrap();

        assert_eq!(config.path, work.join(FILE_NAME));
        assert_eq!(config.dir, work);
    }

    #[test]
    fn without_option_selects_working_directory_over_parent() {
        let root = tree(&["mitodoke.yaml", "work/mitodoke.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, None).unwrap();

        assert_eq!(config.path, work.join(FILE_NAME));
        assert_eq!(config.dir, work);
    }

    #[test]
    fn without_option_does_not_search_parent() {
        let root = tree(&["mitodoke.yaml", "work/doc.md"]);
        let work = root.path().join("work");

        assert_not_found(locate(&work, None), work.join(FILE_NAME));
    }

    #[test]
    fn without_option_and_no_file_anywhere_is_not_found() {
        let root = tree(&["work/doc.md"]);
        let work = root.path().join("work");

        assert_not_found(locate(&work, None), work.join(FILE_NAME));
    }

    #[test]
    fn option_to_missing_file_or_directory_is_not_found() {
        let root = tree(&["mitodoke.yaml", "other/custom.yaml"]);
        let missing = root.path().join("other/missing.yaml");

        assert_not_found(locate(root.path(), Some(&missing)), missing.clone());
        assert_not_found(
            locate(root.path(), Some(Path::new("other"))),
            root.path().join("other"),
        );
    }

    #[test]
    fn relative_option_is_joined_to_working_directory() {
        let root = tree(&["work/conf/custom.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, Some(Path::new("conf/custom.yaml"))).unwrap();

        assert_eq!(config.path, work.join("conf/custom.yaml"));
        assert!(config.path.is_absolute());
        assert_eq!(config.dir, work.join("conf"));
    }

    #[test]
    fn current_and_parent_components_are_folded() {
        let root = tree(&["work/mitodoke.yaml", "other/custom.yaml"]);
        let work = root.path().join("work");

        let config = locate(&work, Some(Path::new("./../other/./custom.yaml"))).unwrap();

        assert_eq!(
            config.path.as_os_str(),
            root.path().join("other/custom.yaml").as_os_str()
        );
        assert_eq!(
            config.dir.as_os_str(),
            root.path().join("other").as_os_str()
        );
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_kept_unresolved() {
        let root = tree(&["real/mitodoke.yaml"]);
        let link = root.path().join("link");
        std::os::unix::fs::symlink(root.path().join("real"), &link).unwrap();

        let config = locate(&link, None).unwrap();

        assert_eq!(config.path, link.join(FILE_NAME));
        assert_eq!(config.dir, link);
    }

    #[test]
    fn relative_distinguishes_paths_inside_and_outside_config_directory() {
        let root = tree(&["mitodoke.yaml"]);
        let config = locate(root.path(), None).unwrap();

        assert_eq!(
            config.relative(&root.path().join("docs/req/a.md")),
            Some(PathBuf::from("docs/req/a.md"))
        );
        assert_eq!(
            config
                .relative(&root.path().join("docs/./../b.md"))
                .unwrap()
                .as_os_str(),
            "b.md"
        );
        assert_eq!(config.relative(&root.path().join("../a.md")), None);
        assert_eq!(config.relative(Path::new("/elsewhere/a.md")), None);
        let sibling = format!("{}-sibling/a.md", root.path().display());
        assert_eq!(config.relative(Path::new(&sibling)), None);
    }

    #[test]
    fn not_found_message_names_the_path() {
        let error = ConfigError::NotFound {
            path: PathBuf::from("/work/mitodoke.yaml"),
        };

        assert_eq!(
            error.to_string(),
            "config file not found: /work/mitodoke.yaml"
        );
    }
}
