//! 単体のテストが共有するモデルを、1 つのプロセスで 1 度だけ install する。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 単体のテスト用のモデル。ID の書式を UUID に限らず、`REQ-001` の形を受ける。
const TEST_MODEL: &str = r#"item_types:
  - id: requirement
    display_name: Requirement
    prefix: REQ
    id_format: '{prefix}-{seq:03}'
    parent_types: []
    fields:
      - name: status
        display_name: Status
        field_type: !enum
          values: [draft, stable, deprecated]
        required: false
      - name: specification
        display_name: Specification
        field_type: text
        required: false
    allowed_targets:
      - relation: is_satisfied_by
        targets: [design]
  - id: design
    display_name: Design
    prefix: DSG
    id_format: '{prefix}-{seq:03}'
    parent_types: [requirement]
    fields: []
    allowed_targets:
      - relation: satisfies
        targets: [requirement, design]
  - id: note
    display_name: Note
    prefix: NOTE
    id_format: '{prefix}-{seq:03}'
    parent_types: []
    fields:
      - name: due
        display_name: Due
        field_type: date
        required: false
      - name: aliases
        display_name: Aliases
        field_type: !list text
        required: false
    allowed_targets: []
  - id: use_case
    display_name: Use case
    prefix: UC
    id_format: '{prefix}-{seq:03}'
    parent_types: []
    fields: []
    allowed_targets: []
relations:
  - id: satisfies
    display_name: Satisfies
    inverse: is_satisfied_by
    direction: upstream
    primary: true
  - id: is_satisfied_by
    display_name: Is satisfied by
    inverse: satisfies
    direction: downstream
    primary: false
"#;

static MODEL_PATH: OnceLock<PathBuf> = OnceLock::new();

/// テスト用のモデルを install し、誤りの文で名指すパスを返す。モデルは一時ディレクトリにも書き出す。
/// 走査・検証・起票を呼ぶテストは、それより先にこれを呼ぶ。
pub fn install_test_model() -> &'static Path {
    MODEL_PATH.get_or_init(|| {
        let dir = tempfile::tempdir()
            .expect("一時ディレクトリを作れる")
            .keep();
        let path = dir.join("model.yaml");
        std::fs::write(&path, TEST_MODEL).expect("モデルを書き出せる");
        crate::sara::install_model_str(TEST_MODEL, &path).expect("最初の install は成功する");
        path
    })
}
