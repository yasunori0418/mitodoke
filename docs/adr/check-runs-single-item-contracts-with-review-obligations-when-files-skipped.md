---
id: "ADR-ec85f440-0a5f-49fe-9230-7b012d67bd57"
type: adr
name: "check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる"
description: "check は、読み飛ばしたファイルが 1 つでもあれば、構造の契約の 7 項目と見直しの義務の 4 つの、item 1 つで判定できる契約だけを働かせ、ほかの契約は働かせずに、その契約の名前を結果の情報に記録する。"
section: inspection
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
supersedes:
  - "ADR-180c342c-e984-4599-9917-8e81cf7a9979"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:37+09:00"
---
# check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる

- ステータス: stable
- 日付: 2026-12-30
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定。check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる ADR を書き直した

## 背景

`check` は、読み飛ばしたファイルを失敗の item にして exit code 1 で終わる。このとき、ほかの契約をどこまで働かせるかを決める。

読み飛ばした item はドキュメントグラフに入らない。欠けたグラフで判定すると、偽の指摘が出る。たとえば、読めない risk が
覆っている requirement が threatens されないと報告され、読めない item を指す relation が壊れた参照と報告される。

見直しの義務の契約にも、item 1 つで決まるものと、ほかの item や基準の側のファイルが要るものがある。

## 決定

読み飛ばしたファイルが 1 つでもあれば、`check` は、読み飛ばしの item のほかに、item 1 つで判定できる契約だけを働かせる。

- 構造の契約では、次の 7 項目を働かせる。frontmatter の形、ID の置き場所、risk の `level` の導出、宣言の無い
  frontmatter のキー、OKF のキーの形と値、OKF に重ねる制約、型と置き場所の一致
- 見直しの義務では、次の 4 つを働かせる。人の確認が無い high の risk、人の確認が無い有効な solution と use_case、stale_after の
  期限切れ、stale_after の間隔の超過
- 構造の契約のほかの項目と、つながりの欠けと、見直しの義務の再確認待ちと generated の更新漏れは働かせない。「`sara check`」の
  項目は、ID の重複と必須のフィールドの空の値を含めて、8 つの契約のどれも働かせない
- 働かせなかった契約の名前を、結果の情報に記録する。記録の形は [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md) が決める

## 根拠

item 1 つで決まる違反は、ほかの item が欠けていても正しく判定できる。読めないファイルと一緒に出せば、1 回の実行で直せる。

ほかの item やファイルが要る契約を働かせなければ、読めないファイルを直せば消える偽の指摘が出ない。再確認待ちには上流の item が、
更新漏れには基準の側のファイルが要る。読み飛ばしで exit code は 1 に決まっているので、働かせない契約があっても、CI が成功する
ことは無い。

## 棄却した代替案

### すべての契約を働かせる

読めないファイル 1 つを直せば消える偽の指摘が並び、本当の指摘と見分けられない。

### 読み飛ばしの item だけを出して終える

item 1 つで決まる違反まで隠れ、直すたびに実行し直すことになる。

### ID の重複と必須のフィールドの空の値の指摘は出す

読み飛ばしがあるときに働かせる契約の規則に、例外が増える。

### 見直しの義務は 6 つとも働かせない

item 1 つで決まる指摘まで隠れ、直すたびに実行し直しになる。
