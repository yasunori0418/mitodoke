---
id: "ADR-0c7b62f5-4881-4fc5-9b2b-3439bf06fce8"
type: adr
name: "verify の対話は、確認の対象が残る solution が 1 本だけなら、選ばせずに根にする"
description: "起点に solution を選んだとき、確認の対象が自分か下流に残る solution が 1 本なら選ばせずに根にし、2 本以上なら ID の順の一覧から選ばせ、0 本なら exit code 0 で終わる。adr と ubiquitous_term の一覧が空のときも exit code 0 で終わる。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-91d9d35f-bfba-47bf-b2ba-038c740a76df"
  - "ADR-bf8f1365-3494-4853-8d70-fa938bb0c5f1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:35:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:33+09:00"
---
# verify の対話は、確認の対象が残る solution が 1 本だけなら、選ばせずに根にする

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の起点に選べる型を、solution・adr・ubiquitous_term にする](verify-starts-from-solution-adr-or-term.md), [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](verify-walk-follows-propagating-relations-apart-from-stale-judgement.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify の起点に選べる型を、solution・adr・ubiquitous_term にする](verify-starts-from-solution-adr-or-term.md)
は、`solution` を起点に選んだときに、根の `solution` から枝を選ばせると決めた。`solution` が何本もあるときの根の
選び方と、確認の対象が 1 つも無いときの終わり方は決まっていなかった。

## 決定

起点に `solution` を選んだときの根の候補は、確認の対象が自分か下流に残る `solution` とする。候補の数ごとに、
次のとおりに扱う。

| 候補の数 | 扱い |
|---|---|
| 1 本 | 選ばせずに、その `solution` を根にする |
| 2 本以上 | ID の順に並べた一覧から選ばせる |
| 0 本 | 確認の対象が無いとして、exit code 0 で終わる |

起点に `adr` か `ubiquitous_term` を選び、一覧に出す item が無いときも、exit code 0 で終わる。

## 根拠

- 候補が 1 本なら、選ぶ余地が無い
- 確認の対象が無いことは、入力や環境の誤りではない

## 棄却した代替案

### 候補が 1 本でも選ばせる

選ぶ余地の無い問いに、人が毎回答えることになる。
