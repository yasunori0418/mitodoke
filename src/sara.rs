//! sara-core を呼ぶ唯一のモジュール。sara-core の型をこのモジュールの外へ出さず、mitodoke の型へ写して渡す。

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use sara_core::error::SaraError;
use sara_core::generator::{self, TemplateOverride};
use sara_core::graph::{
    KnowledgeGraph, KnowledgeGraphBuilder, TraversalOptions, TraversalResult, traverse_downstream,
    traverse_upstream,
};
use sara_core::model::{Item, ItemId, ItemType};
use sara_core::parser::{self, FrontmatterEdit};
use sara_core::repository::parse_repositories;
use sara_core::schema::{self, RelationDirection, Schema};
use sara_core::service::{self, InitOptions, InitService, TypeConfig, check_items};

/// モデルの install の誤り。
#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    /// 文字列をモデルとして解釈できない。
    #[error("{message}")]
    Invalid { message: String },
    /// install に失敗した。同じプロセスでの 2 度目の install を含む。
    #[error("{}: the model is already installed", path.display())]
    InstallFailed { path: PathBuf },
}

/// sara-core が item として返したファイル 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    pub id: String,
    pub type_id: String,
    pub name: String,
    pub description: Option<String>,
    /// 走査の根。
    pub root: PathBuf,
    /// 走査の根からの相対パス。
    pub path: PathBuf,
    pub status: Option<String>,
    /// モデルが型に宣言したフィールドのうち、値が 1 つの文字列のもの（text・enum・date）。キーはフィールドの名前。
    pub fields: BTreeMap<String, String>,
    /// relation の id と先の ID の組。
    pub relations: Vec<(String, String)>,
}

/// 読み飛ばしたファイル 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: String,
}

/// 走査の結果。検証に渡す sara-core の item はこのモジュールの中だけで持つ。
#[derive(Debug)]
pub struct Scan {
    pub docs: Vec<Doc>,
    pub skipped: Vec<Skipped>,
    items: Vec<Item>,
}

/// 文字列のモデルを解釈して install する。`source` は誤りの文で名指すパスである。
/// 1 つのプロセスで 1 度だけ、走査より前に呼ぶ。
pub fn install_model_str(yaml: &str, source: &Path) -> Result<(), ModelError> {
    let model = Schema::from_yaml_str(yaml, source).map_err(|e| ModelError::Invalid {
        message: e.to_string(),
    })?;
    schema::install(model).map_err(|_| ModelError::InstallFailed {
        path: source.to_path_buf(),
    })
}

/// 文書の frontmatter の後ろの本文を返す。frontmatter が無いか閉じていなければ、文書のすべてを返す。
pub fn body(content: &str) -> String {
    parser::extract_body(content)
}

/// install したモデルの型 1 つの定義のうち、起票が要る値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSchema {
    pub id: String,
    /// モデルが宣言した順のフィールド。
    pub fields: Vec<FieldSchema>,
    /// 型が起票で張れる relation の id。下流の向きの relation は含まない。
    pub relations: Vec<String>,
}

/// フィールド 1 つの定義。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSchema {
    pub name: String,
    pub required: bool,
    pub kind: FieldKind,
    /// 値を渡さなかったときの仮の値。
    pub placeholder: Option<String>,
}

/// フィールドの値の種類。列は要素の種類を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Date,
    ItemRef,
    Enum(Vec<String>),
    List(Box<FieldKind>),
}

/// install したモデルから型の定義を返す。モデルに無い型なら `None` を返す。
/// install より前に呼ぶと sara-core の組み込みのモデルが固定され、以後の install が失敗するので、読み込みの後にだけ呼ぶ。
pub fn type_schema(type_id: &str) -> Option<TypeSchema> {
    let def = schema::active().item_type(type_id)?;
    Some(TypeSchema {
        id: def.id.clone(),
        fields: def.fields.iter().map(field_schema).collect(),
        relations: def
            .allowed_targets
            .iter()
            .filter(|t| {
                schema::active()
                    .relation(&t.relation)
                    .is_some_and(|r| r.direction != RelationDirection::Downstream)
            })
            .map(|t| t.relation.clone())
            .collect(),
    })
}

/// install したモデルの定義のうち、契約が要る値。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelSchema {
    pub types: Vec<ModelType>,
    /// モデルが持つすべての relation の名前。逆向きの名前を含む。
    pub relations: BTreeSet<String>,
}

impl ModelSchema {
    /// 型の定義を返す。
    pub fn of(&self, type_id: &str) -> Option<&ModelType> {
        self.types.iter().find(|t| t.id == type_id)
    }
}

/// 契約が要る、モデルの型 1 つの定義。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelType {
    pub id: String,
    pub fields: Vec<FieldSchema>,
    /// 型が宣言した relation と、型を張り先に宣言した relation の逆の名前。
    pub accepted_relations: BTreeSet<String>,
    /// 接頭辞と文字だけのあとが UUID で終わる ID の書式の型だけが持つ。
    pub uuid_id: Option<UuidId>,
}

/// UUID を持つ ID の形。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UuidId {
    /// ID のうち UUID の前の部分。接頭辞と区切りからなる。
    pub head: String,
    /// UUID の version の桁。
    pub version: char,
}

/// install したモデルの定義を、契約が要る形にして返す。読み込みの後にだけ呼ぶ。
pub fn model_schema() -> ModelSchema {
    model_schema_of(schema::active())
}

/// 文字列のモデルの定義を、install せずに契約が要る形にして返す。
#[cfg(test)]
pub fn model_schema_from(yaml: &str) -> ModelSchema {
    model_schema_of(&Schema::from_yaml_str(yaml, Path::new(MODEL_SOURCE)).expect("valid model"))
}

fn model_schema_of(model: &Schema) -> ModelSchema {
    ModelSchema {
        types: model
            .item_types
            .iter()
            .map(|def| ModelType {
                id: def.id.clone(),
                fields: def.fields.iter().map(field_schema).collect(),
                accepted_relations: accepted_relations(model, &def.id),
                uuid_id: uuid_id(def),
            })
            .collect(),
        relations: model.relations.iter().map(|r| r.id.clone()).collect(),
    }
}

fn accepted_relations(model: &Schema, type_id: &str) -> BTreeSet<String> {
    let declared = model.item_type(type_id).into_iter();
    let declared = declared.flat_map(|def| def.allowed_targets.iter().map(|t| &t.relation));
    let pointed = model
        .item_types
        .iter()
        .flat_map(|def| &def.allowed_targets)
        .filter(|t| t.targets.iter().any(|target| target == type_id))
        .filter_map(|t| model.relation(&t.relation).map(|r| &r.inverse));
    declared.chain(pointed).cloned().collect()
}

/// 接頭辞と文字だけのあとが UUID で終わる書式から、UUID の前の部分と version を取る。
fn uuid_id(def: &schema::ItemTypeDef) -> Option<UuidId> {
    [("{uuid4}", '4'), ("{uuid7}", '7')]
        .into_iter()
        .find_map(|(token, version)| {
            let head = def.id_format.strip_suffix(token)?;
            let head = head.replace("{prefix}", &def.prefix);
            (!head.contains('{')).then_some(UuidId { head, version })
        })
}

fn field_schema(field: &schema::FieldDef) -> FieldSchema {
    FieldSchema {
        name: field.name.clone(),
        required: field.required,
        kind: field_kind(&field.field_type),
        placeholder: field.placeholder.clone(),
    }
}

fn field_kind(field_type: &schema::FieldType) -> FieldKind {
    match field_type {
        schema::FieldType::Text => FieldKind::Text,
        schema::FieldType::Date => FieldKind::Date,
        schema::FieldType::ItemRef => FieldKind::ItemRef,
        schema::FieldType::Enum { values } => FieldKind::Enum(values.clone()),
        schema::FieldType::List(inner) => FieldKind::List(Box::new(field_kind(inner))),
    }
}

/// 型の名前を、install したモデルの型の id に解く。id、id の `_` を `-` にした綴り、接頭辞の小文字の順に探す。
/// 解けなければ `None` を返す。読み込みの後にだけ呼ぶ。
pub fn resolve_type(name: &str) -> Option<String> {
    let types = ItemType::all();
    let by_id = types
        .iter()
        .find(|t| t.as_str() == name || t.as_str().replace('_', "-") == name);
    by_id
        .or_else(|| {
            types
                .iter()
                .find(|t| !t.prefix().is_empty() && t.prefix().to_lowercase() == name)
        })
        .map(|t| t.as_str().to_string())
}

/// 値が sara-core の item の ID の形（英数字・`-`・`_`）か。
pub fn is_item_id(value: &str) -> bool {
    ItemId::new(value).is_ok()
}

/// 文字列のモデルを sara-core が読めないか、矛盾を持つ。文は sara-core の理由だけで、パスを持たない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct RenderError {
    pub message: String,
}

/// 文字列のモデルを解釈して検証し、sara-core が書き出す形の YAML にして返す。install はしない。
pub fn render_model(yaml: &str) -> Result<String, RenderError> {
    let reason = |error: SaraError| match error {
        SaraError::InvalidYaml { reason, .. } | SaraError::InvalidConfig { reason, .. } => reason,
        other => other.to_string(),
    };
    Schema::from_yaml_str(yaml, Path::new(MODEL_SOURCE))
        .and_then(|model| model.to_yaml())
        .map_err(|e| RenderError {
            message: without_position(&reason(e)),
        })
}

/// sara-core の理由から、組み立てたモデルの中の位置（先頭の `item_types[n]…: ` と末尾の ` at line … column …`）を除く。
/// 組み立てたモデルの位置は、設定ファイルの中の位置と対応しない。
fn without_position(reason: &str) -> String {
    let reason = match reason.split_once(": ") {
        Some((path, rest)) if path.starts_with("item_types[") || path.starts_with("relations[") => {
            rest
        }
        _ => reason,
    };
    match reason.rfind(" at line ") {
        Some(at) if reason[at..].contains(" column ") => reason[..at].to_string(),
        _ => reason.to_string(),
    }
}

/// 文字列のモデルを解釈するときに sara-core へ渡すパス。誤りの文には出さない。
const MODEL_SOURCE: &str = "<model>";

/// 走査の根の列を走査する。存在しない根と読めないファイルは読み飛ばしとして返す。
pub fn scan(roots: &[PathBuf]) -> Scan {
    let result = parse_repositories(roots);
    Scan {
        docs: result.items.iter().map(doc_of).collect(),
        skipped: result
            .warnings
            .into_iter()
            .map(|w| Skipped {
                path: w.path,
                reason: w.reason,
            })
            .collect(),
        items: result.items,
    }
}

fn doc_of(item: &Item) -> Doc {
    let status = item
        .attributes
        .get("status")
        .and_then(|v| v.as_enum().or_else(|| v.as_text()))
        .cloned();
    Doc {
        id: item.id.as_str().to_string(),
        type_id: item.item_type.as_str().to_string(),
        name: item.name.clone(),
        description: item.description.clone(),
        root: item.source.repository.clone(),
        path: item.source.file_path.clone(),
        status,
        fields: item
            .attributes
            .iter()
            .filter_map(|(name, value)| {
                let text = value
                    .as_text()
                    .or_else(|| value.as_enum())
                    .or_else(|| value.as_date())?;
                Some((name.clone(), text.clone()))
            })
            .collect(),
        relations: item
            .relationships
            .iter()
            .map(|r| {
                (
                    r.relationship_type.as_str().to_string(),
                    r.to.as_str().to_string(),
                )
            })
            .collect(),
    }
}

/// 検証の指摘の種類。sara-core の検証の 8 つの種類と 1 対 1 に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaraKind {
    DuplicateIdentifier,
    InvalidMetadata,
    BrokenReference,
    CircularReference,
    InvalidRelationship,
    RedundantRelationship,
    OrphanItem,
    InvalidId,
}

impl SaraKind {
    /// 指摘の種類の契約名を返す。
    pub fn contract_name(self) -> &'static str {
        match self {
            Self::DuplicateIdentifier => "duplicate_identifier",
            Self::InvalidMetadata => "invalid_metadata",
            Self::BrokenReference => "broken_reference",
            Self::CircularReference => "circular_reference",
            Self::InvalidRelationship => "invalid_relationship",
            Self::RedundantRelationship => "redundant_relationship",
            Self::OrphanItem => "orphan_item",
            Self::InvalidId => "invalid_id",
        }
    }
}

/// 検証の指摘 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: SaraKind,
    pub message: String,
    /// 指摘に関わる item の ID。
    pub ids: Vec<String>,
    /// 指摘のファイル。分からないときは `None`。
    pub file: Option<PathBuf>,
}

/// ドキュメントグラフ。mitodoke の ID で受けて mitodoke の型で返す。
pub struct DocGraph {
    graph: KnowledgeGraph,
}

impl fmt::Debug for DocGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocGraph")
            .field("items", &self.graph.item_count())
            .finish()
    }
}

impl DocGraph {
    /// 起点から upstream へ届いた item の ID を返す。起点が無ければ `None`。
    pub fn upstream(&self, id: &str, max_depth: Option<usize>) -> Option<Vec<String>> {
        let start = ItemId::new_unchecked(id);
        reached(traverse_upstream(
            &self.graph,
            &start,
            &traversal_options(max_depth),
        ))
    }

    /// 起点から downstream へ届いた item の ID を返す。起点が無ければ `None`。
    pub fn downstream(&self, id: &str, max_depth: Option<usize>) -> Option<Vec<String>> {
        let start = ItemId::new_unchecked(id);
        reached(traverse_downstream(
            &self.graph,
            &start,
            &traversal_options(max_depth),
        ))
    }

    /// relation を張る側と張り先の ID の組を、重複を除いて ID の順に返す。
    /// 張り先の側に逆の relation で書いた辺も、同じ向きの組にする。
    pub fn links(&self, relation: &str) -> Vec<(String, String)> {
        let links: BTreeSet<_> = self
            .graph
            .relationships()
            .filter_map(|(from, to, kind)| {
                if kind.as_str() == relation {
                    Some((from, to))
                } else if kind.inverse().as_str() == relation {
                    Some((to, from))
                } else {
                    None
                }
            })
            .map(|(from, to)| (from.as_str().to_string(), to.as_str().to_string()))
            .collect();
        links.into_iter().collect()
    }
}

fn traversal_options(max_depth: Option<usize>) -> TraversalOptions {
    match max_depth {
        Some(depth) => TraversalOptions::new().with_max_depth(depth),
        None => TraversalOptions::new(),
    }
}

/// 起点を除き、複数の経路で届いた ID を 1 度だけ返す。
fn reached(result: Option<TraversalResult>) -> Option<Vec<String>> {
    let mut seen = HashSet::new();
    let ids = result?
        .items
        .into_iter()
        .filter(|node| node.depth > 0)
        .map(|node| node.item_id.as_str().to_string())
        .filter(|id| seen.insert(id.clone()))
        .collect();
    Some(ids)
}

/// 検証の結果。検証の前段で止まったときはグラフを持たない。
#[derive(Debug)]
pub struct CheckReport {
    pub findings: Vec<Finding>,
    pub graph: Option<DocGraph>,
}

/// sara-core が返した誤り。誤りの種類の名前とメッセージを持つ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind}: {message}")]
pub struct GraphError {
    pub kind: String,
    pub message: String,
}

/// 走査の結果を、strict を無効にして検証する。
pub fn check(scan: &Scan) -> Result<CheckReport, GraphError> {
    let outcome = check_items(scan.items.clone(), false).map_err(|e| failure_of(&e))?;
    let findings = outcome
        .report
        .issues
        .iter()
        .map(|issue| finding_of(&issue.error, scan))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CheckReport {
        findings,
        graph: outcome.graph.map(|graph| DocGraph { graph }),
    })
}

/// 走査の結果から、検証せずにグラフを組み立てる。
pub fn build_graph(scan: &Scan) -> Result<DocGraph, GraphError> {
    KnowledgeGraphBuilder::new()
        .add_items(scan.items.clone())
        .build()
        .map(|graph| DocGraph { graph })
        .map_err(|e| failure_of(&e))
}

fn failure_of(error: &SaraError) -> GraphError {
    GraphError {
        kind: error.kind().to_string(),
        message: error.to_string(),
    }
}

/// 検証の 8 つの種類を指摘へ写し、ほかの種類は内部の誤りとして返す。
/// sara-core に種類が増えたらコンパイルの誤りで気づけるよう、wildcard の腕を書かない。
fn finding_of(error: &SaraError, scan: &Scan) -> Result<Finding, GraphError> {
    let pair = |a: &ItemId, b: &ItemId| vec![a.as_str().to_string(), b.as_str().to_string()];
    let with_file = |ids: Vec<String>| {
        let file = ids.first().and_then(|id| file_of_id(scan, id));
        (ids, file)
    };
    let (kind, (ids, file)) = match error {
        SaraError::DuplicateIdentifier { id } => (
            SaraKind::DuplicateIdentifier,
            with_file(vec![id.to_string()]),
        ),
        SaraError::InvalidMetadata { file, .. } => {
            (SaraKind::InvalidMetadata, metadata_target(file, scan))
        }
        SaraError::BrokenReference { from, to } => {
            (SaraKind::BrokenReference, with_file(pair(from, to)))
        }
        // 循環は 1 つのファイルに絞れないので、ファイルを持たない。
        SaraError::CircularReference { cycle } => {
            (SaraKind::CircularReference, (cycle_ids(cycle), None))
        }
        SaraError::InvalidRelationship { from_id, to_id, .. } => (
            SaraKind::InvalidRelationship,
            with_file(pair(from_id, to_id)),
        ),
        SaraError::RedundantRelationship { from_id, to_id } => (
            SaraKind::RedundantRelationship,
            with_file(pair(from_id, to_id)),
        ),
        SaraError::OrphanItem { id, .. } => (SaraKind::OrphanItem, with_file(vec![id.to_string()])),
        SaraError::InvalidId { id, .. } => (SaraKind::InvalidId, with_file(vec![id.clone()])),
        SaraError::InvalidFrontmatter { .. }
        | SaraError::MissingFrontmatter { .. }
        | SaraError::InvalidYaml { .. }
        | SaraError::MissingField { .. }
        | SaraError::ConfigRead { .. }
        | SaraError::InvalidConfig { .. }
        | SaraError::ItemNotFound { .. }
        | SaraError::Git(_)
        | SaraError::NonInteractiveTerminal
        | SaraError::EditFailed(_)
        | SaraError::Io(_)
        | SaraError::Gix(_) => return Err(failure_of(error)),
    };
    Ok(Finding {
        kind,
        message: error.to_string(),
        ids,
        file,
    })
}

/// `InvalidMetadata` は走査の根からの相対パスを持つので、1 つの文書に絞れたときだけ ID を返す。
/// 絞れないときは、そのパスの文書のうち走査で最初に見つけたものの絶対パスだけを返す。
fn metadata_target(file: &str, scan: &Scan) -> (Vec<String>, Option<PathBuf>) {
    let same = |d: &&Doc| d.path.display().to_string() == file;
    let docs: Vec<_> = scan.docs.iter().filter(same).collect();
    let path = docs.first().map(|doc| doc.root.join(&doc.path));
    match docs[..] {
        [doc] => (vec![doc.id.clone()], path),
        _ => (Vec::new(), path),
    }
}

/// sara-core が `" -> "` で連ねた循環の文字列から、ID を 1 度ずつ取り出す。
fn cycle_ids(cycle: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    cycle
        .split(" -> ")
        .map(str::to_string)
        .filter(|id| seen.insert(id.clone()))
        .collect()
}

/// 文書がちょうど 1 つのときだけ、その文書を返す。
fn unique_doc<'a>(mut docs: impl Iterator<Item = &'a Doc>) -> Option<&'a Doc> {
    let first = docs.next()?;
    docs.next().is_none().then_some(first)
}

/// ID を持つ文書が 1 つだけのとき、そのファイルを返す。
fn file_of_id(scan: &Scan, id: &str) -> Option<PathBuf> {
    unique_doc(scan.docs.iter().filter(|d| d.id == id)).map(|doc| doc.root.join(&doc.path))
}

/// 起票の入力。`id`・`name`・`description` を省くと sara-core が決める。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewItem {
    pub type_id: String,
    pub file: PathBuf,
    pub id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    /// 値が 1 つのフィールドの名前と値の組。
    pub text_fields: Vec<(String, String)>,
    /// 値が列のフィールドの名前と値の組。
    pub list_fields: Vec<(String, Vec<String>)>,
    /// relation の id と先の ID の列の組。
    pub relations: Vec<(String, Vec<String>)>,
}

/// 起票の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub id: String,
    pub type_id: String,
    pub file: PathBuf,
}

/// 起票の失敗。
#[derive(Debug, thiserror::Error)]
pub enum InitError {
    /// モデルに無い型の id を渡した。
    #[error("unknown item type: {type_id}")]
    UnknownType { type_id: String },
    /// ファイルにすでに frontmatter がある。
    #[error("{} already has frontmatter", file.display())]
    FrontmatterExists { file: PathBuf },
    /// ID をほかのファイルがすでに使っている。
    #[error("identifier {id} is already used by {}", file.display())]
    DuplicateId { id: String, file: PathBuf },
    /// 型に合わないオプションを渡した。
    #[error("{message}")]
    InvalidOption { message: String },
    /// ファイルの読み書きに失敗した。
    #[error("cannot read or write the item: {source}")]
    Io {
        #[source]
        source: io::Error,
    },
}

/// item を起票してファイルに書く。グラフを渡すと、採番を続け、使われている ID を拒む。
pub fn init_item(item: &NewItem, graph: Option<&DocGraph>) -> Result<Created, InitError> {
    let item_type = ItemType::from_id(&item.type_id).ok_or_else(|| InitError::UnknownType {
        type_id: item.type_id.clone(),
    })?;
    let mut config = TypeConfig::new(item_type);
    for (name, value) in &item.text_fields {
        config = config.text_field(name, value.clone());
    }
    for (name, values) in &item.list_fields {
        config = config.list_field(name, values.clone());
    }
    for (relation, targets) in &item.relations {
        config = config.relation(relation, targets.clone());
    }
    let options = InitOptions::new(item.file.clone(), config)
        .maybe_id(item.id.clone())
        .maybe_name(item.name.clone())
        .maybe_description(item.description.clone());
    let result = InitService::new()
        .init(graph.map(|g| &g.graph), &options)
        .map_err(|e| match e {
            service::InitError::FrontmatterExists(file) => InitError::FrontmatterExists { file },
            service::InitError::InvalidOption(message) => InitError::InvalidOption { message },
            service::InitError::DuplicateId { id, file } => InitError::DuplicateId { id, file },
            service::InitError::Io(source) => InitError::Io { source },
        })?;
    Ok(Created {
        id: result.id,
        type_id: result.item_type.as_str().to_string(),
        file: result.file,
    })
}

/// 型の文書の雛形が既に install されている。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the document template of {type_id} is already installed")]
pub struct TemplateInstalledError {
    pub type_id: String,
}

/// 型の文書の雛形（Tera の文字列）を install する。1 つのプロセスで 1 度だけ、最初の起票より前に呼ぶ。
pub fn install_template(type_id: &str, source: String) -> Result<(), TemplateInstalledError> {
    generator::install_overrides(vec![TemplateOverride {
        type_id: type_id.to_string(),
        source,
    }])
    .map_err(|_| TemplateInstalledError {
        type_id: type_id.to_string(),
    })
}

/// frontmatter の変更 1 つ。`entry` は `key:` の行と値の行を改行で区切った文字列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    Set { key: String, entry: String },
    Remove { key: String },
}

/// `patch` の失敗。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct PatchError {
    pub message: String,
}

/// 文書の文字列の、変えるキーの entry だけを書き換えた文字列を返す。`file` は誤りに示すだけで、読み書きしない。
pub fn patch(content: &str, edits: &[Edit], file: &Path) -> Result<String, PatchError> {
    let edits: Vec<_> = edits
        .iter()
        .map(|edit| match edit {
            Edit::Set { key, entry } => FrontmatterEdit::Set {
                key: key.clone(),
                entry: entry.clone(),
            },
            Edit::Remove { key } => FrontmatterEdit::Remove { key: key.clone() },
        })
        .collect();
    parser::patch_frontmatter(content, &edits, file).map_err(|e| PatchError {
        message: e.to_string(),
    })
}

/// 文書の文字列から、キーの entry を `Edit::Set` に戻せる形で返す。
pub fn entry_of(content: &str, key: &str) -> Option<String> {
    parser::frontmatter_entry(content, key)
}

/// 文書の文字列が frontmatter で始まるかを返す。
pub fn has_frontmatter(content: &str) -> bool {
    parser::has_frontmatter(content)
}

/// frontmatter の YAML の部分を切り出せなかった理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BlockError {
    /// 先頭の空白を除いて `---` で始まるが、1 行目が前後の空白を除いて `---` だけの行でない。
    #[error("the opening `---` of the frontmatter is not alone on the first line")]
    MisplacedOpening,
    /// 開きの `---` のあとに閉じの `---` が無い。
    #[error("the closing `---` of the frontmatter is missing")]
    Unclosed,
    /// sara-core が、上の 2 つのほかの誤りを返した。
    #[error("cannot extract the frontmatter: {message}")]
    Other { message: String },
}

/// 文書の文字列から frontmatter の YAML の部分を返す。`has_frontmatter` が偽なら `None` を返す。
/// YAML の部分は sara-core が返したままで、末尾の改行を持たず、CRLF は LF になる。
pub fn frontmatter_block(content: &str) -> Result<Option<String>, BlockError> {
    if !parser::has_frontmatter(content) {
        return Ok(None);
    }
    parser::extract_frontmatter(content, Path::new(""))
        .map(Some)
        .map_err(|e| match e {
            SaraError::MissingFrontmatter { .. } => BlockError::MisplacedOpening,
            SaraError::InvalidFrontmatter { .. } => BlockError::Unclosed,
            other => BlockError::Other {
                message: other.to_string(),
            },
        })
}

/// 生成した sara.toml を sara-core の設定の読み取りで読み、その `strict_mode` で走査の結果を検証した合否を返す。
/// 読み飛ばしは検証に渡らないので、合否に入らない。
#[cfg(test)]
pub fn passes_under_sara_toml(sara_toml: &str, scan: &Scan) -> bool {
    let dir = tempfile::tempdir().expect("create temporary directory");
    let path = dir.path().join("sara.toml");
    std::fs::write(&path, sara_toml).expect("write sara.toml");
    let config = sara_core::config::load_config(&path).expect("sara-core reads sara.toml");
    check_items(scan.items.clone(), config.validation.strict_mode)
        .expect("validation runs")
        .report
        .is_valid()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::testutil::install_test_model;

    const REQ_001: &str =
        "---\nid: \"REQ-001\"\ntype: requirement\nname: \"要件\"\nstatus: stable\n---\n# 要件\n";
    const DSG_001: &str = "---\nid: \"DSG-001\"\ntype: design\nname: \"設計\"\nsatisfies:\n  - \"REQ-001\"\n---\n# 設計\n";

    fn write_files(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in files {
            fs::write(dir.path().join(name), content).unwrap();
        }
        dir
    }

    fn scan_dir(dir: &tempfile::TempDir) -> Scan {
        install_test_model();
        scan(&[dir.path().to_path_buf()])
    }

    #[test]
    fn second_install_model_returns_error() {
        let path = install_test_model();

        let result = install_model_str("item_types: []\nrelations: []\n", path);

        assert!(
            matches!(&result, Err(ModelError::InstallFailed { path: p }) if p == path),
            "{result:?}"
        );
    }

    #[test]
    fn install_model_str_reports_invalid_model() {
        let result = install_model_str("item_types: [\n", Path::new("/work/mitodoke.yaml"));

        assert!(
            matches!(&result, Err(ModelError::Invalid { message }) if message.contains("/work/mitodoke.yaml")),
            "{result:?}"
        );
    }

    #[test]
    fn scan_maps_single_valued_fields() {
        let req = REQ_001.replace("status: stable", "status: stable\nspecification: \"仕様\"");
        let note = "---\nid: \"NOTE-001\"\ntype: note\nname: \"メモ\"\ndue: \"2026-12-19\"\naliases: [\"別名\"]\n---\n";
        let dir = write_files(&[("req.md", &req), ("dsg.md", DSG_001), ("note.md", note)]);

        let mut docs = scan_dir(&dir).docs;
        docs.sort_by(|a, b| a.id.cmp(&b.id));

        let fields: Vec<_> = docs.iter().map(|d| d.fields.clone()).collect();
        assert_eq!(
            fields,
            [
                BTreeMap::new(),
                BTreeMap::from([("due".to_string(), "2026-12-19".to_string())]),
                BTreeMap::from([
                    ("specification".to_string(), "仕様".to_string()),
                    ("status".to_string(), "stable".to_string()),
                ]),
            ]
        );
    }

    #[test]
    fn scan_maps_items_to_docs() {
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", DSG_001)]);

        let mut docs = scan_dir(&dir).docs;
        docs.sort_by(|a, b| a.id.cmp(&b.id));

        let ids: Vec<_> = docs.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["DSG-001", "REQ-001"]);
        let (dsg, req) = (&docs[0], &docs[1]);
        assert_eq!(req.type_id, "requirement");
        assert_eq!(req.name, "要件");
        assert_eq!(req.status.as_deref(), Some("stable"));
        assert_eq!(req.root, dir.path());
        assert_eq!(req.path, Path::new("req.md"));
        assert_eq!(
            dsg.relations,
            [("satisfies".to_string(), "REQ-001".to_string())]
        );
    }

    #[test]
    fn scan_reports_missing_root_as_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        install_test_model();

        let result = scan(std::slice::from_ref(&missing));

        assert!(result.docs.is_empty());
        let paths: Vec<_> = result.skipped.iter().map(|s| s.path.clone()).collect();
        assert_eq!(paths, [missing]);
    }

    #[test]
    fn scan_skips_unreadable_files_and_ignores_files_without_frontmatter() {
        let dir = write_files(&[
            ("req.md", REQ_001),
            (
                "unknown-type.md",
                "---\nid: \"REQ-002\"\ntype: nosuch\nname: \"型が不明\"\n---\n",
            ),
            (
                "bad-enum.md",
                "---\nid: \"REQ-003\"\ntype: requirement\nname: \"範囲外\"\nstatus: bogus\n---\n",
            ),
            ("no-frontmatter.md", "# frontmatter の無い文書\n"),
        ]);

        let result = scan_dir(&dir);

        let ids: Vec<_> = result.docs.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["REQ-001"]);
        let mut skipped: Vec<_> = result
            .skipped
            .iter()
            .map(|s| s.path.file_name().unwrap().to_str().unwrap())
            .collect();
        skipped.sort_unstable();
        assert_eq!(skipped, ["bad-enum.md", "unknown-type.md"]);
    }

    fn findings_of(report: &CheckReport, kind: SaraKind) -> Vec<&Finding> {
        report.findings.iter().filter(|f| f.kind == kind).collect()
    }

    #[test]
    fn check_reports_broken_reference() {
        let dsg = DSG_001.replace("REQ-001", "REQ-999");
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", &dsg)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let broken = findings_of(&report, SaraKind::BrokenReference);
        assert_eq!(broken.len(), 1, "{report:?}");
        assert_eq!(broken[0].ids, ["DSG-001", "REQ-999"]);
        assert_eq!(broken[0].file, Some(dir.path().join("dsg.md")));
        assert!(report.graph.is_some());
    }

    #[test]
    fn check_reports_orphan_item() {
        let dsg = "---\nid: \"DSG-001\"\ntype: design\nname: \"接続漏れ\"\n---\n";
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", dsg)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let orphans = findings_of(&report, SaraKind::OrphanItem);
        assert_eq!(orphans.len(), 1, "{report:?}");
        assert_eq!(orphans[0].ids, ["DSG-001"]);
        assert_eq!(orphans[0].file, Some(dir.path().join("dsg.md")));
        assert!(report.graph.is_some());
    }

    #[test]
    fn check_reports_duplicate_identifier_without_graph() {
        let dir = write_files(&[("a.md", REQ_001), ("b.md", REQ_001)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let duplicates = findings_of(&report, SaraKind::DuplicateIdentifier);
        assert_eq!(duplicates.len(), 1, "{report:?}");
        assert_eq!(duplicates[0].ids, ["REQ-001"]);
        assert_eq!(duplicates[0].file, None);
        assert!(report.graph.is_none());
    }

    const VAGUE_SPEC: &str = "specification: \"曖昧な要件\"\nstatus: stable";

    #[test]
    fn check_reports_invalid_metadata_without_graph() {
        let req = REQ_001.replace("status: stable", VAGUE_SPEC);
        let dir = write_files(&[("req.md", &req)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let invalid = findings_of(&report, SaraKind::InvalidMetadata);
        assert_eq!(invalid.len(), 1, "{report:?}");
        assert_eq!(invalid[0].ids, ["REQ-001"]);
        assert_eq!(invalid[0].file, Some(dir.path().join("req.md")));
        assert!(report.graph.is_none());
    }

    #[test]
    fn check_returns_the_absolute_path_of_ambiguous_metadata_file() {
        let req_1 = REQ_001.replace("status: stable", VAGUE_SPEC);
        let req_2 = req_1.replace("REQ-001", "REQ-002");
        let (a, b) = (
            write_files(&[("req.md", &req_1)]),
            write_files(&[("req.md", &req_2)]),
        );
        install_test_model();

        let report = check(&scan(&[a.path().to_path_buf(), b.path().to_path_buf()])).unwrap();

        let invalid = findings_of(&report, SaraKind::InvalidMetadata);
        assert_eq!(invalid.len(), 2, "{report:?}");
        let file = a.path().join("req.md");
        assert!(
            invalid
                .iter()
                .all(|f| f.ids.is_empty() && f.file.as_ref() == Some(&file)),
            "{invalid:?}"
        );
    }

    #[test]
    fn check_reports_circular_reference_with_ids() {
        let d1 = DSG_001.replace("REQ-001", "DSG-002");
        let d2 = DSG_001
            .replace("DSG-001", "DSG-002")
            .replace("REQ-001", "DSG-001");
        let dir = write_files(&[("req.md", REQ_001), ("d1.md", &d1), ("d2.md", &d2)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let cycles = findings_of(&report, SaraKind::CircularReference);
        assert_eq!(cycles.len(), 1, "{report:?}");
        let mut ids = cycles[0].ids.clone();
        ids.sort_unstable();
        assert_eq!(ids, ["DSG-001", "DSG-002"]);
        assert_eq!(cycles[0].file, None);
    }

    #[test]
    fn check_reports_self_loop_with_single_id() {
        let dsg = DSG_001.replace("REQ-001", "DSG-001");
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", &dsg)]);

        let report = check(&scan_dir(&dir)).unwrap();

        let cycles = findings_of(&report, SaraKind::CircularReference);
        assert_eq!(cycles.len(), 1, "{report:?}");
        assert_eq!(cycles[0].ids, ["DSG-001"]);
        assert_eq!(cycles[0].file, None);
    }

    #[test]
    fn graph_returns_each_id_once_across_paths() {
        let d2 = DSG_001.replace("DSG-001", "DSG-002");
        let d3 = "---\nid: \"DSG-003\"\ntype: design\nname: \"合流\"\nsatisfies:\n  - \"DSG-001\"\n  - \"DSG-002\"\n---\n";
        let dir = write_files(&[
            ("req.md", REQ_001),
            ("d1.md", DSG_001),
            ("d2.md", &d2),
            ("d3.md", d3),
        ]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        let mut up = graph.upstream("DSG-003", None).unwrap();
        up.sort_unstable();
        assert_eq!(up, ["DSG-001", "DSG-002", "REQ-001"]);
        let mut down = graph.downstream("REQ-001", None).unwrap();
        down.sort_unstable();
        assert_eq!(down, ["DSG-001", "DSG-002", "DSG-003"]);
    }

    #[test]
    fn links_point_from_the_holder_to_the_target_whichever_side_wrote_them() {
        let req_002 = REQ_001.replace("REQ-001", "REQ-002").replace(
            "status: stable\n",
            "status: stable\nis_satisfied_by:\n  - \"DSG-001\"\n",
        );
        let dir = write_files(&[("r1.md", REQ_001), ("r2.md", &req_002), ("d1.md", DSG_001)]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        assert_eq!(
            graph.links("satisfies"),
            [("DSG-001", "REQ-001"), ("DSG-001", "REQ-002")]
                .map(|(from, to)| (from.to_string(), to.to_string()))
        );
    }

    #[test]
    fn links_return_a_relation_written_on_both_sides_once() {
        let req = REQ_001.replace(
            "status: stable\n",
            "status: stable\nis_satisfied_by:\n  - \"DSG-001\"\n",
        );
        let dir = write_files(&[("req.md", &req), ("dsg.md", DSG_001)]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        assert_eq!(
            graph.links("satisfies"),
            [("DSG-001".to_string(), "REQ-001".to_string())]
        );
    }

    #[test]
    fn links_leave_out_other_relations() {
        let dir = write_files(&[("req.md", REQ_001), ("dsg.md", DSG_001)]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        assert_eq!(graph.links("covers"), []);
    }

    #[test]
    fn sara_kind_returns_contract_names() {
        let names: Vec<_> = [
            SaraKind::DuplicateIdentifier,
            SaraKind::InvalidMetadata,
            SaraKind::BrokenReference,
            SaraKind::CircularReference,
            SaraKind::InvalidRelationship,
            SaraKind::RedundantRelationship,
            SaraKind::OrphanItem,
            SaraKind::InvalidId,
        ]
        .into_iter()
        .map(SaraKind::contract_name)
        .collect();

        assert_eq!(
            names,
            [
                "duplicate_identifier",
                "invalid_metadata",
                "broken_reference",
                "circular_reference",
                "invalid_relationship",
                "redundant_relationship",
                "orphan_item",
                "invalid_id",
            ]
        );
    }

    #[test]
    fn graph_traverses_upstream_and_downstream_without_origin() {
        let dsg_002 = DSG_001.replace("DSG-001", "DSG-002");
        let dir = write_files(&[("req.md", REQ_001), ("d1.md", DSG_001), ("d2.md", &dsg_002)]);

        let graph = build_graph(&scan_dir(&dir)).unwrap();

        assert_eq!(graph.upstream("DSG-001", None).unwrap(), ["REQ-001"]);
        let mut down = graph.downstream("REQ-001", None).unwrap();
        down.sort_unstable();
        assert_eq!(down, ["DSG-001", "DSG-002"]);
        assert_eq!(
            graph.downstream("REQ-001", Some(0)).unwrap(),
            Vec::<String>::new()
        );
        assert!(graph.upstream("REQ-999", None).is_none());
    }

    /// `spec` が `note` へ `describes` を張り、`note` が何も宣言しないモデル。
    const ONE_WAY_MODEL: &str = "item_types:
  - id: spec
    display_name: Spec
    prefix: SPEC
    id_format: '{prefix}-{uuid4}'
    fields:
      - {name: due, display_name: Due, field_type: date, required: true}
    allowed_targets:
      - {relation: describes, targets: [note]}
  - id: note
    display_name: Note
    prefix: NOTE
    id_format: '{prefix}-{seq:03}'
relations:
  - {id: describes, display_name: D, inverse: is_described_by, direction: upstream, primary: true}
  - {id: is_described_by, display_name: I, inverse: describes, direction: downstream, primary: false}
";

    fn names(relations: &BTreeSet<String>) -> Vec<&str> {
        relations.iter().map(String::as_str).collect()
    }

    #[test]
    fn model_schema_accepts_inverse_names_only_on_the_target_type() {
        let model = model_schema_from(ONE_WAY_MODEL);

        let accepted = |id: &str| names(&model.of(id).unwrap().accepted_relations);
        assert_eq!(accepted("spec"), ["describes"]);
        assert_eq!(accepted("note"), ["is_described_by"]);
        assert_eq!(names(&model.relations), ["describes", "is_described_by"]);
    }

    #[test]
    fn model_schema_returns_fields_of_each_type() {
        let model = model_schema_from(ONE_WAY_MODEL);

        assert_eq!(
            model.of("spec").unwrap().fields,
            [FieldSchema {
                name: "due".to_string(),
                required: true,
                kind: FieldKind::Date,
                placeholder: None,
            }]
        );
        assert_eq!(model.of("nosuch"), None);
    }

    #[test]
    fn model_schema_reads_the_installed_model() {
        install_test_model();

        let model = model_schema();

        let ids: Vec<_> = model.types.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["requirement", "design", "note", "use_case"]);
        assert_eq!(names(&model.relations), ["is_satisfied_by", "satisfies"]);
    }

    #[test]
    fn uuid_id_is_kept_only_for_formats_ending_with_a_uuid_after_plain_text() {
        let uuid_id_of = |format: &str| {
            let yaml = ONE_WAY_MODEL.replace("{prefix}-{uuid4}", format);
            model_schema_from(&yaml).of("spec").unwrap().uuid_id.clone()
        };
        let uuid_id = |head: &str, version| {
            Some(UuidId {
                head: head.to_string(),
                version,
            })
        };

        assert_eq!(uuid_id_of("{prefix}-{uuid4}"), uuid_id("SPEC-", '4'));
        assert_eq!(uuid_id_of("{prefix}-{uuid7}"), uuid_id("SPEC-", '7'));
        assert_eq!(uuid_id_of("{prefix}_x.{uuid4}"), uuid_id("SPEC_x.", '4'));
        assert_eq!(uuid_id_of("{prefix}-{uuid4}-x"), None);
        assert_eq!(uuid_id_of("{prefix}-{seq}-{uuid4}"), None);
        assert_eq!(uuid_id_of("{prefix}-{seq:03}"), None);
    }

    #[test]
    fn type_schema_returns_fields_in_model_order_and_relations() {
        install_test_model();

        let requirement = type_schema("requirement").unwrap();
        let design = type_schema("design").unwrap();

        assert_eq!(
            requirement.fields,
            [
                FieldSchema {
                    name: "status".to_string(),
                    required: false,
                    kind: FieldKind::Enum(vec![
                        "draft".to_string(),
                        "stable".to_string(),
                        "deprecated".to_string()
                    ]),
                    placeholder: None,
                },
                FieldSchema {
                    name: "specification".to_string(),
                    required: false,
                    kind: FieldKind::Text,
                    placeholder: None,
                },
            ]
        );
        assert!(requirement.relations.is_empty());
        assert_eq!(design.relations, ["satisfies"]);
        assert_eq!(type_schema("nosuch"), None);
    }

    #[test]
    fn resolve_type_takes_the_id_the_hyphenated_id_and_the_lowercase_prefix() {
        install_test_model();

        for name in ["requirement", "req"] {
            assert_eq!(resolve_type(name).as_deref(), Some("requirement"), "{name}");
        }
        assert_eq!(resolve_type("dsg").as_deref(), Some("design"));
        for name in ["use_case", "use-case", "uc"] {
            assert_eq!(resolve_type(name).as_deref(), Some("use_case"), "{name}");
        }
        for name in ["REQ", "Requirement", "requirements", "nosuch", ""] {
            assert_eq!(resolve_type(name), None, "{name}");
        }
        assert!(is_item_id("REQ-1_a"));
        for value in ["", "a b", "a\"b", "{% x"] {
            assert!(!is_item_id(value), "{value}");
        }
    }

    #[test]
    fn init_item_writes_new_item() {
        install_test_model();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("req.md");
        let new = NewItem {
            type_id: "requirement".to_string(),
            file: file.clone(),
            id: Some("REQ-001".to_string()),
            name: Some("要件".to_string()),
            text_fields: vec![("status".to_string(), "draft".to_string())],
            ..NewItem::default()
        };

        let created = init_item(&new, None).unwrap();

        assert_eq!(created.id, "REQ-001");
        assert_eq!(created.type_id, "requirement");
        assert_eq!(created.file, file);
        let docs = scan(&[dir.path().to_path_buf()]).docs;
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].status.as_deref(), Some("draft"));
    }

    #[test]
    fn init_item_writes_relations_and_rejects_used_id_with_graph() {
        let dir = write_files(&[("req.md", REQ_001)]);
        let graph = build_graph(&scan_dir(&dir)).unwrap();
        let new = NewItem {
            type_id: "design".to_string(),
            file: dir.path().join("dsg.md"),
            id: Some("DSG-001".to_string()),
            name: Some("設計".to_string()),
            relations: vec![("satisfies".to_string(), vec!["REQ-001".to_string()])],
            ..NewItem::default()
        };
        let used = NewItem {
            file: dir.path().join("other.md"),
            id: Some("REQ-001".to_string()),
            ..new.clone()
        };

        init_item(&new, Some(&graph)).unwrap();

        let docs = scan(&[dir.path().to_path_buf()]).docs;
        let dsg = docs.iter().find(|d| d.id == "DSG-001").unwrap();
        assert_eq!(
            dsg.relations,
            [("satisfies".to_string(), "REQ-001".to_string())]
        );
        let result = init_item(&used, Some(&graph));
        assert!(
            matches!(&result, Err(InitError::DuplicateId { id, .. }) if id == "REQ-001"),
            "{result:?}"
        );
        assert!(!dir.path().join("other.md").exists());
    }

    #[test]
    fn init_item_rejects_unknown_type() {
        install_test_model();
        let dir = tempfile::tempdir().unwrap();
        let new = NewItem {
            type_id: "nosuch".to_string(),
            file: dir.path().join("x.md"),
            ..NewItem::default()
        };

        let result = init_item(&new, None);
        assert!(
            matches!(&result, Err(InitError::UnknownType { type_id }) if type_id == "nosuch"),
            "{result:?}"
        );
    }

    #[test]
    fn init_item_rejects_file_with_frontmatter() {
        install_test_model();
        let dir = write_files(&[("req.md", REQ_001)]);
        let file = dir.path().join("req.md");
        let new = NewItem {
            type_id: "requirement".to_string(),
            file: file.clone(),
            id: Some("REQ-002".to_string()),
            ..NewItem::default()
        };

        let result = init_item(&new, None);

        assert!(
            matches!(&result, Err(InitError::FrontmatterExists { file: f }) if *f == file),
            "{result:?}"
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), REQ_001);
    }

    const COMMENTED: &str = "---\nid: \"REQ-001\"  # 行末のコメント\ntype: requirement\n# 列 0 のコメント\nname: '要件'\nstatus: draft\n---\n# 本文\n";

    #[test]
    fn patch_keeps_other_lines_and_comments() {
        let edits = [Edit::Set {
            key: "status".to_string(),
            entry: "status: stable".to_string(),
        }];

        let patched = patch(COMMENTED, &edits, Path::new("req.md")).unwrap();

        assert_eq!(
            patched,
            COMMENTED.replace("status: draft", "status: stable")
        );
    }

    #[test]
    fn patch_writes_nested_verified_entry() {
        let before = "---\nid: \"REQ-001\"\nverified:\n  - by: \"a\"\n    at: \"2026-12-01T09:00:00+09:00\"\nname: \"要件\"\n---\n";
        let entry = "verified:\n  - by: \"a\"\n    at: \"2026-12-01T09:00:00+09:00\"\n  - by: \"b\"\n    at: \"2026-12-12T09:00:00+09:00\"";
        let edits = [Edit::Set {
            key: "verified".to_string(),
            entry: entry.to_string(),
        }];

        let patched = patch(before, &edits, Path::new("req.md")).unwrap();

        let expected = format!("---\nid: \"REQ-001\"\n{entry}\nname: \"要件\"\n---\n");
        assert_eq!(patched, expected);
        assert_eq!(entry_of(&patched, "verified").as_deref(), Some(entry));
    }

    #[test]
    fn patch_removes_key_and_rejects_document_without_frontmatter() {
        let edits = [Edit::Remove {
            key: "status".to_string(),
        }];

        let patched = patch(COMMENTED, &edits, Path::new("req.md")).unwrap();

        assert_eq!(patched, COMMENTED.replace("status: draft\n", ""));
        assert!(patch("# 本文\n", &edits, Path::new("req.md")).is_err());
    }

    #[test]
    fn has_frontmatter_detects_opening_delimiter() {
        assert!(has_frontmatter(COMMENTED));
        assert!(!has_frontmatter("# 本文\n"));
    }

    const WITH: &str = "---\nid: \"REQ-001\"\n---\n# 本文\n";
    const WITHOUT: &str = "# 本文\n";
    const UNCLOSED: &str = "---\nid: \"REQ-001\"\n# 本文\n";
    const SPACED: &str = "  ---\t\nid: \"REQ-001\"\n --- \n# 本文\n";
    const LEADING_BLANK: &str = "\n---\nid: \"REQ-001\"\n---\n";
    const CRLF: &str = "---\r\nid: x\r\n---\r\n";
    const EMPTY_BLOCK: &str = "---\n---";

    #[test]
    fn frontmatter_block_is_none_exactly_without_frontmatter() {
        for content in [
            WITH,
            WITHOUT,
            UNCLOSED,
            SPACED,
            LEADING_BLANK,
            CRLF,
            EMPTY_BLOCK,
            "----\n",
            "---x\n",
            "",
            "\u{feff}---\nid: x\n---\n",
        ] {
            let has = !matches!(frontmatter_block(content), Ok(None));

            assert_eq!(has, has_frontmatter(content), "{content:?}");
        }
    }

    #[test]
    fn frontmatter_block_returns_yaml_between_delimiters() {
        let some = |s: &str| Ok(Some(s.to_string()));

        assert_eq!(frontmatter_block(WITH), some("id: \"REQ-001\""));
        assert_eq!(frontmatter_block(SPACED), some("id: \"REQ-001\""));
        assert_eq!(frontmatter_block(CRLF), some("id: x"));
        assert_eq!(frontmatter_block(EMPTY_BLOCK), some(""));
        assert_eq!(
            frontmatter_block("---\nid: x\n---\n# 本文\n---\nあと\n"),
            some("id: x")
        );
        assert_eq!(frontmatter_block(WITHOUT), Ok(None));
    }

    #[test]
    fn frontmatter_block_distinguishes_misplaced_opening_and_unclosed() {
        for content in [UNCLOSED, "---\n", "---\nid: x\n--- trailing\n"] {
            assert_eq!(
                frontmatter_block(content),
                Err(BlockError::Unclosed),
                "{content:?}"
            );
        }
        for content in [LEADING_BLANK, "----\n", "---x\n"] {
            assert_eq!(
                frontmatter_block(content),
                Err(BlockError::MisplacedOpening),
                "{content:?}"
            );
        }
    }

    const SOURCE: &str = "item_types:
  - id: note
    display_name: Note
    prefix: NOTE
    id_format: '{prefix}-{uuid4}'
    fields:
      - &kind
        name: kind
        display_name: Kind
        field_type: !enum
          values: [a, b]
        required: true
      - name: tags
        display_name: Tags
        field_type: !list text
  - id: memo
    display_name: Memo
    prefix: MEMO
    id_format: '{prefix}-{uuid4}'
    fields:
      - *kind
relations: []
";

    #[test]
    fn render_model_keeps_tags_and_expands_aliases() {
        let yaml = render_model(SOURCE).unwrap();

        assert!(yaml.contains("field_type: !enum"), "{yaml}");
        assert!(yaml.contains("field_type: !list text"), "{yaml}");
        assert!(!yaml.contains('&'), "{yaml}");
        assert_eq!(render_model(&yaml).unwrap(), yaml);
    }

    #[test]
    fn render_model_returns_only_the_reason_of_sara_core() {
        let broken = SOURCE.replace(
            "relations: []",
            "relations:\n  - {id: r, display_name: R, inverse: missing, direction: upstream, primary: true}",
        );

        let error = render_model(&broken).unwrap_err();

        assert_eq!(error.message, "relation 'r' has unknown inverse 'missing'");
        let unreadable = render_model("item_types: [{id: x}]\nrelations: []\n").unwrap_err();
        assert_eq!(unreadable.message, "missing field `display_name`");
        let nested = render_model(
            "item_types:\n  - {id: x, display_name: X, prefix: X, id_format: '{prefix}-{uuid4}', fields: [{name: f}]}\nrelations: []\n",
        )
        .unwrap_err();
        assert_eq!(nested.message, "missing field `display_name`");
        let relation = render_model("item_types: []\nrelations:\n  - {id: r, display_name: R, inverse: r, direction: up, primary: true}\n").unwrap_err();
        assert!(
            relation.message.starts_with("unknown variant `up`"),
            "{relation}"
        );
        assert!(!relation.message.contains("at line"), "{relation}");
        let id_format = render_model(&SOURCE.replace("{prefix}-{uuid4}", "{prefix}")).unwrap_err();
        let expected = "type 'note' has an invalid id_format '{prefix}': ";
        assert!(id_format.message.starts_with(expected), "{id_format}");
    }
}
