//! 見直しの義務の契約のうち、基準のリビジョンを使わないものと、判定に使う時刻の読み取り。
//! 有効な item と、両端が有効な item の辺だけを数える。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_yaml::Value;

use super::{Subject, Violation};
use crate::builtin::{LEVEL, PROPAGATING_RELATIONS, RISK, SOLUTION, USE_CASE};
use crate::config::Config;
use crate::frontmatter::Frontmatter;
use crate::human_id;
use crate::load::LoadedDoc;
use crate::outturn::Upstream;
use crate::sara::DocGraph;
use crate::time::{self, Timestamp, TimestampError};

/// item 1 つの、見直しの義務の判定に使う時刻。
#[derive(Debug, Clone, PartialEq)]
pub struct Stamps {
    pub generated_at: Timestamp,
    /// 書かれた順に並ぶ。
    pub verified: Vec<Verification>,
    pub stale_after: Option<Timestamp>,
}

/// `verified` の要素 1 つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Verification {
    /// 無いか文字列でなければ空にする。
    pub by: String,
    pub at: Timestamp,
}

impl Stamps {
    /// 上流の `generated.at` と比べる基準時刻。`generated.at` と、それ以降の `verified` の時刻のうち最も新しいものを返す。
    pub fn reference_time(&self) -> Timestamp {
        // `generated.at` より前の時刻は最大にならないので、除かなくてよい。
        let verified = self.verified.iter().map(|v| v.at);
        verified.fold(self.generated_at, Timestamp::max)
    }

    /// 最も新しい人の確認の時刻。`by` が `human:` で始まり、`generated.at` より前でない `verified` だけを数える。
    pub fn human_verified_at(&self) -> Option<Timestamp> {
        let human = self
            .verified
            .iter()
            .filter(|v| v.by.starts_with(human_id::PREFIX) && !self.generated_at.is_after(&v.at));
        human.map(|v| v.at).max()
    }
}

/// 値を時刻として読めない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StampError {
    /// 値が無いか、値の型が違う。
    #[error("{message}")]
    Shape { message: String },
    /// 文字列を時刻として読めない。
    #[error("has a {key} that is {source}")]
    Timestamp { key: String, source: TimestampError },
}

/// 読めない値 1 つ。`path` は文書の絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{id} ({}): {source}", path.display())]
pub struct UnreadableStamp {
    pub id: String,
    pub path: PathBuf,
    pub source: StampError,
}

/// 判定に使う時刻を読めない。`stamps` は 1 つ以上の読めない値のすべてである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {} timestamps", stamps.len())]
pub struct UnreadableStampsError {
    pub stamps: Vec<UnreadableStamp>,
}

/// item の時刻を読む。読めない値があれば、その item の読めない値のすべてを誤りにする。
pub fn stamps(doc: &LoadedDoc) -> Result<Stamps, UnreadableStampsError> {
    read_stamps(doc.frontmatter.as_ref()).map_err(|errors| UnreadableStampsError {
        stamps: errors
            .into_iter()
            .map(|source| UnreadableStamp {
                id: doc.doc.id.clone(),
                path: doc.doc.root.join(&doc.doc.path),
                source,
            })
            .collect(),
    })
}

fn read_stamps(frontmatter: Option<&Frontmatter>) -> Result<Stamps, Vec<StampError>> {
    let Some(fm) = frontmatter else {
        return Err(vec![shape("has no readable frontmatter")]);
    };
    let generated_at = generated_at(fm);
    let verified = verifications(fm);
    let stale_after = given(fm.stale_after.as_ref()).map(|v| timestamp(Some(v), "stale_after"));
    match (generated_at, verified, stale_after.transpose()) {
        (Ok(generated_at), Ok(verified), Ok(stale_after)) => Ok(Stamps {
            generated_at,
            verified,
            stale_after,
        }),
        (generated_at, verified, stale_after) => Err(generated_at
            .err()
            .into_iter()
            .chain(verified.err().into_iter().flatten())
            .chain(stale_after.err())
            .collect()),
    }
}

/// `generated.at` だけを読む。
pub fn generated_at(frontmatter: &Frontmatter) -> Result<Timestamp, StampError> {
    let generated =
        given(frontmatter.generated.as_ref()).ok_or_else(|| shape("has no generated"))?;
    if !generated.is_mapping() {
        return Err(shape("has a generated that is not a mapping"));
    }
    timestamp(generated.get("at"), "generated.at")
}

/// `verified` の要素を書かれた順に読む。読めない要素があれば、そのすべてを誤りにする。
fn verifications(fm: &Frontmatter) -> Result<Vec<Verification>, Vec<StampError>> {
    let Some(verified) = given(fm.verified.as_ref()) else {
        return Ok(Vec::new());
    };
    let Some(elements) = verified.as_sequence() else {
        return Err(vec![shape("has a verified that is not a list")]);
    };
    let (mut verified, mut errors) = (Vec::new(), Vec::new());
    for (n, element) in elements.iter().enumerate() {
        match verification(n, element) {
            Ok(verification) => verified.push(verification),
            Err(error) => errors.push(error),
        }
    }
    if errors.is_empty() {
        Ok(verified)
    } else {
        Err(errors)
    }
}

fn verification(n: usize, element: &Value) -> Result<Verification, StampError> {
    if !element.is_mapping() {
        return Err(shape(&format!("has a verified[{n}] that is not a mapping")));
    }
    let by = element.get("by").and_then(Value::as_str);
    Ok(Verification {
        by: by.unwrap_or_default().to_string(),
        at: timestamp(element.get("at"), &format!("verified[{n}].at"))?,
    })
}

/// 値が null でなければ返す。
fn given(value: Option<&Value>) -> Option<&Value> {
    value.filter(|v| !v.is_null())
}

fn shape(message: &str) -> StampError {
    StampError::Shape {
        message: message.to_string(),
    }
}

/// キーの値を時刻として読む。`key` は誤りの文で名指す綴りである。
fn timestamp(value: Option<&Value>, key: &str) -> Result<Timestamp, StampError> {
    let value = given(value).ok_or_else(|| shape(&format!("has no {key}")))?;
    let text = value
        .as_str()
        .ok_or_else(|| shape(&format!("has a {key} that is not a string")))?;
    time::parse(text).map_err(|source| StampError::Timestamp {
        key: key.to_string(),
        source,
    })
}

/// 有効な item のすべての時刻を読めることを確かめる。読めない値のすべてを、文書の ID の順に誤りにする。
pub fn readable(docs: &[LoadedDoc]) -> Result<(), UnreadableStampsError> {
    let mut active: Vec<_> = docs.iter().filter(|d| d.is_active()).collect();
    active.sort_by_key(|d| &d.doc.id);
    let errors = active.into_iter().filter_map(|d| stamps(d).err());
    let stamps: Vec<_> = errors.flat_map(|error| error.stamps).collect();
    if stamps.is_empty() {
        Ok(())
    } else {
        Err(UnreadableStampsError { stamps })
    }
}

/// `from` が `to` へ張った辺。`from` が下流、`to` が上流の item の ID である。
struct Edge<'a> {
    relation: &'a str,
    from: String,
    to: String,
}

/// 再確認待ちの item と、基準時刻より新しい上流の組を、文書の ID の順に返す。
/// 上流は ID の順、同じ上流の中は relation の名前の順に並ぶ。時刻を読めない item を端に持つ辺は比べない。
pub fn newer_upstreams<'a>(
    config: &Config,
    docs: &'a [LoadedDoc],
    graph: &DocGraph,
) -> Vec<(&'a LoadedDoc, Vec<Upstream>)> {
    let edges = propagating_relations(config).flat_map(|relation| {
        let links = graph.links(relation).into_iter();
        links.map(move |(from, to)| Edge { relation, from, to })
    });
    newer_upstreams_of(docs, edges)
}

/// 再確認待ちの判定でたどる辺のすべてを、張る側（下流）と張り先（上流）の ID の組で返す。
pub fn propagating_edges(config: &Config, graph: &DocGraph) -> BTreeSet<(String, String)> {
    let links = propagating_relations(config).flat_map(|relation| graph.links(relation));
    links.collect()
}

/// 確認済みの item の ID を返す。有効で、人の確認を持ち、再確認待ちでない item を数え、時刻を読めない item は数えない。
pub fn confirmed<'a>(
    config: &Config,
    docs: &'a [LoadedDoc],
    graph: &DocGraph,
) -> BTreeSet<&'a str> {
    confirmed_except(docs, &newer_upstreams(config, docs, graph))
}

/// `stale` は再確認待ちの item である。
fn confirmed_except<'a>(
    docs: &'a [LoadedDoc],
    stale: &[(&LoadedDoc, Vec<Upstream>)],
) -> BTreeSet<&'a str> {
    let stale: BTreeSet<&str> = stale.iter().map(|(d, _)| d.doc.id.as_str()).collect();
    let verified = |d: &&LoadedDoc| stamps(d).is_ok_and(|s| s.human_verified_at().is_some());
    let active = docs.iter().filter(|d| d.is_active()).filter(verified);
    let ids = active.map(|d| d.doc.id.as_str());
    ids.filter(|id| !stale.contains(id)).collect()
}

/// 再確認待ちを伝える relation。組み込みのものに、設定で宣言した独自のものが続く。
fn propagating_relations(config: &Config) -> impl Iterator<Item = &str> {
    let custom = config.propagating_relations.iter().map(String::as_str);
    PROPAGATING_RELATIONS.into_iter().chain(custom)
}

fn newer_upstreams_of<'a, 'e>(
    docs: &'a [LoadedDoc],
    edges: impl IntoIterator<Item = Edge<'e>>,
) -> Vec<(&'a LoadedDoc, Vec<Upstream>)> {
    let active = docs.iter().filter(|d| d.is_active());
    let read: BTreeMap<&str, (&LoadedDoc, Stamps)> = active
        .filter_map(|d| Some((d.doc.id.as_str(), (d, stamps(d).ok()?))))
        .collect();
    let mut found: BTreeMap<&str, (&LoadedDoc, Vec<Upstream>)> = BTreeMap::new();
    for edge in edges {
        let ends = (read.get(edge.from.as_str()), read.get(edge.to.as_str()));
        let (Some((downstream, reference)), Some((upstream, changed))) = ends else {
            continue;
        };
        if changed.generated_at.is_after(&reference.reference_time()) {
            let entry = found.entry(&downstream.doc.id);
            let (_, upstreams) = entry.or_insert((downstream, Vec::new()));
            upstreams.push(Upstream {
                id: edge.to,
                relation: edge.relation.to_string(),
                at: written_generated_at(upstream).to_string(),
            });
        }
    }
    let mut found: Vec<_> = found.into_values().collect();
    for (_, upstreams) in &mut found {
        upstreams.sort_by(|a, b| (&a.id, &a.relation).cmp(&(&b.id, &b.relation)));
    }
    found
}

/// 時刻を読めた item の、書かれたままの `generated.at`。
fn written_generated_at(doc: &LoadedDoc) -> &str {
    let generated = doc.frontmatter.as_ref().and_then(|f| f.generated.as_ref());
    generated
        .and_then(|g| g.get("at"))
        .and_then(Value::as_str)
        .expect("generated.at that was read as a timestamp is a string")
}

/// 再確認待ちの契約の違反を、文書の ID の順に返す。
pub fn stale_violations<'a>(
    config: &Config,
    docs: &'a [LoadedDoc],
    graph: &DocGraph,
) -> Vec<Violation<'a>> {
    newer_upstreams(config, docs, graph)
        .into_iter()
        .map(|(doc, upstreams)| Violation {
            contract: "stale_item",
            subject: Subject::Document(doc),
            message: "has upstream items with a newer generated.at".to_string(),
            upstreams,
        })
        .collect()
}

/// item 1 つで判定できる 4 つの契約の違反を、契約ごとに文書の ID の順で返す。時刻を読めない item は数えない。
pub fn item_violations<'a>(
    config: &Config,
    docs: &'a [LoadedDoc],
    now: &Timestamp,
) -> Vec<Violation<'a>> {
    let active = docs.iter().filter(|d| d.is_active());
    let mut read: Vec<_> = active.filter_map(|d| Some((d, stamps(d).ok()?))).collect();
    read.sort_by_key(|(doc, _)| &doc.doc.id);
    [
        unverified_high_risk(&read),
        unverified_validation(&read),
        expired_item(&read, now),
        stale_after_beyond_interval(config, &read),
    ]
    .concat()
}

/// `message` が文を返した item を、契約の違反にして渡された順に返す。
fn violations_with<'a>(
    contract: &'static str,
    read: &[(&'a LoadedDoc, Stamps)],
    message: impl Fn(&LoadedDoc, &Stamps) -> Option<String>,
) -> Vec<Violation<'a>> {
    let found = read.iter().filter_map(|(doc, stamps)| {
        Some(Violation {
            contract,
            subject: Subject::Document(doc),
            message: message(doc, stamps)?,
            upstreams: Vec::new(),
        })
    });
    found.collect()
}

fn unverified_high_risk<'a>(read: &[(&'a LoadedDoc, Stamps)]) -> Vec<Violation<'a>> {
    violations_with("unverified_high_risk", read, |doc, stamps| {
        let level = doc.doc.fields.get(LEVEL).map(String::as_str);
        let high = doc.doc.type_id == RISK && level == Some("high");
        (high && stamps.human_verified_at().is_none()).then(|| {
            "is a high risk without a human verification since its generated.at".to_string()
        })
    })
}

fn unverified_validation<'a>(read: &[(&'a LoadedDoc, Stamps)]) -> Vec<Violation<'a>> {
    violations_with("unverified_validation", read, |doc, stamps| {
        let validated = [SOLUTION, USE_CASE].contains(&doc.doc.type_id.as_str());
        (validated && stamps.human_verified_at().is_none())
            .then(|| "has no human verification since its generated.at".to_string())
    })
}

fn expired_item<'a>(read: &[(&'a LoadedDoc, Stamps)], now: &Timestamp) -> Vec<Violation<'a>> {
    violations_with("expired_item", read, |_, stamps| {
        let expired = now.is_after(&stamps.stale_after?);
        expired.then(|| "has a stale_after earlier than the current time".to_string())
    })
}

fn stale_after_beyond_interval<'a>(
    config: &Config,
    read: &[(&'a LoadedDoc, Stamps)],
) -> Vec<Violation<'a>> {
    violations_with("stale_after_beyond_interval", read, |doc, stamps| {
        let days = *config.stale_after_days.get(&doc.doc.type_id)?;
        let start = stamps.human_verified_at().unwrap_or(stamps.generated_at);
        let beyond = stamps.stale_after?.is_after(&start.plus_days(days)?);
        beyond.then(|| {
            format!("has a stale_after more than {days} days after its generated.at or latest human verification")
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{loaded, prepared};

    const NOT_TIMESTAMP: &str = "not a timestamp of the form YYYY-MM-DDTHH:MM:SS with an optional fraction and Z, +hh:mm or -hh:mm";

    fn at(text: &str) -> Timestamp {
        time::parse(text).unwrap()
    }

    /// 1 月の `n` 日の時刻。
    fn day(n: u32) -> String {
        format!("2026-01-{n:02}T09:00:00+09:00")
    }

    /// `lines` を frontmatter に持つ item。
    fn item(id: &str, lines: &str) -> LoadedDoc {
        let content = format!("---\nid: {id}\n{lines}---\n");
        loaded("requirement", &format!("{id}.md"), &content)
    }

    /// `generated.at` だけを持つ item。
    fn made(id: &str, generated_at: &str) -> LoadedDoc {
        item(id, &format!("generated: {{at: \"{generated_at}\"}}\n"))
    }

    fn reasons(lines: &str) -> Vec<String> {
        let error = stamps(&item("REQ-1", lines)).unwrap_err();
        error.stamps.iter().map(|s| s.source.to_string()).collect()
    }

    #[test]
    fn stamps_reads_every_time_and_empties_unusable_by() {
        let lines = format!(
            "generated: {{at: \"{}\"}}\nverified:\n  - {{by: \"human:a\", at: \"{}\"}}\n  - {{at: \"{}\"}}\n  - {{by: 1, at: \"{}\"}}\nstale_after: \"{}\"\n",
            day(1),
            day(2),
            day(3),
            day(4),
            day(5)
        );

        let stamps = stamps(&item("REQ-1", &lines)).unwrap();

        let verified = |by: &str, n| Verification {
            by: by.to_string(),
            at: at(&day(n)),
        };
        assert_eq!(
            stamps,
            Stamps {
                generated_at: at(&day(1)),
                verified: vec![verified("human:a", 2), verified("", 3), verified("", 4)],
                stale_after: Some(at(&day(5))),
            }
        );
    }

    #[test]
    fn null_verified_and_stale_after_are_absent() {
        let made = format!("generated: {{at: \"{}\"}}\n", day(1));
        for lines in ["", "verified: null\nstale_after:\n", "verified: []\n"] {
            let stamps = stamps(&item("REQ-1", &format!("{made}{lines}"))).unwrap();

            assert_eq!(stamps.verified, [], "{lines:?}");
            assert_eq!(stamps.stale_after, None, "{lines:?}");
        }
    }

    #[test]
    fn each_unreadable_generated_has_its_reason() {
        for (lines, reason) in [
            ("", "has no generated"),
            ("generated: null\n", "has no generated"),
            ("generated: x\n", "has a generated that is not a mapping"),
            ("generated: {by: x}\n", "has no generated.at"),
            ("generated: {at: null}\n", "has no generated.at"),
            (
                "generated: {at: 1}\n",
                "has a generated.at that is not a string",
            ),
            (
                "generated: {at: 2026-02-30T00:00:00Z}\n",
                "has a generated.at that is not an existing date and time",
            ),
        ] {
            assert_eq!(reasons(lines), [reason], "{lines:?}");
        }
    }

    #[test]
    fn every_unreadable_value_of_an_item_is_reported_in_order() {
        let lines = "stale_after: 1\nverified: [x, {by: a}, {at: 1}, {at: today}, null]\n";

        assert_eq!(
            reasons(lines),
            [
                "has no generated",
                "has a verified[0] that is not a mapping",
                "has no verified[1].at",
                "has a verified[2].at that is not a string",
                &format!("has a verified[3].at that is {NOT_TIMESTAMP}"),
                "has a verified[4] that is not a mapping",
                "has a stale_after that is not a string",
            ]
        );
        assert_eq!(
            reasons("verified: x\nstale_after: \"\"\n"),
            [
                "has no generated",
                "has a verified that is not a list",
                &format!("has a stale_after that is {NOT_TIMESTAMP}"),
            ]
        );
    }

    #[test]
    fn document_without_frontmatter_has_one_reason() {
        let mut doc = made("REQ-1", &day(1));
        doc.frontmatter = None;

        let error = stamps(&doc).unwrap_err();

        assert_eq!(
            error.stamps[0].to_string(),
            "REQ-1 (/p/docs/REQ-1.md): has no readable frontmatter"
        );
        assert_eq!(error.stamps.len(), 1);
    }

    #[test]
    fn reference_time_is_the_latest_of_generated_and_verified() {
        for (verified, expected) in [
            (&[][..], 10),
            (&[5], 10),
            (&[10], 10),
            (&[12, 16, 14], 16),
            (&[5, 12], 12),
        ] {
            let verified = verified.iter().map(|n| Verification {
                by: String::new(),
                at: at(&day(*n)),
            });
            let stamps = Stamps {
                generated_at: at(&day(10)),
                verified: verified.collect(),
                stale_after: None,
            };

            assert_eq!(stamps.reference_time(), at(&day(expected)), "{stamps:?}");
        }
    }

    #[test]
    fn readable_reports_active_items_in_id_order() {
        let mut deprecated = item("REQ-0", "");
        deprecated.doc.status = Some("deprecated".to_string());
        let docs = [
            item("REQ-3", ""),
            made("REQ-2", &day(1)),
            deprecated,
            item("REQ-1", "stale_after: 1\n"),
        ];

        let error = readable(&docs).unwrap_err();

        let ids: Vec<_> = error.stamps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["REQ-1", "REQ-1", "REQ-3"]);
        assert_eq!(error.to_string(), "cannot read 3 timestamps");
        assert_eq!(readable(&docs[1..3]), Ok(()));
    }

    /// 該当する item の ID と、上流の ID・relation・時刻。
    type Newer = (String, Vec<(String, String, String)>);

    /// 辺は relation・下流・上流の組で渡す。
    fn newer(docs: &[LoadedDoc], edges: &[(&str, &str, &str)]) -> Vec<Newer> {
        let edges = edges.iter().map(|&(relation, from, to)| Edge {
            relation,
            from: from.to_string(),
            to: to.to_string(),
        });
        newer_upstreams_of(docs, edges)
            .into_iter()
            .map(|(doc, upstreams)| {
                let upstreams = upstreams.into_iter().map(|u| (u.id, u.relation, u.at));
                (doc.doc.id.clone(), upstreams.collect())
            })
            .collect()
    }

    #[test]
    fn newer_upstreams_are_ordered_by_id_and_relation_with_written_times() {
        let zulu = "2026-01-02T00:00:00.5Z";
        let docs = [
            made("B", &day(1)),
            made("A", &day(1)),
            made("U2", &day(2)),
            made("U1", zulu),
            made("SAME", "2026-01-01T00:00:00Z"),
        ];

        let found = newer(
            &docs,
            &[
                ("y", "B", "U2"),
                ("y", "B", "U1"),
                ("x", "B", "U1"),
                ("x", "B", "SAME"),
                ("x", "A", "U2"),
                ("x", "U2", "A"),
            ],
        );

        let upstream = |id: &str, relation: &str, at: &str| {
            (id.to_string(), relation.to_string(), at.to_string())
        };
        assert_eq!(
            found,
            [
                ("A".to_string(), vec![upstream("U2", "x", &day(2))]),
                (
                    "B".to_string(),
                    vec![
                        upstream("U1", "x", zulu),
                        upstream("U1", "y", zulu),
                        upstream("U2", "y", &day(2)),
                    ]
                ),
            ]
        );
    }

    #[test]
    fn edges_with_deprecated_or_unreadable_end_are_not_compared() {
        let edges = [("x", "DOWN", "UP")];
        let docs = [made("DOWN", &day(1)), made("UP", &day(2))];
        assert_eq!(newer(&docs, &edges).len(), 1);

        for end in 0..docs.len() {
            for (status, expected) in [("draft", 1), ("deprecated", 0)] {
                let mut docs = docs.clone();
                docs[end].doc.status = Some(status.to_string());
                assert_eq!(newer(&docs, &edges).len(), expected, "{end} {status}");
            }
            // 比べる値は読めても、ほかの値を読めない item は比べない。
            let mut unreadable = docs.clone();
            let fm = unreadable[end].frontmatter.as_mut().unwrap();
            fm.stale_after = Some(Value::from("tomorrow"));
            assert_eq!(newer(&unreadable, &edges), [], "{end}");
            let mut unread = docs.clone();
            unread[end].frontmatter = None;
            assert_eq!(newer(&unread, &edges), [], "{end}");
        }
    }

    /// `verified` の entry。`by` と 1 月の日の組で渡す。
    fn verified(entries: &[(&str, u32)]) -> String {
        let entries = entries.iter();
        let entries = entries.map(|(by, n)| format!("  - {{by: \"{by}\", at: \"{}\"}}\n", day(*n)));
        format!("verified:\n{}", entries.collect::<String>())
    }

    /// `generated.at` が 1 月 10 日で、`lines` を持つ item。
    fn typed(type_id: &str, id: &str, lines: &str) -> LoadedDoc {
        let generated = format!("generated: {{at: \"{}\"}}\n", day(10));
        let content = format!("---\nid: {id}\n{generated}{lines}---\n");
        loaded(type_id, &format!("{id}.md"), &content)
    }

    #[test]
    fn human_verified_at_is_the_latest_human_verification_since_generated() {
        for (entries, expected) in [
            (&[][..], None),
            (&[("human:a", 9)], None),
            (&[("human:a", 10)], Some(10)),
            (
                &[("human:a", 12), ("human:b", 16), ("human:a", 14)],
                Some(16),
            ),
            (&[("human:a", 12), ("claude-code/x", 16)], Some(12)),
            (
                &[
                    ("claude-code/x", 12),
                    ("", 13),
                    ("Human:a", 14),
                    ("a human:", 15),
                ],
                None,
            ),
        ] {
            let lines = match entries {
                [] => String::new(),
                _ => verified(entries),
            };

            let stamps = stamps(&typed("risk", "RISK-1", &lines)).unwrap();

            let expected = expected.map(|n| at(&day(n)));
            assert_eq!(stamps.human_verified_at(), expected, "{entries:?}");
        }
    }

    #[test]
    fn confirmed_items_are_active_with_a_human_verification_and_not_stale() {
        let human = verified(&[("human:a", 12)]);
        let mut deprecated = typed("adr", "DEPRECATED", &human);
        deprecated.doc.status = Some("deprecated".to_string());
        let mut draft = typed("adr", "DRAFT", &human);
        draft.doc.status = Some("draft".to_string());
        let docs = [
            typed("adr", "SAME", &verified(&[("human:a", 10)])),
            typed("adr", "BEFORE", &verified(&[("human:a", 9)])),
            typed("adr", "AGENT", &verified(&[("claude-code/x", 12)])),
            typed("adr", "NONE", ""),
            typed("adr", "STALE", &human),
            typed("adr", "UNREADABLE", &format!("{human}stale_after: 1\n")),
            deprecated,
            draft,
        ];

        let found = confirmed_except(&docs, &[(&docs[4], Vec::new())]);

        assert_eq!(found, BTreeSet::from(["DRAFT", "SAME"]));
    }

    /// 1 月 20 日を現在時刻にし、間隔を solution の 5 日だけにしたときの、違反の契約名・ID・文。
    fn violated(docs: &[LoadedDoc]) -> Vec<(&'static str, &str, String)> {
        let mut config = prepared().config;
        config.stale_after_days = BTreeMap::from([("solution".to_string(), 5)]);
        let violations = item_violations(&config, docs, &at(&day(20)));
        let found = violations.into_iter().map(|v| {
            assert_eq!(v.upstreams, []);
            let Subject::Document(doc) = v.subject else {
                panic!("not a document: {:?}", v.subject);
            };
            (v.contract, doc.doc.id.as_str(), v.message)
        });
        found.collect()
    }

    fn contracts(doc: LoadedDoc) -> Vec<&'static str> {
        violated(&[doc]).into_iter().map(|(c, _, _)| c).collect()
    }

    #[test]
    fn high_risks_solutions_and_use_cases_need_a_human_verification() {
        for (type_id, lines, expected) in [
            ("risk", "level: high\n", &["unverified_high_risk"][..]),
            ("risk", "level: medium\n", &[]),
            ("risk", "level: low\n", &[]),
            ("risk", "", &[]),
            ("solution", "", &["unverified_validation"]),
            ("use_case", "", &["unverified_validation"]),
            ("requirement", "level: high\n", &[]),
        ] {
            let human = verified(&[("human:a", 10)]);
            let other = verified(&[("human:a", 9), ("claude-code/x", 12)]);

            let doc = |more: &str| typed(type_id, "A-1", &format!("{lines}{more}"));
            assert_eq!(contracts(doc("")), expected, "{type_id} {lines}");
            assert_eq!(contracts(doc(&other)), expected, "{type_id} {lines}");
            assert_eq!(contracts(doc(&human)), [""; 0], "{type_id} {lines}");
        }
    }

    #[test]
    fn expiry_and_interval_exclude_equal_times() {
        const EXPIRED: &str = "expired_item";
        const BEYOND: &str = "stale_after_beyond_interval";
        let (before, same) = ([("human:a", 9), ("claude-code/x", 18)], [("human:a", 18)]);
        for (type_id, entries, stale_after, expected) in [
            // 現在時刻と同じ時刻と、その 1 秒前。
            ("requirement", &before[..], "2026-01-20T00:00:00Z", &[][..]),
            ("requirement", &before, "2026-01-19T23:59:59Z", &[EXPIRED]),
            ("requirement", &before, "2099-01-01T00:00:00Z", &[]),
            // 起点は 18 日の確認で、間隔の終わりは 23 日。
            ("solution", &same, "2026-01-23T00:00:00Z", &[]),
            ("solution", &same, "2026-01-23T00:00:01Z", &[BEYOND]),
            ("solution", &same, "2026-01-19T00:00:00Z", &[EXPIRED]),
            // 数える確認が無いので、起点は 10 日の generated.at になる。
            (
                "solution",
                &before,
                "2026-01-15T00:00:00Z",
                &["unverified_validation", EXPIRED],
            ),
            (
                "solution",
                &before,
                "2026-01-15T00:00:01Z",
                &["unverified_validation", EXPIRED, BEYOND],
            ),
        ] {
            let lines = format!("{}stale_after: \"{stale_after}\"\n", verified(entries));

            let found = contracts(typed(type_id, "A-1", &lines));

            assert_eq!(found, expected, "{type_id} {stale_after}");
        }
    }

    #[test]
    fn unrepresentable_interval_end_is_not_beyond() {
        let doc = typed(
            "solution",
            "SOL-1",
            "stale_after: \"9999-12-31T00:00:00Z\"\n",
        );
        for (days, expected) in [(1, 1), (u32::MAX, 0)] {
            let mut config = prepared().config;
            config.stale_after_days = BTreeMap::from([("solution".to_string(), days)]);

            let found = item_violations(&config, std::slice::from_ref(&doc), &at(&day(20)));

            let beyond = found
                .iter()
                .filter(|v| v.contract == "stale_after_beyond_interval");
            assert_eq!(beyond.count(), expected, "{days}");
        }
    }

    #[test]
    fn item_violations_are_ordered_by_contract_and_id_with_messages() {
        let late = "stale_after: \"2099-01-01T00:00:00Z\"\n";
        let past = "stale_after: \"2000-01-01T00:00:00Z\"\n";
        let mut deprecated = typed("risk", "RISK-0", &format!("level: high\n{past}"));
        deprecated.doc.status = Some("deprecated".to_string());
        let mut draft = typed("risk", "RISK-2", &format!("level: high\n{past}"));
        draft.doc.status = Some("draft".to_string());
        let mut unread = typed("use_case", "UC-0", "");
        unread.frontmatter = None;
        let docs = [
            typed("solution", "SOL-2", late),
            typed("use_case", "UC-1", past),
            draft,
            typed("solution", "SOL-1", late),
            typed("risk", "RISK-1", "level: high\n"),
            deprecated,
            typed("use_case", "UC-2", "stale_after: 1\n"),
            unread,
        ];

        let found = violated(&docs);

        let risk = "is a high risk without a human verification since its generated.at";
        let validation = "has no human verification since its generated.at";
        let expired = "has a stale_after earlier than the current time";
        let beyond = "has a stale_after more than 5 days after its generated.at or latest human verification";
        let expected = [
            ("unverified_high_risk", "RISK-1", risk),
            ("unverified_high_risk", "RISK-2", risk),
            ("unverified_validation", "SOL-1", validation),
            ("unverified_validation", "SOL-2", validation),
            ("unverified_validation", "UC-1", validation),
            ("expired_item", "RISK-2", expired),
            ("expired_item", "UC-1", expired),
            ("stale_after_beyond_interval", "SOL-1", beyond),
            ("stale_after_beyond_interval", "SOL-2", beyond),
        ];
        assert_eq!(found, expected.map(|(c, id, m)| (c, id, m.to_string())));
    }
}
