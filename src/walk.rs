//! 対話の `verify` が人に選ばせる候補と、確認の対象とその順を計算する。入出力を持たない。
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

/// 候補と確認の対象を計算するのに使うグラフ。循環は無い。
#[derive(Debug)]
pub struct Walk<'a> {
    /// 有効な item。ID の順に並ぶ。
    active: BTreeMap<&'a str, Candidate<'a>>,
    /// 上流の item の ID ごとの、直接の下流の item の ID。ID の順に並ぶ。
    downstreams: BTreeMap<&'a str, Vec<&'a str>>,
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
        let mut downstreams: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (from, to) in edges {
            let ends = (
                active.get_key_value(from.as_str()),
                active.get_key_value(to.as_str()),
            );
            if let (Some((from, _)), Some((to, _))) = ends {
                upstreams.entry(from).or_default().push(to);
                downstreams.entry(to).or_default().push(from);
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
        Self {
            active,
            downstreams,
            remaining,
        }
    }

    /// 根の `solution` の候補。自分か下流に対象の item が残るものを、ID の順に返す。
    pub fn roots(&self) -> Vec<Candidate<'a>> {
        let remaining = self.remaining.iter().map(|id| self.active[id]);
        remaining
            .filter(|c| c.doc.doc.type_id == SOLUTION)
            .collect()
    }

    /// 枝の 1 段の候補。item の直接の下流のうち、自分か下流に対象の item が残るものを、ID の順に返す。
    pub fn children(&self, id: &str) -> Vec<Candidate<'a>> {
        let children = self.downstreams_of(id).iter();
        let remaining = children.filter(|id| self.remaining.contains(*id));
        remaining.map(|id| self.active[id]).collect()
    }

    /// 根から決めた item までの経路の item と、決めた item の下流のすべてのうち、対象の item を返す。
    /// この範囲の中の辺だけで数えた、根から届く最も長い経路の短い順、同じ長さの中は ID の順に並ぶ。`path` は 1 つ以上で、隣り合う上流と下流の順に渡す。
    pub fn targets(&self, path: &[&str]) -> Vec<&'a LoadedDoc> {
        let mut range: BTreeSet<&str> = path.iter().copied().collect();
        let mut rest: Vec<&str> = path.last().copied().into_iter().collect();
        while let Some(id) = rest.pop() {
            let downstreams = self.downstreams_of(id).iter();
            rest.extend(downstreams.filter(|id| range.insert(id)));
        }
        // 範囲の中の上流のうち、まだ並べていないものの数。
        let mut waiting: BTreeMap<&str, usize> = BTreeMap::new();
        for id in range.iter().flat_map(|id| self.downstreams_of(id)) {
            if range.contains(id) {
                *waiting.entry(id).or_default() += 1;
            }
        }
        let mut targets = Vec::new();
        // 最後の上流を並べた次の層に入るので、層の番号は最も長い経路の長さになる。
        let mut layer: Vec<&str> = path.first().copied().into_iter().collect();
        while !layer.is_empty() {
            layer.sort_unstable();
            let items = layer.iter().map(|id| self.active[*id]);
            targets.extend(items.filter(|c| !c.confirmed).map(|c| c.doc));
            let mut next = Vec::new();
            for id in layer.iter().flat_map(|id| self.downstreams_of(id)) {
                if let Some(count) = waiting.get_mut(id) {
                    *count -= 1;
                    if *count == 0 {
                        next.push(*id);
                    }
                }
            }
            layer = next;
        }
        targets
    }

    fn downstreams_of(&self, id: &str) -> &[&'a str] {
        self.downstreams.get(id).map_or(&[], Vec::as_slice)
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

    fn ids(docs: &[&LoadedDoc]) -> Vec<String> {
        docs.iter().map(|d| d.doc.id.clone()).collect()
    }

    /// 有効な `requirement` を `all` の順に渡したときの、`path` で決めた枝の対象の ID。
    fn targets(
        all: &[&str],
        pairs: &[(&str, &str)],
        confirmed: &[&str],
        path: &[&str],
    ) -> Vec<String> {
        let docs: Vec<_> = all.iter().map(|id| stable("requirement", id)).collect();
        let confirmed = confirmed.iter().copied().collect();
        ids(&Walk::new(&docs, &edges(pairs), &confirmed).targets(path))
    }

    #[test]
    fn children_are_direct_downstreams_with_a_target_in_themselves_or_downstream() {
        let mut docs: Vec<_> = ["F", "E", "D", "C", "B", "A"]
            .map(|id| stable("requirement", id))
            .into();
        docs.push(item("requirement", "G.md", "G", "deprecated"));
        docs.push(stable("requirement", "H"));
        // B は確認済みで下流の E が対象、C は対象、D は下流も含めて確認済み、G は deprecated。
        let edges = edges(&[
            ("C", "A"),
            ("B", "A"),
            ("D", "A"),
            ("G", "A"),
            ("E", "B"),
            ("E", "C"),
            ("F", "D"),
            ("H", "G"),
        ]);

        let walk = Walk::new(&docs, &edges, &BTreeSet::from(["A", "B", "D", "F"]));

        let children = |id| -> Vec<(&str, bool)> {
            let children = walk.children(id).into_iter();
            children
                .map(|c| (c.doc.doc.id.as_str(), c.confirmed))
                .collect()
        };
        assert_eq!(children("A"), [("B", true), ("C", false)]);
        // 複数の親を持つ item は、どの親の子にもなる。
        assert_eq!(children("B"), [("E", false)]);
        assert_eq!(children("C"), [("E", false)]);
        assert_eq!(children("D"), []);
        assert_eq!(children("E"), []);
    }

    #[test]
    fn targets_are_ordered_by_the_longest_path_from_the_root_and_id() {
        let all = ["Z", "D", "C", "B", "A"];
        for (pairs, confirmed, expected) in [
            // 幅優先で初めに届く層では、A が B と C より先になる。
            (
                &[("B", "Z"), ("C", "B"), ("A", "C"), ("A", "Z"), ("D", "Z")][..],
                &[][..],
                ["Z", "B", "D", "C", "A"].as_slice(),
            ),
            // 確認済みの item は、対象にしないが、層には数える。
            (
                &[("B", "Z"), ("C", "B"), ("A", "C"), ("A", "Z"), ("D", "Z")],
                &["Z", "B", "C"],
                &["D", "A"],
            ),
            // 層の中の順は、親の順でなく、自分の ID の順になる。
            (
                &[("B", "Z"), ("C", "Z"), ("D", "B"), ("A", "C")],
                &[],
                &["Z", "B", "C", "A", "D"],
            ),
            // 長さの等しい 2 つの経路で届く item は、1 度だけ出る。
            (
                &[("D", "Z"), ("C", "Z"), ("A", "D"), ("A", "C"), ("B", "D")],
                &[],
                &["Z", "C", "D", "A", "B"],
            ),
        ] {
            let found = targets(&all, pairs, confirmed, &["Z"]);
            assert_eq!(found, expected, "{pairs:?} {confirmed:?}");
        }
    }

    #[test]
    fn targets_are_the_path_and_everything_below_the_chosen_item() {
        // P の別の子 S から D へは、C からよりも 1 段長い経路で届く。
        let all = ["R", "P", "S", "S2", "C", "D", "E", "G", "H", "T"];
        let pairs = [
            ("P", "R"),
            ("S2", "R"),
            ("S", "P"),
            ("C", "P"),
            ("D", "C"),
            ("T", "S"),
            ("D", "T"),
            ("G", "C"),
            ("H", "G"),
            ("E", "D"),
            ("E", "R"),
        ];
        let targets = |path: &[&str]| targets(&all, &pairs, &["P"], path);
        let below_p = ["C", "S", "G", "T", "D", "H", "E"];
        assert_eq!(targets(&["R"]), [&["R", "S2"][..], &below_p].concat());
        assert_eq!(targets(&["R", "P"]), [&["R"][..], &below_p].concat());
        // S が範囲から外れると、D の層は C からの経路だけで決まり、G と同じになる。
        assert_eq!(targets(&["R", "P", "C"]), ["R", "C", "D", "G", "E", "H"]);
        assert_eq!(targets(&["R", "P", "C", "D", "E"]), ["R", "C", "D", "E"]);
        // 選ばなかった経路の item は、範囲にも層にも入らない。
        assert_eq!(targets(&["R", "E"]), ["R", "E"]);
    }

    #[test]
    fn targets_leave_out_items_reached_only_through_deprecated_ones() {
        let docs = [
            stable("solution", "SOL-1"),
            item("use_case", "UC-1.md", "UC-1", "deprecated"),
            item("use_case", "UC-2.md", "UC-2", "draft"),
            stable("requirement", "REQ-1"),
            stable("requirement", "REQ-2"),
        ];
        // REQ-1 へは deprecated の UC-1 だけを、REQ-2 へは UC-1 と UC-2 のどちらも経由して届く。
        let edges = edges(&[
            ("UC-1", "SOL-1"),
            ("UC-2", "SOL-1"),
            ("REQ-1", "UC-1"),
            ("REQ-2", "UC-1"),
            ("REQ-2", "UC-2"),
        ]);

        let walk = Walk::new(&docs, &edges, &BTreeSet::new());

        assert_eq!(ids(&walk.targets(&["SOL-1"])), ["SOL-1", "UC-2", "REQ-2"]);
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
