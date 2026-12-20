---
id: "TC-d01f7b5e-72fb-44e8-90ce-6df39f771d45"
type: test_condition
name: "index.md は deprecated の item を主題の節から外し、末尾の節にまとめる"
description: "index.md は deprecated の item を主題の節から外し、末尾の節にまとめる"
status: stable
mitigates:
  - "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:15:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:24:22+09:00"
---
# index.md は deprecated の item を主題の節から外し、末尾の節にまとめる

## 検証のテーマ

`index` が生成する `index.md` で、`status` が `deprecated` の item が主題の並びから外れ、末尾の節に主題で
分けずにまとめて出ることを確かめる。[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../../requirements/index-md-shape.md) の「有効でない item の節」の節が、末尾の節の置き方と見出しを定める。

fixture では、次の `index.md` を確かめる。

- `section` の節に分ける型、分けない型、区分の `index.md` のそれぞれで、deprecated の item が末尾の節に出る
- 区分の `index.md` の末尾の節に、deprecated の test_condition と test_case が 1 つの並びで出る
- deprecated の item が 1 件も無い `index.md` に、末尾の節が出ない
- 主題の並びが空の `index.md` で、題の直後に末尾の節が出る
- `status` が `draft` の item が主題の並びに残る
- 末尾の節の見出しが ``## Inactive items (`deprecated`)`` である

拾う失敗の向きは、[index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) のうち、deprecated の item が主題の並びに出るか、有効な item が末尾の節に出る
向きである。

生成した `index.md` を期待の全文と比べれば合否が決まるので、因子の表から展開するテスト設計を持たない。
