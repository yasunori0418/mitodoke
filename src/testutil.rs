//! 単体のテストが共有する補助。モデルを 1 つのプロセスで 1 度だけ install し、設定と item の手本を作る。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::generate::{self, Prepared};
use crate::load::LoadedDoc;
use crate::sara::{self, Doc};
use crate::{config, frontmatter, init};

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

/// 初期の設定から組み立てた、検証した設定とモデル。モデルは install しない。
pub fn prepared() -> Prepared {
    let dir = tempfile::tempdir().expect("create temporary directory");
    init::run(dir.path(), None).expect("write initial config");
    let file = config::locate(dir.path(), None).expect("written config exists");
    generate::prepare(&file).expect("initial config is valid")
}

/// 文書の文字列を、`/p/docs` を走査の根にした読み込み済みの item にする。モデルを見ないので、
/// `fields` には宣言に依らず文字列の値をすべて入れ、`description` と `relations` は空にする。
pub fn loaded(type_id: &str, path: &str, content: &str) -> LoadedDoc {
    let fm = frontmatter::read(content).expect("readable frontmatter");
    let text = |key: &str| {
        let entry = fm.entries.iter().find(|(k, _)| k == key);
        entry.and_then(|(_, v)| v.as_str()).map(str::to_string)
    };
    let texts = fm.entries.iter();
    let texts = texts.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())));
    LoadedDoc {
        doc: Doc {
            id: text("id").unwrap_or_default(),
            type_id: type_id.to_string(),
            name: text("name").unwrap_or_default(),
            description: None,
            root: PathBuf::from("/p/docs"),
            path: PathBuf::from(path),
            status: text("status"),
            fields: texts.collect(),
            relations: Vec::new(),
        },
        body: Some(sara::body(content)),
        frontmatter: Some(fm),
    }
}

static MODEL_PATH: OnceLock<PathBuf> = OnceLock::new();

/// テスト用のモデルを install し、誤りの文で名指すパスを返す。モデルは一時ディレクトリにも書き出す。
/// 走査・検証・起票を呼ぶテストは、それより先にこれを呼ぶ。
pub fn install_test_model() -> &'static Path {
    MODEL_PATH.get_or_init(|| {
        let dir = tempfile::tempdir()
            .expect("create temporary directory")
            .keep();
        let path = dir.join("model.yaml");
        std::fs::write(&path, TEST_MODEL).expect("write model");
        crate::sara::install_model_str(TEST_MODEL, &path).expect("first install succeeds");
        path
    })
}
