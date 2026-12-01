---
id: "ADR-35636015-710a-4cf8-b6ba-48ca047efed0"
type: adr
name: "design の satisfies 対象に test_plan を含める"
section: graph-model
status: stable
sources:
  - id: "issue-583"
    resource: "https://github.com/yasunori0418/layat/issues/583"
    title: "#583"
  - id: "issue-237"
    resource: "https://github.com/yasunori0418/layat/issues/237"
    title: "#237"
  - id: "issue-203"
    resource: "https://github.com/yasunori0418/layat/issues/203"
    title: "#203"
origin: "epic #203 の grilling セッション（2026-08-08）で確定。ADR-0049 §4 を書き直した"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
references:
  - "ADR-96c9e105-7468-46f2-a786-99425fc510c1"
  - "ADR-2457aa00-fab7-4c99-af53-2e6643c21c79"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T07:29:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:26:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:09:14+09:00"
---
# design の satisfies 対象に test_plan を含める

- ステータス: stable
- 日付: 2026-11-03
- 関連: [テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md), [model.yaml で組み込みモデルを全面置換し、汎用の型名を使う](model-yaml-full-replacement.md), GitHub Issue #583, #237, #203, `docs/model.yaml`
- 起点: epic #203 の grilling セッション（2026-08-08）で確定。ADR-0049 §4 を書き直した

## 背景

design の `satisfies` は `requirement` だけを対象にしていた。テスト計画にあたる `requirement` を test_plan へ
移す（[テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md)）と、それらを `satisfies` で指していた design item の辺は
張り先を失う。中には `satisfies` がその 1 本だけの design item もあり、移した途端に design 側が接続漏れになる。

## 決定

design の親に test_plan を加え、`satisfies` の対象を `requirement` と `test_plan` にする。

## 根拠

テストハーネスの実装形を表す design は、`requirement` ではなくテスト計画を満たす実体である。これは
`satisfies` の語義に収まる。移す側は辺の張り先を新しい TP の ID へ替えるだけで済む。

## 棄却した代替案

### design 側の接続漏れを許容する

張り忘れではない接続漏れが残り、warning が張り忘れの信号としてはたらかなくなる。

### design から test_plan への専用 relation を新設する

`satisfies` と意味が重なる relation を 2 本持つことになる。design item を書くたびに、どちらを張るかを
判断しなければならない。
