---
id: "ADR-5cff651d-e448-41c8-b5a0-87b800f950fb"
type: adr
name: "受け入れテストは、単体の報告のサブコマンドの exit code 1 を確かめ、check の強さの設定とは別に扱う"
description: "単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、check が強さの設定に従って失敗か報告かを決めることを別に扱い、受け入れテストは前者を確かめる。"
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
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:43:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:27+09:00"
---
# 受け入れテストは、単体の報告のサブコマンドの exit code 1 を確かめ、check の強さの設定とは別に扱う

- ステータス: stable
- 日付: 2026-12-20
- 関連: [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md), [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](finding-strength-decided-by-nonzero-exit-code.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える ADR の「決定」節のうち、単体の報告のサブコマンドの exit code と check の強さの扱いの決定を書き直した

## 背景

写した報告の script（`sara-gap` と `sara-fresh`）は、該当があれば exit code 1 で終わり、写した契約テストはそれを
確かめる。CLI では、単体の `gap` と `fresh` のほかに、強さの設定を持つ `check` も同じ契約の指摘を出す。写した
期待を、どのサブコマンドの exit code に当てるかを決める必要がある。

## 決定

単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、`check` が強さの設定に従って失敗か報告かを決める
ことは別に扱う。写した契約テストを使う受け入れテストは、前者を確かめる。

## 根拠

単体の `gap` と `fresh` では、該当した組はすべて失敗で、該当した組があれば exit code 1 で終わる。写した script の
期待と同じ意味なので、写した期待をそのまま当てられる。

`check` は強さの設定に従い、報告の指摘だけなら exit code 0 で終わる。同じ該当でも設定によって exit code が変わる
ので、該当があれば 1 という写した期待は、`check` の結果には当てはまらない。

## 棄却した代替案

元の ADR に、この決定と比べた別案は無い。
