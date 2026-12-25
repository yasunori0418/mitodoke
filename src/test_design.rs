//! 対の JSON（`<slug>.test-design.json`）を探して、6 つの技法の型で読む。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use serde::de::value::MapAccessDeserializer;
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::builtin::{TEST_CONDITION, TEST_ROOT};
use crate::config::{Config, ConfigFile};
use crate::load::LoadedDoc;

/// 対の JSON のファイル名の、slug のあとの部分。
pub const SUFFIX: &str = ".test-design.json";

/// 対の JSON 1 つの中身。
#[derive(Debug, Clone, PartialEq)]
pub enum TestDesign {
    EquivalencePartitioning(EquivalencePartitioning),
    BoundaryValueAnalysis(BoundaryValueAnalysis),
    DecisionTable(DecisionTable),
    StateTransition(StateTransition),
    Combinatorial(Combinatorial),
    Cfd(Cfd),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquivalencePartitioning {
    pub technique: String,
    pub factors: NonEmpty<Object<Partition>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundaryValueAnalysis {
    pub technique: String,
    pub factors: NonEmpty<Object<Range>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionTable {
    pub technique: String,
    pub conditions: NonEmpty<Name>,
    pub actions: NonEmpty<Name>,
    pub rules: NonEmpty<Object<Rule>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateTransition {
    pub technique: String,
    pub states: NonEmpty<Name>,
    pub initial: Name,
    pub events: NonEmpty<Name>,
    pub transitions: NonEmpty<Object<Transition>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combinatorial {
    pub technique: String,
    pub factors: NonEmpty<Object<Parameter>>,
    pub constraints: Vec<String>,
    pub strength: Strength,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cfd {
    pub technique: String,
    pub causes: NonEmpty<Object<Cause>>,
    pub effects: NonEmpty<Object<Effect>>,
    pub flows: NonEmpty<Object<Flow>>,
    pub coverage: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Partition {
    pub name: Name,
    pub classes: NonEmpty<Object<Class>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub name: Name,
    pub valid: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub name: Name,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub when: Conditions,
    pub then: NonEmpty<Name>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub from: Name,
    pub event: Name,
    pub to: Name,
    #[serde(default, deserialize_with = "present")]
    pub guard: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: Name,
    pub levels: NonEmpty<Name>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub name: Name,
    pub classes: NonEmpty<Object<CauseClass>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CauseClass {
    pub name: Name,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub name: Name,
    pub valid: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub path: NonEmpty<Object<Step>>,
    pub effect: Name,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub cause: Name,
    pub class: Name,
}

/// 空でない文字列。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "String")]
pub struct Name(String);

impl TryFrom<String> for Name {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err("a name must not be empty")
        } else {
            Ok(Self(value))
        }
    }
}

/// 組み合わせの強さ。2 以上の整数。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "u64")]
pub struct Strength(u64);

impl TryFrom<u64> for Strength {
    type Error = &'static str;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if value < 2 {
            Err("strength must be 2 or more")
        } else {
            Ok(Self(value))
        }
    }
}

/// 要素が 1 つ以上の列。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Vec<T>", bound = "T: Deserialize<'de>")]
pub struct NonEmpty<T>(Vec<T>);

impl<T> TryFrom<Vec<T>> for NonEmpty<T> {
    type Error = &'static str;
    fn try_from(value: Vec<T>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err("a list must not be empty")
        } else {
            Ok(Self(value))
        }
    }
}

/// 条件への答え。derive の enum は {"Y": null} も受け付けるので、文字列から写す。
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "String")]
pub enum Answer {
    Yes,
    No,
    Any,
}

impl TryFrom<String> for Answer {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "Y" => Ok(Self::Yes),
            "N" => Ok(Self::No),
            "-" => Ok(Self::Any),
            _ => Err(format!("unknown answer `{value}`, expected Y, N or -")),
        }
    }
}

/// 原因の同値クラスの種類。
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "String")]
pub enum Kind {
    Valid,
    Invalid,
    Other,
}

impl TryFrom<String> for Kind {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "valid" => Ok(Self::Valid),
            "invalid" => Ok(Self::Invalid),
            "other" => Ok(Self::Other),
            _ => Err(format!(
                "unknown kind `{value}`, expected valid, invalid or other"
            )),
        }
    }
}

/// 条件の名前から答えへの対応。同じ名前が 2 回あれば拒む。
#[derive(Debug, Clone, PartialEq)]
pub struct Conditions(BTreeMap<String, Answer>);

impl<'de> Deserialize<'de> for Conditions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = Conditions;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = BTreeMap::new();
                while let Some((name, answer)) = map.next_entry::<String, Answer>()? {
                    if entries.contains_key(&name) {
                        return Err(A::Error::custom(format!("duplicate condition `{name}`")));
                    }
                    entries.insert(name, answer);
                }
                Ok(Conditions(entries))
            }
        }
        deserializer.deserialize_map(Entries)
    }
}

/// JSON のオブジェクトだけから読む値。derive の構造体は配列からも読めるので、これで包む。
#[derive(Debug, Clone, PartialEq)]
pub struct Object<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OnlyMap<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for OnlyMap<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        deserializer.deserialize_map(OnlyMap(PhantomData))
    }
}

/// キーがあるときの値を読む。null を拒む。
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

/// 対の JSON を読めない理由。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum TestDesignError {
    /// JSON として読めない。
    #[error("{message}")]
    NotJson { message: String },
    /// JSON として読めるが、形が合わない。`technique` は文字列なら形に依らず返す。
    #[error("{message}")]
    Shape {
        technique: Option<String>,
        message: String,
    },
}

/// 対の JSON の中身を読む。`technique` の値で読む型を選ぶ。
pub fn parse(content: &[u8]) -> Result<TestDesign, TestDesignError> {
    let value: serde_json::Value =
        serde_json::from_slice(content).map_err(|e| TestDesignError::NotJson {
            message: e.to_string(),
        })?;
    let technique = value["technique"].as_str().map(str::to_string);
    let shape = |message: String| TestDesignError::Shape {
        technique: technique.clone(),
        message,
    };
    // 同じキーの重なりを見るため、Value からでなくもとの中身から読む。
    fn read_as<'de, T: Deserialize<'de>>(content: &'de [u8]) -> Result<T, String> {
        serde_json::from_slice::<Object<T>>(content)
            .map(|Object(design)| design)
            .map_err(|e| e.to_string())
    }
    match technique.as_deref() {
        Some("equivalence_partitioning") => {
            read_as(content).map(TestDesign::EquivalencePartitioning)
        }
        Some("boundary_value_analysis") => read_as(content).map(TestDesign::BoundaryValueAnalysis),
        Some("decision_table") => read_as(content).map(TestDesign::DecisionTable),
        Some("state_transition") => read_as(content).map(TestDesign::StateTransition),
        Some("combinatorial") => read_as(content).map(TestDesign::Combinatorial),
        Some("cfd") => read_as(content).map(TestDesign::Cfd),
        Some(other) => Err(format!("unknown technique `{other}`")),
        None => Err("no technique".to_string()),
    }
    .map_err(shape)
}

impl TestDesign {
    /// 技法の名前。
    pub fn technique(&self) -> &str {
        match self {
            Self::EquivalencePartitioning(d) => &d.technique,
            Self::BoundaryValueAnalysis(d) => &d.technique,
            Self::DecisionTable(d) => &d.technique,
            Self::StateTransition(d) => &d.technique,
            Self::Combinatorial(d) => &d.technique,
            Self::Cfd(d) => &d.technique,
        }
    }
}

/// 対の JSON のディレクトリかファイルを読めない。パスは絶対パスである。
#[derive(Debug, thiserror::Error)]
#[error("cannot read {}: {source}", path.display())]
pub struct TestDesignReadError {
    pub path: PathBuf,
    #[source]
    pub source: io::Error,
}

/// 対の JSON 1 つ。`path` は絶対パスである。
#[derive(Debug, Clone, PartialEq)]
pub struct DesignFile {
    pub path: PathBuf,
    pub design: Result<TestDesign, TestDesignError>,
}

/// 設定の区分のディレクトリの直下と、test_condition があるディレクトリの直下の対の JSON を、パスの順に読む。
pub fn read(
    file: &ConfigFile,
    config: &Config,
    docs: &[LoadedDoc],
) -> Result<Vec<DesignFile>, TestDesignReadError> {
    let categories = config.test_categories.iter();
    let mut dirs: BTreeSet<PathBuf> = categories
        .map(|c| file.dir.join(TEST_ROOT).join(c))
        .collect();
    let conditions = docs.iter().filter(|d| d.doc.type_id == TEST_CONDITION);
    dirs.extend(conditions.filter_map(|d| {
        let path = d.doc.root.join(&d.doc.path);
        path.parent().map(Path::to_path_buf)
    }));
    let mut paths = BTreeSet::new();
    for dir in dirs {
        paths.extend(
            design_files_in(&dir).map_err(|source| TestDesignReadError { path: dir, source })?,
        );
    }
    paths
        .into_iter()
        .map(|path| match std::fs::read(&path) {
            Ok(content) => Ok(DesignFile {
                design: parse(&content),
                path,
            }),
            Err(source) => Err(TestDesignReadError { path, source }),
        })
        .collect()
}

fn design_files_in(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.to_string_lossy().ends_with(SUFFIX) {
            found.push(path);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{loaded, prepared};

    const DT: &str = r#"{"technique":"decision_table","conditions":["a"],"actions":["x"],"rules":[{"when":{"a":"Y"},"then":["x"]}]}"#;
    const EP: &str = r#"{"technique":"equivalence_partitioning","factors":[{"name":"n","classes":[{"name":"c","valid":true}]}]}"#;
    const BVA: &str =
        r#"{"technique":"boundary_value_analysis","factors":[{"name":"n","min":0,"max":1.5}]}"#;
    const ST: &str = r#"{"technique":"state_transition","states":["a"],"initial":"a","events":["e"],"transitions":[{"from":"a","event":"e","to":"a","guard":"g"}]}"#;
    const COMB: &str = r#"{"technique":"combinatorial","factors":[{"name":"n","levels":["l"]}],"constraints":[],"strength":2}"#;
    const CFD: &str = r#"{"technique":"cfd","causes":[{"name":"n","classes":[{"name":"c","kind":"other"}]}],"effects":[{"name":"e","valid":true}],"flows":[{"path":[{"cause":"n","class":"c"}],"effect":"e"}],"coverage":""}"#;

    /// `Shape` の、`technique` と文。
    fn shape_error(text: &str) -> (Option<String>, String) {
        match parse(text.as_bytes()) {
            Err(TestDesignError::Shape { technique, message }) => (technique, message),
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn every_technique_is_read() {
        for (text, technique) in [
            (EP, "equivalence_partitioning"),
            (BVA, "boundary_value_analysis"),
            (DT, "decision_table"),
            (ST, "state_transition"),
            (COMB, "combinatorial"),
            (CFD, "cfd"),
        ] {
            assert_eq!(parse(text.as_bytes()).unwrap().technique(), technique);
        }
        // 省ける guard、空でもよい when と条件の名前、選択肢のほかの値。
        for (text, from, to) in [
            (ST, r#","guard":"g""#, ""),
            (DT, r#"{"a":"Y"}"#, "{}"),
            (DT, r#""Y""#, r#""N""#),
            (CFD, r#""other""#, r#""valid""#),
            (CFD, r#""other""#, r#""invalid""#),
            (DT, r#"{"a":"Y"}"#, r#"{"":"-"}"#),
        ] {
            let changed = text.replacen(from, to, 1);
            assert_ne!(changed, text);
            assert!(parse(changed.as_bytes()).is_ok(), "{changed}");
        }
    }

    #[test]
    fn shapes_the_schema_rejects_and_the_two_stricter_ones_are_shape_errors() {
        for (text, from, to) in [
            (EP, r#"{"name":"c","valid":true}"#, r#"["c",true]"#),
            (
                EP,
                r#"{"name":"n","classes":[{"name":"c","valid":true}]}"#,
                r#"["n",[{"name":"c","valid":true}]]"#,
            ),
            (
                CFD,
                r#"{"name":"n","classes":[{"name":"c","kind":"other"}]}"#,
                r#"["n",[{"name":"c","kind":"other"}]]"#,
            ),
            (
                CFD,
                r#"{"path":[{"cause":"n","class":"c"}],"effect":"e"}"#,
                r#"[[{"cause":"n","class":"c"}],"e"]"#,
            ),
            (BVA, r#"{"name":"n","min":0,"max":1.5}"#, r#"["n",0,1.5]"#),
            (
                DT,
                r#"{"when":{"a":"Y"},"then":["x"]}"#,
                r#"[{"a":"Y"},["x"]]"#,
            ),
            (
                ST,
                r#"{"from":"a","event":"e","to":"a","guard":"g"}"#,
                r#"["a","e","a","g"]"#,
            ),
            (COMB, r#"{"name":"n","levels":["l"]}"#, r#"["n",["l"]]"#),
            (CFD, r#"{"name":"c","kind":"other"}"#, r#"["c","other"]"#),
            (CFD, r#"{"name":"e","valid":true}"#, r#"["e",true]"#),
            (CFD, r#"{"cause":"n","class":"c"}"#, r#"["n","c"]"#),
            (EP, r#""valid":true"#, r#""valid":true,"note":1"#),
            (EP, r#""name":"n","#, ""),
            (EP, r#""name":"n""#, r#""name":"""#),
            (BVA, r#""min":0"#, r#""min":"0""#),
            (ST, r#""guard":"g""#, r#""guard":null"#),
            (DT, r#""Y""#, r#"{"Y":null}"#),
            (DT, r#""Y""#, r#""X""#),
            (DT, r#""a":"Y""#, r#""a":"Y","a":"N""#),
            (DT, r#""then""#, r#""then":["x"],"then""#),
            (CFD, r#""other""#, r#"{"other":null}"#),
            (CFD, r#""other""#, r#""unknown""#),
            (CFD, r#""coverage":"""#, r#""coverage":"","note":1"#),
            (COMB, r#""strength":2"#, r#""strength":2.0"#),
            (COMB, r#""strength":2"#, r#""strength":1"#),
            (COMB, r#"["l"]"#, "[]"),
        ] {
            let changed = text.replacen(from, to, 1);
            assert_ne!(changed, text);
            let technique = shape_error(&changed).0.unwrap();
            assert!(text.contains(&format!("{technique:?}")), "{changed}");
        }
    }

    #[test]
    fn unusable_technique_is_a_shape_error() {
        let whole = r#"["decision_table",["a"],["x"],[{"when":{},"then":["x"]}]]"#;
        let number = DT.replace(r#""decision_table""#, "1");
        for text in [whole, "{}", &number] {
            assert_eq!(shape_error(text).0, None, "{text}");
        }
        let unknown = DT.replace("decision_table", "nosuch");
        assert_eq!(shape_error(&unknown).0.as_deref(), Some("nosuch"));
    }

    #[test]
    fn shape_error_points_at_the_line_of_the_mistake() {
        let text = DT.replace(r#""rules""#, "\n\"rules\"").replace("Y", "X") + "\n\n";
        let (_, message) = shape_error(&text);
        assert!(message.contains("line 2 "), "{message}");
    }

    #[test]
    fn broken_json_is_not_json() {
        let twice = format!("{DT}{DT}");
        let cut = &DT[..DT.len() - 1];
        for content in ["", cut, &twice].map(str::as_bytes) {
            let read = parse(content);
            assert!(
                matches!(read, Err(TestDesignError::NotJson { .. })),
                "{read:?}"
            );
        }
        let not_utf8 = parse(b"{\"technique\":\"\xff\"}");
        assert!(matches!(not_utf8, Err(TestDesignError::NotJson { .. })));
    }

    #[test]
    fn designs_are_searched_directly_under_categories_and_test_condition_directories() {
        let dir = tempfile::tempdir().unwrap();
        let file = ConfigFile {
            path: dir.path().join("mitodoke.yaml"),
            dir: dir.path().to_path_buf(),
        };
        let mut config = prepared().config;
        config.test_categories = ["general", "missing"].map(str::to_string).to_vec();
        for path in [
            "docs/test/general/b.test-design.json",
            "docs/test/general/a.test-design.json",
            "docs/test/general/a.json",
            "docs/test/general/sub/x.test-design.json",
            "docs/notes/c.test-design.json",
            "docs/requirements/x.test-design.json",
        ] {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, DT).unwrap();
        }
        let item = |type_id, path| {
            let mut item = loaded(type_id, path, "---\nid: X\n---\n");
            item.doc.root = dir.path().join("docs");
            item
        };
        // a は区分の直下にあり、c は区分の外にある。
        let docs = [
            item(TEST_CONDITION, "test/general/a.md"),
            item(TEST_CONDITION, "notes/c.md"),
            item("requirement", "requirements/x.md"),
        ];

        let found = read(&file, &config, &docs).unwrap();

        let paths: Vec<_> = found.iter().map(|d| d.path.clone()).collect();
        let expected = [
            "docs/notes/c.test-design.json",
            "docs/test/general/a.test-design.json",
            "docs/test/general/b.test-design.json",
        ];
        assert_eq!(paths, expected.map(|path| dir.path().join(path)));
        assert!(found.iter().all(|d| d.design.is_ok()), "{found:?}");
    }

    #[test]
    fn directory_that_cannot_be_read_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = ConfigFile {
            path: dir.path().join("mitodoke.yaml"),
            dir: dir.path().to_path_buf(),
        };
        let mut config = prepared().config;
        config.test_categories = vec!["general".to_string()];
        let category = dir.path().join("docs/test/general");
        std::fs::create_dir_all(category.parent().unwrap()).unwrap();
        std::fs::write(&category, "").unwrap();

        let error = read(&file, &config, &[]).unwrap_err();

        assert_eq!(error.path, category);
    }
}
