//! 対話の `verify` が人に選ばせる候補を計算する。入出力を持たない。
//! 有効な item のうち確認済みでないものを、対象の item と呼ぶ。

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;

use crate::builtin::{ADR, SOLUTION, UBIQUITOUS_TERM};
use crate::load::LoadedDoc;

/// 起点に選べる型。選ばせる順に並ぶ。
pub const ROOT_TYPES: [&str; 3] = [SOLUTION, ADR, UBIQUITOUS_TERM];

/// 候補の item 1 つ。
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub doc: &'a LoadedDoc,
    /// 確認済みか。
    pub confirmed: bool,
}

/// 候補を計算するのに使うグラフ。
#[derive(Debug)]
pub struct Walk<'a> {
    /// 有効な item。ID の順に並ぶ。
    active: BTreeMap<&'a str, Candidate<'a>>,
    /// 自分か下流に対象の item が残る item の ID。
    remaining: BTreeSet<&'a str>,
}

impl<'a> Walk<'a> {
    /// `edges` は下流と上流の ID の組で、両端が有効な item のものだけを使う。`confirmed` は確認済みの item の ID である。
    pub fn new(
        docs: &'a [LoadedDoc],
        edges: &BTreeSet<(String, String)>,
        confirmed: &BTreeSet<&str>,
    ) -> Self {
        let active = docs.iter().filter(|d| d.is_active()).map(|doc| {
            let id = doc.doc.id.as_str();
            let confirmed = confirmed.contains(id);
            (id, Candidate { doc, confirmed })
        });
        let active: BTreeMap<&str, Candidate<'_>> = active.collect();
        let mut upstreams: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (from, to) in edges {
            let ends = (
                active.get_key_value(from.as_str()),
                active.get_key_value(to.as_str()),
            );
            if let (Some((from, _)), Some((to, _))) = ends {
                upstreams.entry(from).or_default().push(to);
            }
        }
        let targets = active.iter().filter(|(_, c)| !c.confirmed);
        let mut rest: Vec<&str> = targets.map(|(id, _)| *id).collect();
        let mut remaining = BTreeSet::new();
        while let Some(id) = rest.pop() {
            if remaining.insert(id) {
                rest.extend(upstreams.get(id).into_iter().flatten());
            }
        }
        Self { active, remaining }
    }

    /// 根の `solution` の候補。自分か下流に対象の item が残るものを、ID の順に返す。
    pub fn roots(&self) -> Vec<Candidate<'a>> {
        let remaining = self.remaining.iter().map(|id| self.active[id]);
        remaining
            .filter(|c| c.doc.doc.type_id == SOLUTION)
            .collect()
    }

    /// 型の対象の item を、ファイル名のバイト順に返す。同じ名前のものはパスの順に並べる。
    pub fn listed(&self, type_id: &str) -> Vec<&'a LoadedDoc> {
        let targets = self.active.values().filter(|c| !c.confirmed).map(|c| c.doc);
        let mut listed: Vec<_> = targets.filter(|d| d.doc.type_id == type_id).collect();
        listed.sort_by_cached_key(|d| {
            let path = d.doc.root.join(&d.doc.path);
            (path.file_name().map(OsStr::to_os_string), path)
        });
        listed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::loaded;

    fn item(type_id: &str, path: &str, id: &str, status: &str) -> LoadedDoc {
        let content = format!("---\nid: {id}\nstatus: {status}\n---\n");
        loaded(type_id, path, &content)
    }

    fn stable(type_id: &str, id: &str) -> LoadedDoc {
        item(type_id, &format!("{id}.md"), id, "stable")
    }

    /// 辺は下流と上流の組で渡す。
    fn edges(edges: &[(&str, &str)]) -> BTreeSet<(String, String)> {
        let edges = edges.iter();
        edges
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect()
    }

    #[test]
    fn roots_are_solutions_with_a_target_in_themselves_or_downstream() {
        let docs = [
            stable("solution", "SOL-5"),
            stable("solution", "SOL-4"),
            stable("solution", "SOL-3"),
            stable("solution", "SOL-2"),
            stable("solution", "SOL-1"),
            item("solution", "SOL-0.md", "SOL-0", "deprecated"),
            stable("use_case", "UC-1"),
            stable("use_case", "UC-2"),
            item("use_case", "UC-3.md", "UC-3", "deprecated"),
            item("requirement", "REQ-1.md", "REQ-1", "draft"),
            stable("requirement", "REQ-2"),
        ];
        // SOL-4 は自分が対象、SOL-3 と SOL-5 は 2 段下の REQ-1 が対象、SOL-1 と SOL-2 には対象が残らない。
        let edges = edges(&[
            ("UC-1", "SOL-3"),
            ("UC-1", "SOL-5"),
            ("REQ-1", "UC-1"),
            ("UC-2", "SOL-2"),
            ("UC-3", "SOL-1"),
            ("REQ-2", "UC-2"),
            ("REQ-1", "UC-3"),
            ("REQ-1", "SOL-0"),
            ("REQ-1", "REQ-9"),
        ]);
        let confirmed = ["SOL-1", "SOL-2", "SOL-3", "SOL-5", "UC-1", "UC-2", "REQ-2"];

        let walk = Walk::new(&docs, &edges, &BTreeSet::from(confirmed));

        let roots = walk.roots();
        let roots: Vec<_> = roots
            .iter()
            .map(|c| (c.doc.doc.id.as_str(), c.confirmed))
            .collect();
        assert_eq!(roots, [("SOL-3", true), ("SOL-4", false), ("SOL-5", true)]);
    }

    #[test]
    fn list_has_targets_of_the_type_in_file_name_order() {
        let docs = [
            item("adr", "a.md", "ADR-1", "stable"),
            item("adr", "a-b.md", "ADR-2", "draft"),
            item("adr", "B.md", "ADR-3", "stable"),
            item("adr", "y/c.md", "ADR-4", "stable"),
            item("adr", "x/c.md", "ADR-5", "stable"),
            item("adr", "x/0.md", "ADR-6", "deprecated"),
            item("adr", "x/1.md", "ADR-7", "stable"),
            item("ubiquitous_term", "x/2.md", "UBQ-1", "stable"),
        ];

        let walk = Walk::new(&docs, &BTreeSet::new(), &BTreeSet::from(["ADR-7"]));

        let ids = |type_id| -> Vec<&str> {
            let listed = walk.listed(type_id).into_iter();
            listed.map(|d| d.doc.id.as_str()).collect()
        };
        assert_eq!(ids("adr"), ["ADR-3", "ADR-2", "ADR-1", "ADR-5", "ADR-4"]);
        assert_eq!(ids("ubiquitous_term"), ["UBQ-1"]);
        assert_eq!(ids("solution"), [""; 0]);
    }
}
