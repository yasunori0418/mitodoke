---
id: "ADR-180c342c-e984-4599-9917-8e81cf7a9979"
type: adr
name: "check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる"
description: "check は、読み飛ばしたファイルが 1 つでもあれば、item 1 つで判定できる 7 つの契約だけを働かせ、ほかの item やファイルが要る契約は働かせずに、その契約の名前を結果の情報に記録する。"
section: inspection
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:02+09:00"
---
# check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 働かせるのは、構造の契約の 7 項目である → 見直しの義務の 4 つを加える決定に変えて [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)
> - 構造の契約のほかの項目と、つながりの欠けは働かせない → [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)
> - 働かせなかった契約の名前を、結果の情報に記録する → [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`check` は、読み飛ばしたファイルを失敗の item にして exit code 1 で終わる。このとき、ほかの契約をどこまで働かせるかは
決まっていなかった。

読み飛ばした item はドキュメントグラフに入らない。欠けたグラフで判定すると、偽の指摘が出る。たとえば、読めない risk が
覆っている requirement が threatens されないと報告され、読めない item を指す relation が壊れた参照と報告される。

## 決定

読み飛ばしたファイルが 1 つでもあれば、`check` は、読み飛ばしの item のほかに、item 1 つで判定できる契約だけを働かせる。

- 働かせるのは、構造の契約の次の 7 項目である。frontmatter の形、ID の置き場所、risk の `level` の導出、宣言の無い
  frontmatter のキー、OKF のキーの形と値、OKF に重ねる制約、型と置き場所の一致
- 構造の契約のほかの項目と、つながりの欠けは働かせない。「`sara check`」の項目は、ID の重複と必須のフィールドの空の値を
  含めて、8 つの契約のどれも働かせない
- 働かせなかった契約の名前を、結果の情報に記録する

## 根拠

item 1 つで決まる違反は、ほかの item が欠けていても正しく判定できる。読めないファイルと一緒に出せば、1 回の実行で直せる。

ほかの item やファイルが要る契約を働かせなければ、読めないファイルを直せば消える偽の指摘が出ない。読み飛ばしで exit code は
1 に決まっているので、働かせない契約があっても、CI が成功することは無い。

## 棄却した代替案

### すべての契約を働かせる

読めないファイル 1 つを直せば消える偽の指摘が並び、本当の指摘と見分けられない。

### 読み飛ばしの item だけを出して終える

item 1 つで決まる違反まで隠れ、直すたびに実行し直すことになる。

### ID の重複と必須のフィールドの空の値の指摘は出す

読み飛ばしがあるときに働かせる契約の規則に、例外が増える。
