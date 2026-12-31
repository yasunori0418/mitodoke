---
id: "ADR-20c65e6c-1cd5-47d5-a955-2a977d9b95ee"
type: adr
name: "fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える"
description: "fresh は、有効な item が判定に使う generated.at・verified[].at・stale_after を時刻として読めないとき、generated が無いとき、verified がリストでないときに、処理を始めずに exit code 2 で終わる。"
section: inspection
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:45+09:00"
---
# fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える

- ステータス: stable
- 日付: 2026-12-09
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`fresh` は、`generated.at`・`verified[].at`・`stale_after` の時刻で、人の確認の無い item、期限切れ、間隔の
超過を判定する。`check` は、これらのキーの形の誤りを構造の契約の違反として報告する。`fresh` がこれらを
読めないときの扱いを定める文は無く、「item を読めない」に入るかも文から決まらなかった。

写した契約テストは、`generated` が無い item、時刻として読めない `generated.at`、リストでない `verified`、
時刻として読めない `verified[].at`、時刻として読めない `stale_after` のどれかがあると、`fresh` が一覧を出さずに
exit code 2 で終わることを確かめている。

## 決定

`fresh` は、有効な item が判定に使う `generated.at`・`verified[].at`・`stale_after` を時刻として読めないとき、
`generated` が無いとき、`verified` がリストでないときに、処理を始めずに exit code 2 で終わる。`check` は同じ
入力を構造の契約の違反として報告する。

`deprecated` の item の時刻を読めないときは止めない。

## 根拠

判定に使う値を読めない item を数えずに続けると、その item は再確認待ちや期限切れから黙って消える。
`fresh` だけを見た人は、欠けた結果を該当なしと読む。

対象を有効な item に限るのは、`fresh` がすべての節で有効な item だけを数えるからである。`deprecated` の
item の誤りは `check` が報告する。同じ入力で `check` が 1、`fresh` が 2 で終わるのは、対の JSON を
読めないときと同じ形である。

## 棄却した代替案

### `gap`・`fresh`・`verify` を止める範囲を、OKF のキーの形と値と、OKF に重ねる制約の違反まで広げる

`gap` は時刻を読まないので、関わりの無い item の時刻の誤りで `gap` が止まる。

### 読めない item を判定から外して続け、違反の報告は `check` に任せる

読めない item が再確認待ちや期限切れから黙って消え、`fresh` だけを見た人が該当なしと読む。
