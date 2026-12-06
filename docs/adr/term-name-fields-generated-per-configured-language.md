---
id: "ADR-3d1a66d2-7abd-4afb-a2d6-25510b52fd2d"
type: adr
name: "用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ"
description: "ubiquitous_term の別言語の名前は、設定で選んだ言語ごとに name_<言語> のフィールドを生成して持つ。"
section: model-config
status: stable
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
supersedes:
  - "ADR-a8d24a10-21fd-40bb-a684-8bdf625597ed"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:32:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:26:50+09:00"
---
# 用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ

- ステータス: stable
- 日付: 2026-12-06
- 関連: [specification は英語で必須にし、ほかの言語は設定で選ぶ](specification-english-required-other-languages-configured.md), GitHub Issue #181, GitHub Issue #4
- 起点: issue #181 の grilling（2026-12-06）で確定。specification は英語で必須にし、ほかの言語は設定で選ぶ ADR を、規範の置き場所の決定と用語の別言語の名前の決定に分けて書き直した

## 背景

`ubiquitous_term` は、英語の正名を `name` に持ち、日本語の正名を `name_ja` に持つ。二言語で書くかどうかは
プロジェクトの選択なので、別言語の名前のフィールドをどう一般化するかを決めなければならない。

前の ADR は、規範文の言語と用語の別言語の名前を 1 本で決めていた。規範文のフィールドを持たないことに
した（[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)）
ので、用語の名前の決定だけをこの ADR に写す。

## 決定

用語（`ubiquitous_term`）の別言語の名前は、設定で選んだ言語ごとに `name_<言語>` のフィールドを生成して
持つ。

## 根拠

二言語で書くかどうかはプロジェクトの選択なので、言語の一覧を設定に持たせ、フィールドを生成する。

## 棄却した代替案

### 英語の名前だけにする

二言語で書くかどうかをプロジェクトが選べなくなる。

### 別言語の名前のフィールドを 1 つの言語に固定する

その言語を使わない製品が別言語の正名を持てなくなる。

### 別言語の名前を `avoid` か本文に書く

`avoid` は避ける綴りの置き場所で、正名を置くと意味が逆になる。本文に書くと、一覧の生成が名前を
機械的に読めなくなる。

### 利用者が独自のフィールドとして宣言する

フィールドの名前が製品ごとに割れ、一覧の生成がどのフィールドを別言語の名前として読むかを決められなくなる。
