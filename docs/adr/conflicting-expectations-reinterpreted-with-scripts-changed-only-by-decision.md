---
id: "ADR-7fb15e50-17e9-4532-b017-46d85109d1ee"
type: adr
name: "要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す"
description: "写した契約テストの期待のうち要件と食い違うものはテスト計画に 1 件ずつ挙げて読み替え、開発用の script と契約テストは、mitodoke 自身の文書の運用のために直すと別の ADR で決めたものだけを直す。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
supersedes:
  - "ADR-c95b7103-2e02-4c7d-a771-8f9b5eb39027"
references:
  - "ADR-d09e6ea3-f279-4b57-9c05-26041a584c4d"
  - "ADR-08cb2042-fac3-4f07-a767-b86971a28d09"
  - "ADR-b1510e74-d7c1-4784-b115-26136fb1e6bd"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:50:37+09:00"
---
# 要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す

- ステータス: stable
- 日付: 2027-01-02
- 関連: [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md), [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md), [mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける](own-scripts-split-stale-from-review-candidates.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える ADR を書き直した

## 背景

写した契約テストは CLI の受け入れテストにし、写した fixture と同じ期待で確かめる。写した期待には、要件と食い違う
ものがある。同じ slug の 2 回目の起票の exit code、環境変数の名前、設定ファイルの探し方などである。

一方で、開発用の script は、CLI が置き換えるまで mitodoke 自身の文書の運用を支える。製品の決定が変わったとき、script にも
同じ決定を及ぼしたい場合がある。

## 決定

- 写した期待のうち要件と食い違うものは、テスト計画に 1 件ずつ名指しして読み替える。引き継ぐ期待のうち一覧に無いものは、写した fixture と同じまま残す。一覧は [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md) が持つ
- 開発用の script と契約テストは、要件に合わせるためだけには直さない。mitodoke 自身の文書の運用のために直すと別の ADR で決めたものだけを直す
- 読み替えで変えるのは、期待の値か、fixture か、テストの流し方だけにする

## 根拠

要件と食い違う期待を 1 件ずつ名指しして読み替えれば、写した期待を受け入れテストに使う原則を保ったまま、要件が
求める挙動を確かめられる。どの期待を読み替えたかが一覧から読める。拒否や exit code を確かめる期待は、期待の値か、
fixture か、テストの流し方が変わっても、確かめる価値が残る。

開発用の script は、CLI が置き換えるまでの道具である。要件に合わせていつも直すと、手元の使い勝手が変わり、script を
呼ぶスキルと CI にも及ぶ。直すものを ADR で決めたものに限れば、自身の文書の運用に要る変更だけを script に入れられる
（例: [mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける](own-scripts-split-stale-from-review-candidates.md)）。

## 棄却した代替案

### 開発用の script と契約テストを、いっさい直さない

製品の決定が変わっても、script を CLI に置き換えるまで、mitodoke 自身の文書の運用は変わらない。再確認待ちの判定の決定では、
人が確認する件数が置き換えまで減らない。
