---
id: "ADR-3025eaf5-b673-4f6e-b730-d601620c43c7"
type: adr
name: "再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・upstream でない relation を拒む"
description: "再確認待ちを伝播させる独自の relation は propagating_relations に id を並べて宣言し、組み込みの relation、独自の定義に無い relation、direction が upstream でない relation を書いた設定を拒む。"
section: model-config
status: deprecated
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:32+09:00"
---
# 再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・upstream でない relation を拒む

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - トップレベルのキー `propagating_relations` に、再確認待ちを伝播させる独自の relation の `id` を並べる → [再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む](propagating-relations-listed-at-top-level-without-builtin-unknown-or-duplicate.md)
> - 組み込みの relation の名前、独自の定義に無い名前を書いた設定を拒む → [再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む](propagating-relations-listed-at-top-level-without-builtin-unknown-or-duplicate.md)
> - `direction` が `upstream` でない relation の名前を書いた設定を拒む → [伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](propagation-declared-only-on-upstream-custom-relations.md)
> - 同じ名前を 2 度書いた設定を拒む → [再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む](propagating-relations-listed-at-top-level-without-builtin-unknown-or-duplicate.md)

- ステータス: deprecated
- 日付: 2026-12-15
- 関連: [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), [伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](propagation-declared-only-on-upstream-custom-relations.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

再確認待ちは、設定で宣言した独自の relation も辿り、宣言は `direction` が `upstream` の relation に限ると決めている。宣言をどこに書くかは決まっていなかった。sara-core は独自の定義の中の知らないキーを捨てる。

## 決定

トップレベルのキー `propagating_relations` に、再確認待ちを伝播させる独自の relation の `id` を並べる。

- 組み込みの relation の名前、独自の定義に無い名前、`direction` が `upstream` でない relation の名前を書いた設定を拒む
- 同じ名前を 2 度書いた設定を拒む

## 根拠

mitodoke だけが読む宣言を sara-core が読むところの外に置けば、綴りを誤った宣言を mitodoke が見つけられる。

## 棄却した代替案

### `custom.relations` の定義の中に、mitodoke だけが読むキーを書く

sara-core が知らないキーを捨てるので、綴りを誤ると宣言が読まれないまま気づけない。
