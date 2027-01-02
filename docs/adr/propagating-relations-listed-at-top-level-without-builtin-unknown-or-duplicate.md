---
id: "ADR-77fe53e3-000c-4171-bbc5-f4a8387c7ef4"
type: adr
name: "再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む"
description: "再確認待ちを伝播させる独自の relation は propagating_relations に id を並べて宣言し、組み込みの relation、独自の定義に無い relation、2 度書いた名前を書いた設定を拒む。"
section: model-config
status: deprecated
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-3025eaf5-b673-4f6e-b730-d601620c43c7"
references:
  - "ADR-c715e4e8-b7d5-4729-aa09-ad44bb7214fa"
  - "ADR-d6590926-803d-4f7b-955e-2d114ca68fb1"
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:26+09:00"
---
# 再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 再確認待ちを伝播させる独自の relation を `propagating_relations` に並べる → 見直しの候補を伝える独自の relation を並べる決定に変えて [見直しの候補を伝える独自の relation は propagating_relations に並べ、組み込み・未定義・重複の名前を拒む](review-candidate-relations-listed-under-propagating-relations-key.md)
> - 組み込み・未定義・重複の名前を書いた設定を拒む → [見直しの候補を伝える独自の relation は propagating_relations に並べ、組み込み・未定義・重複の名前を拒む](review-candidate-relations-listed-under-propagating-relations-key.md)
> - 伝播の向きと、`upstream` でない relation の扱いの置き場所 → [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md)

- ステータス: deprecated
- 日付: 2026-12-20
- 関連: [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), [伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](propagation-declared-only-on-upstream-custom-relations.md), [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・upstream でない relation を拒む ADR を書き直した

## 背景

再確認待ちは、設定で宣言した独自の relation も辿る。この宣言を設定のどこに書くかを決める必要がある。
独自の relation の定義は sara の model.yaml と同じ書き方で書き、sara-core は独自の定義の中の知らないキーを
捨てる。

## 決定

トップレベルのキー `propagating_relations` に、再確認待ちを伝播させる独自の relation の `id` を並べる。
次の設定は、不正な設定として拒む。

- 組み込みの relation の名前を書いた設定
- 独自の定義に無い名前を書いた設定
- 同じ名前を 2 度書いた設定

伝播の向きと、`direction` が `upstream` でない relation の扱いは、
[伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](propagation-declared-only-on-upstream-custom-relations.md) が決める。

## 根拠

mitodoke だけが読む宣言を sara-core が読むところの外に置けば、綴りを誤った宣言を mitodoke が見つけられる。

## 棄却した代替案

### `custom.relations` の定義の中に、mitodoke だけが読むキーを書く

sara-core が知らないキーを捨てるので、綴りを誤ると宣言が読まれないまま気づけない。
