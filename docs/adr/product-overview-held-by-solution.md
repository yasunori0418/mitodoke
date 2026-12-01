---
id: "ADR-e44e2e52-ebb0-47db-be9f-ad2d8523b1c6"
type: adr
name: "製品の全体像は別の概要文書に置かず solution が持つ"
description: "製品の課題・解決策の核心・作らないものといった、item の規範から導けない全体像の散文は solution の item が持ち、それを書き写した手書きの概要文書を別に置かない。"
section: doc-layout
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。手書きの概要は各ディレクトリの README.md に置く ADR を書き直した"
justifies:
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
supersedes:
  - "ADR-2c5c87e3-f502-4b26-aca3-7617053281fb"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:57:57+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:12:06+09:00"
---
# 製品の全体像は別の概要文書に置かず solution が持つ

- ステータス: stable
- 日付: 2026-11-29
- 関連: [手書きの概要は各ディレクトリの README.md に置く](overview-prose-in-directory-readme.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。手書きの概要は各ディレクトリの README.md に置く ADR を書き直した

## 背景

製品の全体像を書いた概要の文書（コンセプト文書）と `solution` の item が、同じ主張を二重に持っていた。
概要の文書だけが持つ主張を `solution`・`use_case`・規範・`docs/model.md` へ移したうえで、概要の文書を
削除した。

置き換える ADR は、item から導けない概要の散文をディレクトリの README.md に置くと決めていた。しかし、
このリポジトリは README.md をディレクトリに置いていない。全体像の散文をどこが持つかを決め直す必要があった。

## 決定

製品が何であるか、どの課題を解き、何を作らないかという全体像の散文は、`solution` の item が持つ。
その散文を書き写した概要の文書を、item と別に手で書いて置かない。

## 根拠

`solution` は[確認の問い](../ubiquitous-language/review-question.md)と `stale_after`（90 日）で、人が定期的に
確かめる。全体像を `solution` に置けば、作らないと決めたものも確認の問いの対象に入る。

別の文書に同じ散文を置くと二重管理になり、改訂で片方だけが古くなる。規範の所在をグラフに一本化する
[規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ](../quality/normative-items-placement-and-authoring.md) と同じ向きである。

## 棄却した代替案

### 概要の文書を残し、solution と並べて保つ

同じ主張を 2 か所で持つ二重管理になり、改訂で片方だけが古くなる。

### 概要の散文をディレクトリの README.md に置く

README.md の文章は確認の問いと期限（`stale_after`）の外にあり、古くなっても機械が見つけない。
