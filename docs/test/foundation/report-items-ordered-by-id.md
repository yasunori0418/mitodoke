---
id: "TC-2c713fe0-aad6-4fde-b74d-2afb7beffd30"
type: test_condition
name: "gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ"
description: "gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T00:52:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:03+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:36+09:00"
---

# gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ

## 検証のテーマ

`gap` と `fresh` の結果エンベロープで、文書を表す item が節ごとに文書の ID の順に並ぶことと、`fresh` の節が
見直しの義務の要件の列挙の順に並ぶことを確かめる。
[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md)
は、`gap` と `fresh` の文書を表す item を、節ごとに文書の ID の順に並べることと、
`fresh` の節の順を定める。

[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
の向きのうち、「`gap` と `fresh` の文書を表す item が、節ごとに文書の ID の順に並ばない」を拾う。

## テスト設計

技法は `equivalence_partitioning` にした。並びの規則は 2 つある。節の中の ID の順はサブコマンドと節に
よらず 1 つで、節の順は `fresh` だけで見る。どちらも因子の水準を 1 つずつ確かめれば足りる。
「1 つの節に文書の該当が 2 件以上ある」の水準は、`gap` と `fresh` のそれぞれと組む。因子はサブコマンドと節の 2 つで、どの水準も入力として有効である。

fixture は、文書の ID の順とファイル名の順が食い違う文書で組む。2 つの順が一致する fixture では、ファイル名の
順に並べる誤りが結果に表れない。

`fresh` と「`fresh` の 6 つの節のすべてに文書の該当がある」の水準の組では、基準のリビジョンを渡して 6 つの節に該当を置き、節が
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
の見直しの義務の列挙の順に並ぶことを見る。この水準は `fresh` だけと組む。
