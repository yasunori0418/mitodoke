---
id: "ADR-335c3889-7d10-4b73-87e8-2b8c71f18ffc"
type: adr
name: "見直しの候補を伝える独自の relation は propagating_relations に並べ、組み込み・未定義・重複の名前を拒む"
description: "見直しの候補を伝える独自の relation は、トップレベルのキー propagating_relations に id を並べて宣言し、組み込みの relation、独自の定義に無い relation、2 度書いた名前を書いた設定を拒む。"
section: model-config
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-77fe53e3-000c-4171-bbc5-f4a8387c7ef4"
references:
  - "ADR-a0a36ae1-d881-4e5d-b568-d33ec9c20ae7"
  - "ADR-658fde1c-aa67-4b47-9daf-449f77c56595"
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:49:44+09:00"
---
# 見直しの候補を伝える独自の relation は propagating_relations に並べ、組み込み・未定義・重複の名前を拒む

- ステータス: stable
- 日付: 2027-01-02
- 関連: [見直しの候補の判定は、設定で宣言した独自の relation も辿る](declared-custom-relations-propagate-review-candidates.md), [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md), [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。再確認待ちを伝播させる独自の relation はトップレベルの一覧に並べ、組み込み・未定義・重複の名前を拒む ADR を書き直した

## 背景

見直しの候補の判定は、設定で宣言した独自の relation も辿る。この宣言を設定のどこに、どのキーで書くかを決める必要がある。
独自の relation の定義は sara の model.yaml と同じ書き方で書き、sara-core は独自の定義の中の知らないキーを
捨てる。

## 決定

トップレベルのキー `propagating_relations` に、見直しの候補を伝える独自の relation の `id` を並べる。
次の設定は、不正な設定として拒む。

- 組み込みの relation の名前を書いた設定
- 独自の定義に無い名前を書いた設定
- 同じ名前を 2 度書いた設定

伝播の向きと、`direction` が `upstream` でない relation の扱いは、
[見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md) が決める。

## 根拠

mitodoke だけが読む宣言を sara-core が読むところの外に置けば、綴りを誤った宣言を mitodoke が見つけられる。

## 棄却した代替案

### `custom.relations` の定義の中に、mitodoke だけが読むキーを書く

sara-core が知らないキーを捨てるので、綴りを誤ると宣言が読まれないまま気づけない。

### キーを、見直しの候補を表す名前に改める

いまの `propagating_relations` を書いた設定が不正な設定になる。並べる relation の集合は、名前を改めても変わらない。
