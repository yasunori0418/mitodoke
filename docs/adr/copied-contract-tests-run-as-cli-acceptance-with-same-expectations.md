---
id: "ADR-d09e6ea3-f279-4b57-9c05-26041a584c4d"
type: adr
name: "写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる"
description: "写した契約テストを CLI の受け入れテストにし、CLI のサブコマンドを写した fixture と同じ期待で確かめる。どの種類の期待を引き継ぐかは、期待の種類ごとの表で決める。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
supersedes:
  - "ADR-2a2d9fd1-b21d-4a6b-a070-c0fb909224cb"
references:
  - "ADR-08cb2042-fac3-4f07-a767-b86971a28d09"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:41+09:00"
---
# 写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる

- ステータス: stable
- 日付: 2026-12-20
- 関連: [要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す](conflicting-expectations-reinterpreted-with-scripts-changed-only-by-decision.md), [受け入れテストは、単体の報告のサブコマンドの exit code 1 を確かめ、check の強さの設定とは別に扱う](acceptance-tests-check-standalone-report-exit-apart-from-check-strength.md), [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える ADR の「決定」節のうち、写した契約テストを受け入れテストにする決定を書き直した

## 背景

mitodoke のリポジトリには、文書を管理する shell script と、その契約テストの写しがある。契約テストは、結果を
`ok   - <説明>` か `FAIL - <説明>` の行で出し、失敗の有無を exit code にする。CLI は、写した script が担う
起票と報告を置き換える。置き換えのあとも同じ判定になることを、何で確かめるかを決める必要がある。

## 決定

写した契約テストを CLI の受け入れテストにする。CLI のサブコマンドを、写した fixture と同じ期待で確かめる。

どの種類の期待を引き継ぐかは、[写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md)
の表が持つ。exit code の意味は、[exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)
が決める共通の規則に従う。

## 根拠

script と CLI を同じテストで確かめておけば、写した script を CLI に置き換えるときに、同じ入力で同じ判定になると
示せる。

## 棄却した代替案

### 受け入れテストにしない

CLI のテストは Rust で新しく書き、写した契約テストは script を置き換えるときに捨てる案。置き換えたあとに、
script と CLI の判定が一致しているかを確かめる手段が無い。
