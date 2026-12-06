---
id: "ADR-5b65ce76-e678-4f9c-9442-8921cea87dd8"
type: adr
name: "規範の文面は検査せず、文章の書式は利用者が選ぶツールに任せる"
description: "規範の文面は検査せず、文章の書式を確かめたいときは利用者が選ぶツールに任せる。「## 仕様」節の文末の形と、強度と助動詞の対応は定めない。"
section: authoring
status: stable
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
justifies:
  - "QA-2f1f2c9b-6150-4aa6-8f93-697da1147cbb"
supersedes:
  - "ADR-5cddbc1a-b9bc-46ae-8272-c567153643f9"
references:
  - "ADR-66929fa6-592d-4abd-8fcb-d46cad085c59"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:32:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:26:29+09:00"
---
# 規範の文面は検査せず、文章の書式は利用者が選ぶツールに任せる

- ステータス: stable
- 日付: 2026-12-06
- 関連: [specification の必須の強度を SHALL 系の綴りに固定する](specification-shall-family-fixed.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), GitHub Issue #181
- 起点: issue #181 の grilling（2026-12-06）で確定。specification の必須の強度を SHALL 系の綴りに固定する ADR を書き直した

## 背景

規範は item の本文の「## 仕様」節に置き、frontmatter に規範文のフィールドを持たないことにした
（[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)）。
sara の RFC2119 のキーワードの検査は `specification` のフィールドだけを見るので、検査の対象だった
フィールドが無くなる。

前の ADR は、`specification` の綴りと、`specification_ja` の文末の規範助動詞と、強度と助動詞の対応を固定し、
レビューで守るとしていた。検査が要るときは散文の linter に置き、自前のスクリプトは書かないとしていた。

## 決定

規範の文面は検査しない。文章の書式を確かめたいときは、利用者が選ぶツールに任せる。

「## 仕様」節の文末の形は定めない。強度と助動詞の対応も定めず、文末の形の約束をレビューで守るものとしても
残さない。

## 根拠

検査しない約束は、守られているかを誰も確かめない。

本文の節に RFC2119 のキーワードの検査を掛けるには、Markdown を解析する検査を自前で持つことになる。
書式の好みは製品ごとに違うので、規則を製品が抱えずに、利用者が選ぶツールに任せる。

## 棄却した代替案

### 「規範の文は規範助動詞で終える」という約束だけを、レビューで守るものとして残す

検査しない約束は、守られているかを誰も確かめない。

### RFC2119 のキーワードの検査を残す

検査の対象だったフィールドが無くなる。本文の節に同じ検査を掛けるには、Markdown を解析する検査を
自前で持つことになる。

### 文章の lint のツールを同梱するか、CLI から呼ぶ

適用先の製品に、そのツールの実行環境を求めることになる。

### 文面の検査を自前で実装する

書式の好みは製品ごとに違い、規則を製品が抱えると利用者が選べなくなる。
