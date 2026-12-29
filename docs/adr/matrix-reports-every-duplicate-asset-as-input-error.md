---
id: "ADR-aa09647c-3eb1-4f41-b30e-9d23f5f39ed6"
type: adr
name: "matrix はテスト資産の重複のすべてを、資産 1 つにつき E_INPUT の誤り 1 つで出す"
description: "テスト資産が重複しているとき、matrix は重複した資産 1 つを共通コード E_INPUT の誤り 1 つにし、資産識別子の順にすべて並べる。診断の文は資産識別子とすべての出どころを名指す。"
section: commands
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-f8925b11-6e08-4781-917d-b2c04ea41381"
  - "ADR-5179a0ee-8c54-45b8-b8eb-75aec3274697"
  - "ADR-aa6ae15d-f73d-4396-8bcf-3b2ce561aa11"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:16:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:00+09:00"
---
# matrix はテスト資産の重複のすべてを、資産 1 つにつき E_INPUT の誤り 1 つで出す

- ステータス: stable
- 日付: 2026-12-29
- 関連: [matrix はテスト資産の重複を、入力の誤りとして exit 2 で終える](matrix-duplicate-test-assets-exit-as-input-error.md), [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md), [テスト資産の一覧の誤りは、すべての出どころを読んで出どころと行番号を名指し、すべて報告する](all-test-asset-inventory-errors-reported-with-source-and-line.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

テスト資産が重複しているとき、`matrix` は入力の誤りとして exit code 2 で終えると決めている。重複した資産は 1 回の実行でいくつも
見つかりうるが、いくつを出すか、どの共通コードにするか、診断の文が何を名指すかは決まっていなかった。

## 決定

`matrix` は、重複した資産 1 つを共通コード `E_INPUT` の誤り 1 つにし、資産識別子の順にすべて並べる。診断の文は、資産識別子と、
その資産が出たすべての出どころを名指す。

## 根拠

重複した一覧は `matrix` に渡した入力で、「ツールに渡した入力が規則に反する」という `E_INPUT` の意味に当たる。すべて並べれば、1 回で
直せる。一覧の誤りと読み飛ばしたファイルをすべて並べるのと、出し方が揃う。

## 棄却した代替案

### 最初の 1 つだけを出す

直すたびに実行し直しになる。一覧の誤りと読み飛ばしはすべて並べると決めているのに、同じ入力の誤りで出し方が割れる。

### 共通コードを `E_PRECONDITION` にする

`E_PRECONDITION` は、自分の規則で拒んだ起票・記録・初期化に限ると決めている。
