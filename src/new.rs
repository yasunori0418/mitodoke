//! サブコマンド new。型・slug・置き場所と区切りの後のオプションを検査してから、sara-core の起票と
//! 実行時に差し替えた型の雛形で、item を新しいファイルとして書く。拒んだ起票は何も残さない。

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::builtin;
use crate::config::{self, Config, ConfigFile};
use crate::frontmatter::{self, GeneratedByError};
use crate::generate::{self, GenerateError};
use crate::human_id::{self, HumanIdError};
use crate::index::INDEX_FILE;
use crate::load::{self, LoadError, UnreadableError};
use crate::sara::{self, DocGraph, FieldKind, FieldSchema, TemplateInstalledError, TypeSchema};
use crate::time;

/// `generated.by` の値を渡す環境変数。
pub const GENERATED_BY_ENV: &str = "MITODOKE_GENERATED_BY";

/// 起票の引数。
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub type_id: &'a str,
    pub slug: &'a str,
    /// 設定ファイルのあるディレクトリからの相対パスとして読む置き場所。
    pub location: &'a str,
    /// `--` の前の `--by` の値。
    pub by: Option<&'a str>,
    /// `--` の後の引数。
    pub options: &'a [String],
}

/// 起票が読む暗黙の入力。
#[derive(Debug, Clone)]
pub struct Environment<'a> {
    /// 環境変数 `MITODOKE_GENERATED_BY` の値。指定が無ければ `None`。
    pub generated_by: Option<OsString>,
    /// 端末からの実行か。
    pub terminal: bool,
    /// 識別子のコマンドの作業ディレクトリ。
    pub working_dir: &'a Path,
    /// `generated.at` に書く、書く書式の時刻。
    pub at: String,
}

/// 起票が実際に使った暗黙の入力。起票が後の段で失敗しても、使った値は残る。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Used {
    pub generated_by_env: Option<String>,
    pub human_id: Option<String>,
}

/// 書いた item。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub id: String,
    /// 設定ファイルのあるディレクトリからの相対パス。`<置き場所>/<slug>.md` の置き場所は畳んだ形である。
    pub file: PathBuf,
}

/// 起票の誤り。
#[derive(Debug, thiserror::Error)]
pub enum NewError {
    #[error(transparent)]
    Generate(#[from] GenerateError),
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Unreadable(#[from] UnreadableError),
    /// new の規則か sara-core の起票が拒んだ。
    #[error(transparent)]
    Rejected(#[from] RejectionError),
    #[error(transparent)]
    HumanId(#[from] HumanIdError),
    /// 型の雛形を install できない。
    #[error(transparent)]
    Template(#[from] TemplateInstalledError),
    /// ディレクトリかファイルを書けない。パスは絶対パスである。
    #[error("cannot write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// 起票を拒んだ理由。パスは絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RejectionError {
    #[error("`{type_id}` is not a type of the model")]
    UnknownType { type_id: String },
    #[error(
        "slug `{slug}` is not made of lowercase letters, digits and hyphens, or starts with a hyphen"
    )]
    Slug { slug: String },
    #[error("slug `index` is the name of the generated index.md")]
    IndexSlug,
    #[error("location `{location}` is not a relative path inside the config directory")]
    NotRelative { location: String },
    #[error("location `{location}` is not the location of {type_id}, {expected}")]
    Mismatch {
        location: String,
        type_id: String,
        expected: String,
    },
    #[error(
        "location `{location}` is not {}/<category> with a category of the config file",
        builtin::TEST_ROOT
    )]
    NotCategory { location: String },
    #[error("location `{location}` is outside the scanned directory {scan_root}")]
    OutsideScanRoot { location: String, scan_root: String },
    #[error("location `{location}` is inside the location of {type_id}")]
    OtherLocation { location: String, type_id: String },
    #[error(
        "location `{location}` is inside {}, which holds only test items",
        builtin::TEST_ROOT
    )]
    TestRoot { location: String },
    #[error("`{token}` after -- is not an option")]
    NotAnOption { token: String },
    #[error("`{option}` is not a field of {type_id}")]
    UnknownOption { option: String, type_id: String },
    #[error("`{option}` is given more than once")]
    Repeated { option: String },
    #[error("`{option}` needs a value")]
    MissingValue { option: String },
    #[error("`{option}` has an empty value")]
    EmptyValue { option: String },
    #[error("`{option}` has a line break or a control character")]
    ControlCharacter { option: String },
    #[error("`{option}` has `{value}`; use one of: {}", choices.join(", "))]
    NotAChoice {
        option: String,
        value: String,
        choices: Vec<String>,
    },
    #[error("`{option}` has `{value}`, which is {reason}")]
    NotTimestamp {
        option: String,
        value: String,
        reason: time::TimestampError,
    },
    #[error(
        "`{option}` has `{value}`, which is not an item ID of letters, digits, hyphens and underscores"
    )]
    NotAnId { option: String, value: String },
    #[error("{type_id} needs `{option}`")]
    Missing { type_id: String, option: String },
    #[error("generated.by from {source_name} is empty")]
    EmptyBy { source_name: &'static str },
    #[error("generated.by from {source_name} has a double quote, a backslash or a line break")]
    InvalidBy { source_name: &'static str },
    #[error("{GENERATED_BY_ENV} is not UTF-8")]
    ByNotUtf8,
    #[error(
        "generated.by needs --by or {GENERATED_BY_ENV} when stdin and stdout are not both a terminal"
    )]
    NotTerminal,
    #[error("{} already exists; new does not overwrite it", path.display())]
    Exists { path: PathBuf },
    #[error("identifier {id} is already used by {}", path.display())]
    DuplicateId { id: String, path: PathBuf },
    /// sara-core の起票が拒んだ。文は sara-core の理由である。
    #[error("{reason}")]
    Refused { reason: String },
}

/// `--by` の出どころの呼び方。
const BY_OPTION: &str = "--by";

/// 設定と item を読み、引数の item を新しいファイルとして書く。
pub fn run(
    file: &ConfigFile,
    request: Request<'_>,
    env: Environment<'_>,
    used: &mut Used,
) -> Result<Created, NewError> {
    let prepared = generate::prepare(file)?;
    let loaded = load::readable(load::load(
        &prepared.model_yaml,
        &file.path,
        &prepared.roots(),
    )?)?;
    let config = &prepared.config;
    let schema = sara::resolve_type(request.type_id)
        .and_then(|id| sara::type_schema(&id))
        .ok_or_else(|| RejectionError::UnknownType {
            type_id: request.type_id.to_string(),
        })?;
    let scan_root = prepared
        .scan_root
        .strip_prefix(&file.dir)
        .unwrap_or(&prepared.scan_root);
    let place = place_of(config, scan_root, &schema.id);
    check_slug(request.slug)?;
    let location = matched_location(config, &place, &schema.id, request.location)?;
    let options = read_options(&schema, request.options)?;
    let values = values_of(&schema, &options)?;
    let description = options
        .description
        .clone()
        .ok_or_else(|| RejectionError::Missing {
            type_id: schema.id.clone(),
            option: "--description".to_string(),
        })?;
    let explicit = explicit_by(request.by, env.generated_by)?;
    let relative = location.join(format!("{}.md", request.slug));
    let path = file.dir.join(&relative);
    if fs::symlink_metadata(&path).is_ok() {
        return Err(RejectionError::Exists { path }.into());
    }
    let by = match explicit {
        Some(by) => {
            if request.by.is_none() {
                used.generated_by_env = Some(by.clone());
            }
            by
        }
        None if !env.terminal => return Err(RejectionError::NotTerminal.into()),
        None => {
            let id = human_id::human_id(&config.human_id_command, env.working_dir)?;
            used.human_id = Some(id.clone());
            id
        }
    };
    let graph = loaded.unchecked_graph().map_err(LoadError::from)?;
    let name = options
        .name
        .clone()
        .unwrap_or_else(|| request.slug.to_string());
    sara::install_template(&schema.id, template(&name, &by, &env.at))?;
    let item = sara::NewItem {
        type_id: schema.id.clone(),
        file: path,
        id: options.id.clone(),
        name: Some(name),
        description: Some(description),
        text_fields: values.text,
        list_fields: values.lists,
        relations: values.relations,
    };
    let created = init(&item, Some(&graph))?;
    Ok(Created {
        id: created.id,
        file: relative,
    })
}

/// 型の置き場所。テストの型は区分のディレクトリに、置き場所を設定に持たない型は走査の範囲の中に置く。
enum Place {
    Location(PathBuf),
    Category,
    Scanned(PathBuf),
}

fn place_of(config: &Config, scan_root: &Path, type_id: &str) -> Place {
    if builtin::FIXED_LOCATION_TYPES.contains(&type_id) {
        return Place::Category;
    }
    config.locations.get(type_id).map_or_else(
        || Place::Scanned(scan_root.to_path_buf()),
        |l| Place::Location(l.path.clone()),
    )
}

/// slug は英小文字・数字・ハイフンだけの空でない文字列で、ハイフンで始まらず、`index` ではない。
fn check_slug(slug: &str) -> Result<(), RejectionError> {
    let valid = !slug.is_empty()
        && !slug.starts_with('-')
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        return Err(RejectionError::Slug {
            slug: slug.to_string(),
        });
    }
    if Path::new(INDEX_FILE).file_stem() == Some(slug.as_ref()) {
        return Err(RejectionError::IndexSlug);
    }
    Ok(())
}

/// 引数の置き場所を畳み、型の置き場所に合えば畳んだ形を返す。置き場所を設定に持たない型では、
/// 走査の範囲の中で、ほかの型の置き場所とテストの置き場所の外にあれば合う。
fn matched_location(
    config: &Config,
    place: &Place,
    type_id: &str,
    location: &str,
) -> Result<PathBuf, RejectionError> {
    let arg = location.to_string();
    let folded = config::relative_location(Path::new(location)).ok_or_else(|| {
        RejectionError::NotRelative {
            location: arg.clone(),
        }
    })?;
    match place {
        Place::Location(path) if &folded == path => Ok(folded),
        Place::Location(path) => Err(RejectionError::Mismatch {
            location: arg,
            type_id: type_id.to_string(),
            expected: path.display().to_string(),
        }),
        Place::Category => {
            let in_category = folded.parent() == Some(Path::new(builtin::TEST_ROOT))
                && folded
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|c| config.test_categories.iter().any(|t| t == c));
            if in_category {
                Ok(folded)
            } else {
                Err(RejectionError::NotCategory { location: arg })
            }
        }
        Place::Scanned(root) => {
            if !folded.starts_with(root) {
                return Err(RejectionError::OutsideScanRoot {
                    location: arg,
                    scan_root: root.display().to_string(),
                });
            }
            if folded.starts_with(builtin::TEST_ROOT) {
                return Err(RejectionError::TestRoot { location: arg });
            }
            match config
                .locations
                .iter()
                .find(|(_, l)| folded.starts_with(&l.path))
            {
                Some((other, _)) => Err(RejectionError::OtherLocation {
                    location: arg,
                    type_id: other.clone(),
                }),
                None => Ok(folded),
            }
        }
    }
}

/// オプションが値を書く先。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key<'a> {
    Id,
    Name,
    Description,
    Field(&'a str),
    List(&'a str),
    Relation(&'a str),
}

impl Key<'_> {
    /// 値を 1 つ以上並べられ、同じオプションを繰り返せるか。
    fn takes_many(self) -> bool {
        matches!(self, Key::List(_) | Key::Relation(_))
    }
}

/// 区切りの後のオプションから読んだ値。
#[derive(Debug, Default)]
struct Options<'a> {
    id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    fields: BTreeMap<&'a str, String>,
    /// 列のフィールドと relation の値。オプションを繰り返せば後ろに足す。
    lists: BTreeMap<Key<'a>, Vec<String>>,
}

/// 区切りの後の引数を、`--<option> <value>` か `--<option>=<value>` の並びとして読む。
/// 列のフィールドと relation は、続く `-` で始まらない引数をすべて値にし、繰り返しを受け付ける。
fn read_options<'a>(
    schema: &'a TypeSchema,
    tokens: &[String],
) -> Result<Options<'a>, RejectionError> {
    let mut options = Options::default();
    let mut seen = BTreeSet::new();
    let mut rest = tokens.iter().peekable();
    while let Some(token) = rest.next() {
        if !token.starts_with('-') {
            return Err(RejectionError::NotAnOption {
                token: token.clone(),
            });
        }
        let (option, inline) = match token.split_once('=') {
            Some((option, value)) => (option, Some(value.to_string())),
            None => (token.as_str(), None),
        };
        let key = key_of(schema, option)?;
        let values = match inline {
            Some(value) => vec![value],
            None => {
                let mut values = Vec::new();
                while let Some(next) = rest.next_if(|next| !next.starts_with('-')) {
                    values.push(next.clone());
                    if !key.takes_many() {
                        break;
                    }
                }
                if values.is_empty() {
                    return Err(RejectionError::MissingValue {
                        option: option.to_string(),
                    });
                }
                values
            }
        };
        if !key.takes_many() && !seen.insert(key) {
            return Err(RejectionError::Repeated {
                option: option.to_string(),
            });
        }
        for value in &values {
            check_value(schema, key, option, value)?;
        }
        let mut values = values.into_iter();
        match key {
            Key::Id => options.id = values.next(),
            Key::Name => options.name = values.next(),
            Key::Description => options.description = values.next(),
            Key::Field(name) => {
                options.fields.extend(values.next().map(|v| (name, v)));
            }
            Key::List(_) | Key::Relation(_) => options.lists.entry(key).or_default().extend(values),
        }
    }
    Ok(options)
}

/// オプションの綴りから値を書く先を決める。フィールドと relation のオプションは名前の `_` を `-` にした綴りである。
fn key_of<'a>(schema: &'a TypeSchema, option: &str) -> Result<Key<'a>, RejectionError> {
    match option {
        "--id" => return Ok(Key::Id),
        "--name" => return Ok(Key::Name),
        "--description" | "-d" => return Ok(Key::Description),
        _ => {}
    }
    let spelled = |name: &str| format!("--{}", name.replace('_', "-"));
    if let Some(field) = schema.fields.iter().find(|f| spelled(&f.name) == option) {
        return Ok(match field.kind {
            FieldKind::List(_) => Key::List(&field.name),
            _ => Key::Field(&field.name),
        });
    }
    if let Some(relation) = schema.relations.iter().find(|r| spelled(r) == option) {
        return Ok(Key::Relation(relation));
    }
    Err(RejectionError::UnknownOption {
        option: option.to_string(),
        type_id: schema.id.clone(),
    })
}

/// 値が空でなく制御文字を含まず、選択肢・時刻・item の参照の値ではその形であることを確かめる。
/// 列のフィールドでは要素の種類で、relation では item の参照として確かめる。
fn check_value(
    schema: &TypeSchema,
    key: Key<'_>,
    option: &str,
    value: &str,
) -> Result<(), RejectionError> {
    let option = option.to_string();
    if value.is_empty() {
        return Err(RejectionError::EmptyValue { option });
    }
    if value.chars().any(breaks_yaml) {
        return Err(RejectionError::ControlCharacter { option });
    }
    let declared = |name: &str| {
        schema
            .fields
            .iter()
            .find(|f| f.name == name)
            .map(|f| match &f.kind {
                FieldKind::List(inner) => inner.as_ref(),
                kind => kind,
            })
    };
    let kind = match key {
        Key::Field(name) | Key::List(name) => declared(name),
        Key::Relation(_) => Some(&FieldKind::ItemRef),
        Key::Id | Key::Name | Key::Description => None,
    };
    match kind {
        Some(FieldKind::Enum(choices)) if !choices.iter().any(|c| c == value) => {
            Err(RejectionError::NotAChoice {
                option,
                value: value.to_string(),
                choices: choices.clone(),
            })
        }
        Some(FieldKind::Date) => {
            time::parse(value)
                .map(|_| ())
                .map_err(|reason| RejectionError::NotTimestamp {
                    option,
                    value: value.to_string(),
                    reason,
                })
        }
        Some(FieldKind::ItemRef) if !sara::is_item_id(value) => Err(RejectionError::NotAnId {
            option,
            value: value.to_string(),
        }),
        _ => Ok(()),
    }
}

/// 制御文字と、YAML が改行や BOM として読む文字か。sara-core は frontmatter の値でこれらを escape しない。
fn breaks_yaml(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{FEFF}' | '\u{FFFE}' | '\u{FFFF}'
        )
}

/// 起票に渡すフィールドと relation の値。
#[derive(Debug, Default, PartialEq, Eq)]
struct Values {
    text: Vec<(String, String)>,
    lists: Vec<(String, Vec<String>)>,
    relations: Vec<(String, Vec<String>)>,
}

/// 渡すフィールドの値をモデルが宣言した順に返す。渡さなかった必須のフィールドには仮の値を渡し、
/// 仮の値が無ければ起票を拒む。列のフィールドの仮の値は 1 つの要素の列にする。
fn values_of(schema: &TypeSchema, options: &Options<'_>) -> Result<Values, RejectionError> {
    let mut values = Values::default();
    for field in &schema.fields {
        let name = field.name.as_str();
        let list = matches!(field.kind, FieldKind::List(_));
        let given = if list {
            options.lists.get(&Key::List(name)).cloned()
        } else {
            options.fields.get(name).map(|v| vec![v.clone()])
        };
        let value = match (given, field) {
            (Some(value), _) => value,
            (
                None,
                FieldSchema {
                    required: true,
                    placeholder: Some(placeholder),
                    ..
                },
            ) => vec![placeholder.clone()],
            (None, FieldSchema { required: true, .. }) => {
                return Err(RejectionError::Missing {
                    type_id: schema.id.clone(),
                    option: format!("--{}", name.replace('_', "-")),
                });
            }
            (None, _) => continue,
        };
        if list {
            values.lists.push((name.to_string(), value));
        } else {
            values
                .text
                .extend(value.into_iter().map(|v| (name.to_string(), v)));
        }
    }
    values.relations = schema
        .relations
        .iter()
        .filter_map(|r| {
            let targets = options.lists.get(&Key::Relation(r))?;
            Some((r.clone(), targets.clone()))
        })
        .collect();
    Ok(values)
}

/// `--by`、環境変数の順に、指定があるかで出どころを選んで値を返す。選んだ値が空か、二重引用符・
/// バックスラッシュ・改行を含めば拒む。ほかの制御文字は書くときに escape する。
fn explicit_by(
    flag: Option<&str>,
    env: Option<OsString>,
) -> Result<Option<String>, RejectionError> {
    let (value, source_name) = match (flag, env) {
        (Some(flag), _) => (flag.to_string(), BY_OPTION),
        (None, Some(env)) => (
            env.into_string().map_err(|_| RejectionError::ByNotUtf8)?,
            GENERATED_BY_ENV,
        ),
        (None, None) => return Ok(None),
    };
    match frontmatter::check_generated_by(&value) {
        Ok(()) => Ok(Some(value)),
        Err(GeneratedByError::Empty) => Err(RejectionError::EmptyBy { source_name }),
        Err(GeneratedByError::Forbidden) => Err(RejectionError::InvalidBy { source_name }),
    }
}

/// 型の文書の雛形の frontmatter。値は sara-core が渡す値を二重引用符で囲む。sara-core は選択肢と時刻の値を
/// escape せずに渡すので、雛形でバックスラッシュと二重引用符を escape する。
const FRONTMATTER_TEMPLATE: &str = r#"---
id: "{{ id }}"
type: {{ type }}
name: "{{ name }}"
description: "{{ description }}"
{%- for entry in entries %}
{%- if entry.kind == "list" %}
{{ entry.name }}:
{%- for value in entry.values %}
  - "{{ value }}"
{%- endfor %}
{%- elif entry.kind == "raw" %}
{{ entry.name }}: "{{ entry.value | replace(from="\\", to="\\\\") | replace(from="\"", to="\\\"") }}"
{%- else %}
{{ entry.name }}: "{{ entry.value }}"
{%- endif %}
{%- endfor %}
"#;

/// 型の文書の雛形。frontmatter の後ろに `generated` の 2 行を、本文に `# <name>` だけを埋め込む。
fn template(name: &str, by: &str, at: &str) -> String {
    format!(
        "{FRONTMATTER_TEMPLATE}{}\n---\n# {}\n",
        literal(&frontmatter::generated_entry(by, at)),
        literal(name)
    )
}

/// 文字列を、雛形が字のとおりに出す形にする。雛形の構文の区切りはどれも `{` で始まるので、
/// `{` をすべて `{` を出す式に置き換える。
fn literal(text: &str) -> String {
    text.replace('{', r#"{{ "{" }}"#)
}

/// 無い親のディレクトリを作ってから sara-core で起票する。拒まれるか失敗したら、作ったディレクトリを消す。
fn init(item: &sara::NewItem, graph: Option<&DocGraph>) -> Result<sara::Created, NewError> {
    let created = create_parents(&item.file)?;
    sara::init_item(item, graph).map_err(|error| {
        remove_dirs(&created);
        let path = item.file.clone();
        match error {
            sara::InitError::UnknownType { type_id } => {
                RejectionError::UnknownType { type_id }.into()
            }
            sara::InitError::FrontmatterExists { .. } => RejectionError::Exists { path }.into(),
            sara::InitError::DuplicateId { id, file } => {
                RejectionError::DuplicateId { id, path: file }.into()
            }
            sara::InitError::InvalidOption { message } => {
                RejectionError::Refused { reason: message }.into()
            }
            sara::InitError::Io { source } if source.kind() == io::ErrorKind::AlreadyExists => {
                RejectionError::Exists { path }.into()
            }
            sara::InitError::Io { source } => NewError::Write { path, source },
        }
    })
}

/// 無い祖先のディレクトリを上から 1 つずつ作り、作ったものを返す。失敗したら作ったものを消す。
fn create_parents(path: &Path) -> Result<Vec<PathBuf>, NewError> {
    let missing: Vec<&Path> = path
        .ancestors()
        .skip(1)
        .take_while(|dir| fs::symlink_metadata(dir).is_err())
        .collect();
    let mut created = Vec::new();
    for dir in missing.into_iter().rev() {
        if let Err(source) = fs::create_dir(dir) {
            remove_dirs(&created);
            return Err(NewError::Write {
                path: dir.to_path_buf(),
                source,
            });
        }
        created.push(dir.to_path_buf());
    }
    Ok(created)
}

fn remove_dirs(created: &[PathBuf]) {
    for dir in created.iter().rev() {
        let _ = fs::remove_dir(dir);
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStringExt;

    use super::*;

    fn field(
        name: &str,
        required: bool,
        kind: FieldKind,
        placeholder: Option<&str>,
    ) -> FieldSchema {
        FieldSchema {
            name: name.to_string(),
            required,
            kind,
            placeholder: placeholder.map(str::to_string),
        }
    }

    fn schema() -> TypeSchema {
        let choices =
            |values: &[&str]| FieldKind::Enum(values.iter().map(|v| v.to_string()).collect());
        TypeSchema {
            id: "solution".to_string(),
            fields: vec![
                field("owner", false, FieldKind::Text, None),
                field(
                    "tags",
                    false,
                    FieldKind::List(Box::new(FieldKind::Text)),
                    None,
                ),
                field(
                    "levels",
                    false,
                    FieldKind::List(Box::new(choices(&["low", "high"]))),
                    None,
                ),
                field("section", true, choices(&["scope", "123"]), None),
                field(
                    "status",
                    true,
                    choices(&["draft", "stable", "deprecated"]),
                    Some("stable"),
                ),
                field("stale_after", true, FieldKind::Date, None),
                field(
                    "resource",
                    true,
                    FieldKind::Text,
                    Some("path/to/test-asset"),
                ),
            ],
            relations: vec!["derives_from".to_string()],
        }
    }

    fn tokens(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| (*a).to_string()).collect()
    }

    fn rejected(args: &[&str]) -> RejectionError {
        let schema = schema();
        read_options(&schema, &tokens(args)).expect_err("拒まれる")
    }

    #[test]
    fn options_take_the_next_argument_or_the_value_after_equals() {
        let schema = schema();
        let args = tokens(&[
            "--name",
            "名前 a=b",
            "-d=説明",
            "--stale-after=2027-01-01T00:00:00+09:00",
            "--owner",
            " ",
            "--section",
            "123",
        ]);

        let options = read_options(&schema, &args).unwrap();

        assert_eq!(options.name.as_deref(), Some("名前 a=b"));
        assert_eq!(options.description.as_deref(), Some("説明"));
        assert_eq!(
            options.fields,
            BTreeMap::from([
                ("owner", " ".to_string()),
                ("section", "123".to_string()),
                ("stale_after", "2027-01-01T00:00:00+09:00".to_string()),
            ])
        );
        let split = read_options(&schema, &tokens(&["--description=a=b"])).unwrap();
        assert_eq!(split.description.as_deref(), Some("a=b"));
    }

    #[test]
    fn quotes_backslashes_and_template_syntax_are_kept_as_typed() {
        let schema = schema();
        let value = r#"a"b\c {{ id }} {% raw %} {# x"#;
        let inline = format!("--owner={value}");

        let options = read_options(
            &schema,
            &tokens(&["--name", value, "-d", value, &inline, "--tags", value]),
        )
        .unwrap();

        assert_eq!(options.name.as_deref(), Some(value));
        assert_eq!(options.description.as_deref(), Some(value));
        assert_eq!(
            options.fields,
            BTreeMap::from([("owner", value.to_string())])
        );
        assert_eq!(
            options.lists,
            BTreeMap::from([(Key::List("tags"), vec![value.to_string()])])
        );
    }

    #[test]
    fn options_outside_the_type_and_reserved_keys_are_rejected() {
        for option in [
            "--type",
            "--generated",
            "--verified",
            "--json",
            "--help",
            "--by",
            "--config",
            "--stale_after",
            "--nosuch",
            "-x",
            "-dx",
        ] {
            assert_eq!(
                rejected(&[option, "v"]),
                RejectionError::UnknownOption {
                    option: option.to_string(),
                    type_id: "solution".to_string(),
                },
                "{option}"
            );
        }
        assert_eq!(
            rejected(&["value"]),
            RejectionError::NotAnOption {
                token: "value".to_string()
            }
        );
    }

    #[test]
    fn repeated_missing_empty_and_control_values_are_rejected() {
        let option = |o: &str| o.to_string();
        assert_eq!(
            rejected(&["-d", "a", "--description", "b"]),
            RejectionError::Repeated {
                option: option("--description")
            }
        );
        assert_eq!(
            rejected(&["--owner=a", "--owner=b"]),
            RejectionError::Repeated {
                option: option("--owner")
            }
        );
        assert_eq!(
            rejected(&["--name"]),
            RejectionError::MissingValue {
                option: option("--name")
            }
        );
        assert_eq!(
            rejected(&["--name", "--owner", "x"]),
            RejectionError::MissingValue {
                option: option("--name")
            }
        );
        for args in [&["--name="][..], &["--owner", ""]] {
            assert!(
                matches!(rejected(args), RejectionError::EmptyValue { .. }),
                "{args:?}"
            );
        }
        for value in [
            "a\nb",
            "a\rb",
            "a\tb",
            "a\u{7}b",
            "a\u{2028}b",
            "a\u{2029}b",
            "a\u{feff}b",
            "a\u{fffe}b",
            "a\u{ffff}b",
        ] {
            assert_eq!(
                rejected(&["--owner", value]),
                RejectionError::ControlCharacter {
                    option: option("--owner")
                },
                "{value:?}"
            );
        }
    }

    #[test]
    fn choices_and_timestamps_are_checked() {
        assert!(matches!(
            rejected(&["--section", "Scope"]),
            RejectionError::NotAChoice { value, .. } if value == "Scope"
        ));
        for value in ["2027-01-01", "tomorrow", "2027-02-30T00:00:00+09:00"] {
            assert!(
                matches!(
                    rejected(&["--stale-after", value]),
                    RejectionError::NotTimestamp { .. }
                ),
                "{value}"
            );
        }
    }

    #[test]
    fn missing_required_fields_take_the_placeholder_or_are_rejected() {
        let schema = schema();
        let given = read_options(
            &schema,
            &tokens(&[
                "--section",
                "scope",
                "--stale-after",
                "2027-01-01T00:00:00Z",
            ]),
        )
        .unwrap();
        let values = values_of(&schema, &given).unwrap();
        let without_section =
            read_options(&schema, &tokens(&["--stale-after", "2027-01-01T00:00:00Z"])).unwrap();

        let pair = |n: &str, v: &str| (n.to_string(), v.to_string());
        assert_eq!(
            values.text,
            [
                pair("section", "scope"),
                pair("status", "stable"),
                pair("stale_after", "2027-01-01T00:00:00Z"),
                pair("resource", "path/to/test-asset"),
            ]
        );
        assert!(values.lists.is_empty() && values.relations.is_empty());
        assert_eq!(
            values_of(&schema, &without_section),
            Err(RejectionError::Missing {
                type_id: "solution".to_string(),
                option: "--section".to_string(),
            })
        );
    }

    #[test]
    fn slug_is_lowercase_digits_and_hyphens_but_not_index() {
        for slug in ["a", "a-1", "a-", "index-of", "indexes", "0"] {
            assert_eq!(check_slug(slug), Ok(()), "{slug}");
        }
        for slug in [
            "", "-", "-a", "-a-", "a b", "a/b", "A", "a_b", "a.b", "日本",
        ] {
            assert!(
                matches!(check_slug(slug), Err(RejectionError::Slug { .. })),
                "{slug}"
            );
        }
        assert_eq!(check_slug("index"), Err(RejectionError::IndexSlug));
    }

    #[test]
    fn by_source_is_chosen_by_presence_and_its_value_is_checked() {
        let env = |v: &str| Some(OsString::from(v));
        let value = |v: &str| Ok(Some(v.to_string()));
        assert_eq!(explicit_by(Some("x"), env("")), value("x"));
        assert_eq!(explicit_by(None, env("y")), value("y"));
        assert_eq!(explicit_by(None, None), Ok(None));
        assert_eq!(
            explicit_by(Some(""), env("y")).err(),
            Some(RejectionError::EmptyBy {
                source_name: "--by"
            })
        );
        assert_eq!(
            explicit_by(None, env("")).err(),
            Some(RejectionError::EmptyBy {
                source_name: GENERATED_BY_ENV
            })
        );
        for value in ["a\"b", "a\\b", "a\nb", "a\rb"] {
            assert!(
                matches!(
                    explicit_by(Some(value), None),
                    Err(RejectionError::InvalidBy {
                        source_name: "--by"
                    })
                ),
                "{value:?}"
            );
            assert_eq!(
                explicit_by(None, env(value)).err(),
                Some(RejectionError::InvalidBy {
                    source_name: GENERATED_BY_ENV
                }),
                "{value:?}"
            );
        }
        for value in [
            "human:a",
            "claude-code/x",
            "a/b",
            "a b",
            " ",
            "a\tb",
            "a\u{1}b",
            "a\u{7f}b",
            "{% raw %}{{ id }}",
        ] {
            assert!(explicit_by(Some(value), None).is_ok(), "{value:?}");
        }
        let not_utf8 = || Some(OsString::from_vec(vec![b'a', 0xff]));
        assert_eq!(
            explicit_by(None, not_utf8()).err(),
            Some(RejectionError::ByNotUtf8)
        );
        assert_eq!(explicit_by(Some("x"), not_utf8()), value("x"));
    }

    #[test]
    fn lists_and_relations_take_one_or_more_values_and_repeat() {
        let schema = schema();
        let args = tokens(&[
            "--tags",
            "a",
            "b c",
            "--id",
            "SOL-1",
            "--derives-from",
            "UC-1",
            "--tags=-x",
            "--levels",
            "high",
            "--derives-from",
            "UC_2",
            "UC-3",
            "--tags",
            "d",
        ]);

        let options = read_options(&schema, &args).unwrap();

        assert_eq!(options.id.as_deref(), Some("SOL-1"));
        let list = |key: Key<'_>| options.lists.get(&key).cloned().unwrap_or_default();
        assert_eq!(list(Key::List("tags")), ["a", "b c", "-x", "d"]);
        assert_eq!(list(Key::List("levels")), ["high"]);
        assert_eq!(
            list(Key::Relation("derives_from")),
            ["UC-1", "UC_2", "UC-3"]
        );
        let all: Vec<String> = tokens(&[
            "--section",
            "scope",
            "--stale-after",
            "2027-01-01T00:00:00Z",
        ])
        .into_iter()
        .chain(args)
        .collect();
        let values = values_of(&schema, &read_options(&schema, &all).unwrap()).unwrap();
        let strings = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            values.lists,
            [
                ("tags".to_string(), strings(&["a", "b c", "-x", "d"])),
                ("levels".to_string(), strings(&["high"])),
            ]
        );
        assert_eq!(
            values.relations,
            [(
                "derives_from".to_string(),
                strings(&["UC-1", "UC_2", "UC-3"])
            )]
        );
    }

    #[test]
    fn list_and_relation_values_are_checked_one_by_one() {
        let option = |o: &str| o.to_string();
        assert_eq!(
            rejected(&["--tags"]),
            RejectionError::MissingValue {
                option: option("--tags")
            }
        );
        assert_eq!(
            rejected(&["--tags", "--owner", "x"]),
            RejectionError::MissingValue {
                option: option("--tags")
            }
        );
        assert_eq!(
            rejected(&["--tags", "a", ""]),
            RejectionError::EmptyValue {
                option: option("--tags")
            }
        );
        assert_eq!(
            rejected(&["--tags=a", "b"]),
            RejectionError::NotAnOption {
                token: "b".to_string()
            }
        );
        assert!(matches!(
            rejected(&["--levels", "low", "mid"]),
            RejectionError::NotAChoice { value, .. } if value == "mid"
        ));
        for value in ["a b", "a\"b", "a\\b", "{% x %}", "REQ-1,REQ-2"] {
            assert_eq!(
                rejected(&["--derives-from", "UC-1", value]),
                RejectionError::NotAnId {
                    option: option("--derives-from"),
                    value: value.to_string()
                },
                "{value}"
            );
        }
        assert_eq!(
            rejected(&["--id", "a", "--id", "b"]),
            RejectionError::Repeated {
                option: option("--id")
            }
        );
    }

    #[test]
    fn required_list_takes_the_placeholder_or_is_rejected() {
        let mut schema = schema();
        schema.fields = vec![
            field(
                "tags",
                true,
                FieldKind::List(Box::new(FieldKind::Text)),
                Some("t"),
            ),
            field(
                "refs",
                true,
                FieldKind::List(Box::new(FieldKind::ItemRef)),
                None,
            ),
        ];
        let empty = Options::default();
        let with_refs = read_options(&schema, &tokens(&["--refs", "A-1", "B-2"])).unwrap();

        assert_eq!(
            values_of(&schema, &empty),
            Err(RejectionError::Missing {
                type_id: "solution".to_string(),
                option: "--refs".to_string(),
            })
        );
        assert_eq!(
            values_of(&schema, &with_refs).unwrap().lists,
            [
                ("tags".to_string(), vec!["t".to_string()]),
                (
                    "refs".to_string(),
                    vec!["A-1".to_string(), "B-2".to_string()]
                ),
            ]
        );
        assert_eq!(
            read_options(&schema, &tokens(&["--refs", "a b"])).err(),
            Some(RejectionError::NotAnId {
                option: "--refs".to_string(),
                value: "a b".to_string(),
            })
        );
    }

    #[test]
    fn template_embeds_generated_and_heading_with_every_brace_replaced() {
        let content = template(
            "n {% raw %}{{ x }}{#",
            "human:{%- a",
            "2026-12-19T09:00:00+09:00",
        );

        assert!(content.starts_with(FRONTMATTER_TEMPLATE), "{content}");
        assert_eq!(
            &content[FRONTMATTER_TEMPLATE.len()..],
            "generated:\n  by: \"human:{{ \"{\" }}%- a\"\n  at: \"2026-12-19T09:00:00+09:00\"\n---\n\
             # n {{ \"{\" }}% raw %}{{ \"{\" }}{{ \"{\" }} x }}{{ \"{\" }}#\n"
        );
        assert_eq!(literal("a}b"), "a}b");
    }

    #[test]
    fn control_characters_in_by_are_escaped_before_they_are_embedded() {
        let content = template("n", "a\tb\u{1}c\u{7f}d\u{85}e", "2026-12-19T09:00:00+09:00");

        assert!(
            content.contains("by: \"a\\tb\\u0001c\\u007Fd\\u0085e\""),
            "{content}"
        );
    }

    #[test]
    fn failed_init_removes_the_directories_it_created() {
        crate::testutil::install_test_model();
        let dir = tempfile::tempdir().unwrap();
        let item = |file: PathBuf| sara::NewItem {
            type_id: "requirement".to_string(),
            file,
            name: Some("n".to_string()),
            description: Some("d".to_string()),
            ..sara::NewItem::default()
        };
        let long = "a".repeat(300);

        let result = init(
            &item(dir.path().join("x/y").join(format!("{long}.md"))),
            None,
        );

        assert!(matches!(result, Err(NewError::Write { .. })), "{result:?}");
        assert!(!dir.path().join("x").exists());
        let deep = dir.path().join("x").join(&long).join("r.md");
        assert!(matches!(
            init(&item(deep), None),
            Err(NewError::Write { .. })
        ));
        assert!(!dir.path().join("x").exists());
        let invalid = sara::NewItem {
            id: Some("a b".to_string()),
            ..item(dir.path().join("p/q.md"))
        };
        assert!(matches!(
            init(&invalid, None),
            Err(NewError::Rejected(RejectionError::Refused { .. }))
        ));
        assert!(!dir.path().join("p").exists());
        let made = dir.path().join("p/q/r.md");
        init(&item(made.clone()), None).unwrap();
        assert!(made.is_file());
        assert!(matches!(
            init(&item(made.clone()), None),
            Err(NewError::Rejected(RejectionError::Exists { .. }))
        ));
    }
}
