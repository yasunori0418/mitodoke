---
id: "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
type: adr
name: "gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す"
description: "gap の情報の節と到達率は item にせず result.info に置き、節の該当は節ごとの契約名を持つ failed の item だけで表して result.info の配列には重ねない。"
section: json-output
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
supersedes:
  - "ADR-941d3900-029c-4806-bac8-79ae5e9df389"
  - "ADR-2a2d9fd1-b21d-4a6b-a070-c0fb909224cb"
  - "ADR-4de11190-40c0-442d-890b-ed92f3c786b9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:20:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:37+09:00"
---
# gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す

- ステータス: stable
- 日付: 2026-12-20
- 関連: [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](findings-as-failed-items-or-success-item-warnings-by-strength.md), [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), [quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](quality-infrastructure-exempt.md), [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。報告の指摘は success の item の警告で表し、働く強さは exit code で決める ADR の「決定」節のうち、情報の節と到達率の置き場所の決定と、写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える ADR の「決定」節のうち、報告の節の該当と情報の節の確かめ方の決定と、サブコマンドの --json は outturn のエンベロープにし、standalone まで適合させる ADR の「決定」節のうち、報告のサブコマンドの JSON のキーの置き場所の決定を書き直した

## 背景

`gap` と `fresh` は、節ごとに該当を出す。`gap` はほかに、理由を書いて欠けから外した文書などの一覧を出す情報の節と、
到達率を出す。outturn のエンベロープでは、主体ごとの結果に item の配列があり、ツール固有の値は `info` の下だけに
置く。`gap` と `fresh` が出すもののうち、どれを item にし、どれを `result.info` に置くかを決める必要がある。

## 決定

- `gap` の情報の節と到達率は、item にせず `result.info` に置く。どの一覧が情報の節に当たるかと、`result.info` の
  キーは、[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) が持つ
- `gap` と `fresh` の節の該当（exit code 1）は、節ごとに別の契約名の `kind` を持つ、`status` が `failed` の item で
  表す。同じ該当の一覧を `result.info` の配列に重ねて置かない

## 根拠

情報の節と到達率は、文書が契約に反したことを表す指摘ではないので、item にしない。

節の該当は、item にすれば 1 件ずつを id で指せる。同じ該当を item と `result.info` の配列の 2 か所に置くと、片方だけが
変わる誤りの余地ができる。

## 棄却した代替案

### 報告の節の該当を item で表し、同じ一覧を result.info の配列にも置く

写した契約テストの節の配列を、そのまま `result.info` の下で確かめられる案。同じ該当が 2 か所に出て、片方だけが変わる
誤りの余地ができる。
