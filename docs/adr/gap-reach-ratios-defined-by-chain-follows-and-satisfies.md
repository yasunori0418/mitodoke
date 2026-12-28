---
id: "ADR-27b9a0d2-18f5-4332-8a6d-041a3bc8a35d"
type: adr
name: "gap の到達率を連鎖の到達と分母の数え方で定め、exit code には効かせない"
description: "gap は requirement・test_plan・quality の 3 つの到達率を、免除されていない有効な item を分母に、連鎖の末端まで届く item を分子にして result.info に出し、分母が 0 なら比を 1 にし、到達率で exit code を変えない。"
section: inspection
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-89e932f4-e4fe-4387-b9e8-d697c4d1ec2f"
  - "ADR-bb13e2a5-b2ce-4af9-9148-37f4e92ef050"
  - "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:34+09:00"
---
# gap の到達率を連鎖の到達と分母の数え方で定め、exit code には効かせない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](quality-infrastructure-exempt.md), [requirement に risk_exempt を設け、理由を書いた requirement を未カバーから外す](requirement-risk-exempt.md), [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

要件は、`gap` の到達率を item にせず `result.info` に置くと決めている。何を分母と分子にするかは、要件にも
設計にも stable の ADR にも無かった。[quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](quality-infrastructure-exempt.md) は、`infrastructure_exempt` を持つ `quality` を `quality` の
到達率の分母に入れないことだけを決めている。

写した契約テストは、`requirement`・`test_plan`・`quality` の 3 つの到達率の値と、分母が 0 の場合を確かめている。

## 決定

`gap` は、`requirement`・`test_plan`・`quality` の 3 つの到達率を `result.info` に情報として出す。

- `requirement` の分母は、`risk_exempt` を持たない有効な `requirement` の数とする。分子は、そのうち、有効な
  `risk` に `threatens` され、その `risk` が有効な `test_condition` に `mitigates` され、その `test_condition` が
  有効な `test_case` に `covers` されている `requirement` の数とする。`design` を経由するつながりは数えない
- `test_plan` の分母は有効な `test_plan` の数、分子はそのうち有効な `test_case` に `follows` されている
  `test_plan` の数とする
- `quality` の分母は、`infrastructure_exempt` を持たない有効な `quality` の数とする。分子は、そのうち有効な
  `infrastructure` に `satisfies` されている `quality` の数とする
- 到達率は、分母の数、分子の数、分子を分母で割った比を持つ。比は丸めない。分母が 0 のときの比は 1 とする
- 到達率はつながりの欠けに数えず、exit code を変えない。どの `test_case` にも `follows` されない `test_plan` は、
  到達率に現れるだけで、該当にはならない

写した契約テストのうち、到達率だけが 1 未満で exit code 1 になる期待は、exit code 0 の期待に読み替える。

## 根拠

要件は到達率を `result.info` に置くと決めているので、中身を書かないと実装が決まらない。写した契約テストの定義は
3 つの到達率と分母が 0 の場合を確かめていて、要件に書く文はその範囲で済む。

[有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md) は、すべての節で有効な item だけを数えると決めているが、到達率に及ぶかは決めていない。写した契約テストは、
`deprecated` の `risk`・`test_condition`・`test_case`・`infrastructure` を到達率でも外すことを確かめているので、
3 つの定義のどれにも「有効な」を書く。

`design` を経由するつながりを数えないのは、要件が `design` を未カバーの指標に数えないと定めているためである。

比を丸めないのは、写した契約テストが JSON の比を 1/3 との一致で確かめているためである。

exit code の共通の規則で 1 を返すのは、`gap` に該当があるときである。到達率は該当ではないので、exit code を変えない。

## 棄却した代替案

### 分母が 0 のときは比を出さない

item が 0 件のグラフで比が欠け、写した契約テストの 0 件の期待を読み替えることになる。

### 到達率を製品から外す

[gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md) と
[quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](quality-infrastructure-exempt.md) の、stable の 2 本を置き換えることになり、`follows` されない
`test_plan` の欠けを示す唯一の数字も消える。
