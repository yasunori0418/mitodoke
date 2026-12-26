//! item の置き場所の規則。型ごとの置き場所、テストの区分のディレクトリ、置き場所を設定に持たない型の範囲で判定する。

use std::path::{Path, PathBuf};

use crate::builtin;
use crate::config::Config;

/// ディレクトリが型の置き場所に合わない理由。パスは設定ファイルのあるディレクトリからの相対パス。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlacementError {
    #[error("is not directly under {}, the location of its type", expected.display())]
    Mismatch { expected: PathBuf },
    #[error(
        "is not directly under {}/<category> with a category of the config file",
        builtin::TEST_ROOT
    )]
    NotCategory,
    #[error("is outside the scanned directory {}", scan_root.display())]
    OutsideScanRoot { scan_root: PathBuf },
    #[error("is under the location of {type_id}")]
    OtherLocation { type_id: String },
    #[error("is under {}, which holds only test items", builtin::TEST_ROOT)]
    TestRoot,
}

/// 畳んだ相対パスのディレクトリが、型の item を直下に置ける場所かを確かめる。置き場所を設定に持たない型では、
/// 走査の範囲の中で、ほかの型の置き場所とテストの置き場所の外にあれば置ける。
pub fn check_placement(
    config: &Config,
    scan_root: &Path,
    type_id: &str,
    dir: &Path,
) -> Result<(), PlacementError> {
    if builtin::FIXED_LOCATION_TYPES.contains(&type_id) {
        let in_category = config
            .test_categories
            .iter()
            .any(|c| dir == Path::new(builtin::TEST_ROOT).join(c));
        return in_category.then_some(()).ok_or(PlacementError::NotCategory);
    }
    if let Some(location) = config.locations.get(type_id) {
        return (dir == location.path)
            .then_some(())
            .ok_or_else(|| PlacementError::Mismatch {
                expected: location.path.clone(),
            });
    }
    if !dir.starts_with(scan_root) {
        return Err(PlacementError::OutsideScanRoot {
            scan_root: scan_root.to_path_buf(),
        });
    }
    if dir.starts_with(builtin::TEST_ROOT) {
        return Err(PlacementError::TestRoot);
    }
    match config
        .locations
        .iter()
        .find(|(_, l)| dir.starts_with(&l.path))
    {
        Some((other, _)) => Err(PlacementError::OtherLocation {
            type_id: other.clone(),
        }),
        None => Ok(()),
    }
}
