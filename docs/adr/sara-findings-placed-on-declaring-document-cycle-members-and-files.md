---
id: "ADR-20444d65-9264-4095-b9a8-bebbf337e9c1"
type: adr
name: "check は、sara の指摘を、relation を張る側の文書、循環に入る文書ごと、ID が重複したファイルごとの item にする"
description: "check は、壊れた参照と不正な relation を relation を張る側の文書の item、冗長な relation を逆向きの名前で書いた側の文書の item、循環を循環に入る文書ごとの item、ID の重複を同じ ID を持つファイルごとの item、文書を 1 つに絞れない指摘をファイルの item にする。"
section: json-output
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:57+09:00"
---
# check は、sara の指摘を、relation を張る側の文書、循環に入る文書ごと、ID が重複したファイルごとの item にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`check` の item は、契約と文書の組を単位とする。sara-core の指摘には、文書 1 つに結べないものがある。壊れた参照・不正な
relation・冗長な relation は ID を 2 つ持ち、循環は 2 つ以上の文書にまたがる。冗長な relation は、上流への同じ辺を両側の
文書に書いたときに出るので、2 つの文書がどちらも relation を書いている。ID の重複は、1 つの ID を 2 つ以上のファイルが
持つ。必須のフィールドの空の値の指摘は、文書を 1 つに絞れないことがある。

## 決定

- 壊れた参照と不正な relation は、relation を張る側の文書の item にする
- 冗長な relation は、逆向きの名前（`is_covered_by` など）で書いた側の文書の item にする
- 循環は、循環に入る文書ごとに item を 1 つ作る
- ID の重複は、同じ ID を持つファイルごとに、ファイルを表す item を 1 つ作る
- 必須のフィールドの空の値の指摘で、文書を 1 つに絞れないときは、sara-core が返したパスのファイルを表す item にする
- `supersedes` の先が `deprecated` でない違反は、mitodoke の契約だが、同じ規則で、`supersedes` を張る側の ADR の item にする

## 根拠

壊れた参照と不正な relation では、直すのは relation を書いた側のファイルなので、張る側の文書を指せば、直す文書が item から分かる。

冗長な relation で逆向きの名前を書いた文書は、sara-core が返す 1 つ目の ID と一致し、指摘に添えるファイルとも同じになる。どちらの
文書が返るかは relation の種類で決まり、走査の順に左右されない。

ID の重複を文書の item にすると、`key` が同じ ID になる。2 つのファイルが 1 つの item にまとまり、片方のパスしか出ない。

## 棄却した代替案

### ID を 2 つ持つ指摘を、両方の文書の item にする

1 つの違反が 2 つの item になり、件数が違反の数と合わない。壊れた参照と不正な relation では、直すのは relation を書いた側だけ
である。

### 冗長な relation を、主の向きの名前を書いた文書の item にする

`covers` などを書いた文書を対象にする案。sara-core が返す ID を入れ替える実装が要り、`gap` が指摘に添えるファイルと食い違う。

### 循環と ID の重複を、最初の ID の文書 1 つの item にまとめる

代表が、sara-core の返す並びに左右される。ID が重複したファイルは、片方しか分からない。
