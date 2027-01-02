---
id: "ADR-95d8f0ea-ddf1-41ad-bf93-e00c92de16f3"
type: adr
name: "据え置きの記録を読めないとき、fresh と keep は入力の誤りで終える"
description: "記録のファイルを TOML として読めないか、決まった形でないとき、fresh と keep は入力の誤りとして exit code 2 で終わり、ファイルが無いときと記録が 1 件も無いときは 0 件として受け付ける。"
section: commands
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
references:
  - "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
  - "ADR-20c65e6c-1cd5-47d5-a955-2a977d9b95ee"
  - "ADR-95e53e2e-cfdb-49db-be14-a67590f55df7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:16:53+09:00"
---
# 据え置きの記録を読めないとき、fresh と keep は入力の誤りで終える

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md), [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md), [mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う](unknown-config-keys-rejected-except-in-custom-definitions.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

据え置きの記録は、git で管理する 1 つの TOML のファイルに置く
（[据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md)）。
マージの衝突の直し方や手での編集によって、読めない形になることがある。`fresh` は記録を候補に当てるために、据え置きの記録を書く
サブコマンド `keep` は記録を書き足すために、このファイルを読む。読めないときの扱いを決める必要がある。

## 決定

記録のファイルを読めないとき、`fresh` と `keep` は、入力の誤りとして exit code 2 で終わる。次のどれかに当たれば、読めないとする。

- TOML として読めない。1 つの表の中で同じキーが重なるファイルも含む
- `records` が表の配列でない
- 要素に、`item`・`upstream`・`generated_at`・`by`・`at`・`reason` の 6 つのキーのどれかが無い
- 要素の `item`・`upstream`・`by`・`reason` が、空か文字列でない
- 要素の `reason` が、空白だけである
- 要素の `generated_at`・`at` が、文字列でないか時刻として読めない
- 同じ下流と上流の組が 2 度ある
- 定めていないキーがある。`records` が無いファイルでも同じ

次のファイルは受け付ける。

- ファイルが無いとき、空のとき、コメントだけのとき、`records` が無いとき、`records = []` のときは、記録が 0 件とする
- インラインの表の配列で書いた `records` は、`[[records]]` と同じに読む

消えた item や外れた辺への記録も、形は確かめる。

## 根拠

読めない記録があるまま続けると、記録のある候補が、記録の無い候補として出る。読む側は、誰も判断していないと受け取る。判断に使う
値を読めないときに `fresh` を止める決定（[fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md)）と同じ扱いになる。

ファイルが無いことは、まだ何も据え置いていない普通の状態なので、誤りにしない。

## 棄却した代替案

### 読めない記録を警告にして読み飛ばす

記録が気づかないうちに効かなくなり、記録が無いと読み違える。

### キーの欠けた記録を受け付ける

値が空の記録を拒むことと食い違う。`keep` が書く記録は必ず 6 つのキーを持つので、キーが欠けるのは壊れたファイルだけである。

### `reason` は、読むときは空の文字列だけを拒む

`keep` は空白だけの理由を拒む。読むときに受け付けると、`keep` が書けない記録が、手で書けば通る。

### 定めていないキーを見逃す

`keep` はファイルを書き直すので、見逃したキーは、書き直しで気づかないうちに消える。設定ファイルも、定めていないキーを不正な設定として
拒んでいる（[mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う](unknown-config-keys-rejected-except-in-custom-definitions.md)）。
