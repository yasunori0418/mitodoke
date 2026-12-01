---
id: "ADR-316f961f-4705-475d-aac1-dd3b4cddc49f"
type: adr
name: "用語を 1 語 1 ファイルの ubiquitous_term の item で管理する"
description: "用語は 1 語 1 ファイルの ubiquitous_term の item で、正名と避ける綴りをフィールドに持ち、型は relation を持たない根にし、語の一覧は生成した index.md が持つ。"
section: graph-model
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ ADR を書き直した"
justifies:
  - "QA-4a623664-650d-4a08-800f-691f4ea6ff91"
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-00554aea-e9c1-445a-bdf2-d64f6508fb0b"
references:
  - "ADR-a8d24a10-21fd-40bb-a684-8bdf625597ed"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:43:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:14:19+09:00"
---
# 用語を 1 語 1 ファイルの ubiquitous_term の item で管理する

- ステータス: stable
- 日付: 2026-11-30
- 関連: [用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ](ubiquitous-terms-listed-by-generated-index.md), [specification は英語で必須にし、ほかの言語は設定で選ぶ](specification-english-required-other-languages-configured.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ ADR を書き直した

## 背景

用語の正名・避ける綴り・定義を複数のファイルに重ねて持つと、同期は手作業になり、語の数も定義の中身も
食い違っていく。語を 1 つ足すだけで、いくつものファイルを直すことになる。

英語以外の言語の欄は、[specification は英語で必須にし、ほかの言語は設定で選ぶ](specification-english-required-other-languages-configured.md) が
設定で選ぶと決めている。

## 決定

用語は `ubiquitous_term` 型の item（置き場所 `docs/ubiquitous-language/`）で、1 語を 1 ファイルとして管理する。

- 英語の正名は組み込みの `name` に置く。英語以外の正名は、設定で選んだ言語の `name_<言語>` に置く
  （日本語なら `name_ja`）。英語のまま使う語では省く。避ける綴りは `avoid` のリストに置く
- `avoid` に入れるのは綴りだけにする。避ける理由や言い換えの説明と、語の定義は本文の節に書く
- 型は relation を 1 本も持たない根にする。ほかのどの型の item ともつながず、adr の `justifies` の
  張り先にも加えない
- 語の一覧は `docs/ubiquitous-language/index.md` に生成する

## 根拠

1 語 1 ファイルなら、語を足すのも直すのも 1 ファイルで済む。正名をフィールドに置くと JSON の出力から
機械的に取り出せるので、一覧の生成や綴りの検出に使える。`avoid` を綴りだけに限るのも同じ理由で、
説明が入ると、文中の綴りと比べる用途に使えなくなる。

relation を持たせないのは、この型を適用先の製品のどの item にも依存させないためである。

語の一覧を生成すれば、語を足しても一覧を手で直さずに済み、item と一覧が食い違わない。

## 棄却した代替案

### 正名と定義を複数のファイルに重ねて持ち、同期を契約テストで守る

ずれは検出できるが、語を足す手間は減らない。定義を何か所にも書く構造そのものが残る。

### 用語の item から ADR や要件・設計の item へ relation を張る

語の由来は追えるようになるが、型が製品固有の item に依存する。

### 手書きの一覧を残し、生成した index.md と併存させる

同じ一覧を 2 か所に持つことになり、語を足すたびに手書きの一覧も直す必要が残る。
