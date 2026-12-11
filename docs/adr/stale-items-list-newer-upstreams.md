---
id: "ADR-9e62b8fc-f3e1-42ef-89dc-66096535abe0"
type: adr
name: "再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添える"
description: "再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに、上流の ID・たどった relation の名前・上流の generated.at の書かれたままの値で添える。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:37:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:19+09:00"
---
# 再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添える

- ステータス: stable
- 日付: 2026-12-09
- 関連: [鮮度は上流の relation を辿って下流へ伝播させる](freshness-propagates-along-upstream-relations.md), [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

要件は、下流の item の基準時刻より上流の item の `generated.at` が新しければ、その下流の item を再確認待ちと
して報告すると定めていた。報告する item に何を添えるかは定めていなかった。

写した契約テストは、再確認待ちの要素が、基準時刻より新しい上流ごとに、上流の ID、宣言した relation の名前、
上流の `generated.at` の書かれたままの値を持つことを期待している。

## 決定

再確認待ちの item には、基準時刻より新しい `generated.at` を持つ上流を添える。上流と relation の組ごとに、
上流の ID、たどった relation の名前、上流の `generated.at` の書かれたままの値を持たせる。

添える上流の並びは
[gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md)
が決める。

## 根拠

再確認待ちの報告は、どの上流の変更を見直すかが分からないと、次の作業に移れない。relation の名前があれば、
どの辺で届いたか（たとえば `threatens` か `mitigates` か）が分かる。上流の `generated.at` の値があれば、
いつの変更かが分かる。

## 棄却した代替案

### 上流の ID だけを添える

どの relation で届いたかと、いつの変更かが分からず、写した契約テストの期待のうち 2 つのキーを捨てることに
なる。

### 添えない

利用者は、グラフをたどり直して上流を探すことになる。添える上流を ID の順に並べる決定も、宛先を失う。
