---
id: "QA-2f1f2c9b-6150-4aa6-8f93-697da1147cbb"
type: quality
name: "規範は item の本文の仕様節に書き、文面の形は定めない"
description: "規範は item の本文の「## 仕様」節に置き、節の全体を規範として扱い、節を書く言語と文末の形は定めず、文面は検査しない"
status: stable
infrastructure_exempt: "規範を本文の仕様節に書いているかは、人が内容を読んで判断する。規範の文面は検査しないと定めている。"
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
specification: |
  A norm SHALL be written in the `## 仕様` section of the item body, and the whole section
  SHALL be treated as the norm. The language and the sentence endings of the section are not
  defined, and the wording of a norm is not inspected.
specification_ja: |
  規範は item の本文の「## 仕様」節に書かなければならず、節の全体を規範として扱わなければ
  ならない。節を書く言語と文末の形は定めず、規範の文面は検査しない。
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:30:32+09:00"
---
# 規範は item の本文の仕様節に書き、文面の形は定めない

## 仕様

規範は item の本文の「## 仕様」節に置き、frontmatter に規範文を持たない。

節の全体を規範として扱い、節の中の書き分けは定めない。

節を書く言語と文末の形は定めない。

規範の文面は検査しない。文章の書式を確かめたいときは、利用者が選ぶツールに任せる。

## 出典

根拠の決定は次の ADR が持つ。

- [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](../adr/norms-held-in-body-specification-section.md)
- [規範の文面は検査せず、文章の書式は利用者が選ぶツールに任せる](../adr/norm-wording-not-inspected-left-to-adopter-tools.md)
