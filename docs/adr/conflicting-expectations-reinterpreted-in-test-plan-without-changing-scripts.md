---
id: "ADR-c95b7103-2e02-4c7d-a771-8f9b5eb39027"
type: adr
name: "要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える"
description: "写した契約テストの期待のうち要件と食い違うものは、開発用の script と契約テストを変えずに、テスト計画に 1 件ずつ挙げて読み替える。"
section: risk-test-defect
status: deprecated
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
supersedes:
  - "ADR-2a2d9fd1-b21d-4a6b-a070-c0fb909224cb"
references:
  - "ADR-36a75f02-d577-4831-910f-8cf60eb34f68"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:40+09:00"
---
# 要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 食い違う期待をテスト計画に 1 件ずつ名指しして読み替え、一覧に無い期待は写した fixture と同じまま残し、一覧はテスト計画が持つ → [要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す](conflicting-expectations-reinterpreted-with-scripts-changed-only-by-decision.md)
> - 開発用の script と契約テストを、要件に合わせて直さない → 直すと別の ADR で決めたものだけを直す決定に変えて [要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す](conflicting-expectations-reinterpreted-with-scripts-changed-only-by-decision.md)
> - 読み替えで変えるのは、期待の値か、fixture か、テストの流し方だけにする → [要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す](conflicting-expectations-reinterpreted-with-scripts-changed-only-by-decision.md)

- ステータス: deprecated
- 日付: 2026-12-20
- 関連: [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md), [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md), [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md), [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える ADR の「決定」節のうち、要件と食い違う期待の読み替えの決定を書き直した

## 背景

写した契約テストは CLI の受け入れテストにし、写した fixture と同じ期待で確かめる。写した期待には、要件と食い違う
ものがある。たとえば、`--base` が無い実行では更新漏れのキーを持たないという期待は、検査しなかったことを
`generated_update_check_skipped` で記録する決定と食い違う。同じ slug の 2 回目の起票の exit code、環境変数の名前、
設定ファイルの探し方などの期待も、要件と食い違う。

## 決定

- 写した期待のうち要件と食い違うものは、テスト計画に 1 件ずつ名指しして読み替える。引き継ぐ期待のうち
  一覧に無いものは、写した fixture と同じまま残す。一覧は [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md) が持つ
- 開発用の script と契約テストは、要件に合わせて直さない
- 読み替えで変えるのは、期待の値か、fixture か、テストの流し方だけにする

## 根拠

要件と食い違う期待を 1 件ずつ名指しして読み替えれば、写した期待を受け入れテストに使う原則を保ったまま、要件が
求める挙動を確かめられる。どの期待を読み替えたかが一覧から読める。拒否や exit code を確かめる期待は、期待の値か、
fixture か、テストの流し方が変わっても、確かめる価値が残る。

開発用の script は、CLI が置き換えるまでの道具である。要件に合わせて直すと、手元の使い勝手が変わり、script を
呼ぶスキルと CI にも及ぶ。

## 棄却した代替案

### 開発用の script と契約テストを、要件に合わせて直す

script と契約テストの期待を変える案。script は CLI が置き換えるまでの道具で、直すと手元の使い勝手が変わり、
script を呼ぶスキルと CI にも及ぶ。

### 要件と食い違う期待を引き継がない

食い違う期待を、読み替えずに受け入れテストから外す案。拒否や exit code を確かめる期待そのものは引き継ぐ価値が
あり、読み替えで変わるのは、期待の値か、fixture か、テストの流し方だけである。
