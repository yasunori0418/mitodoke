---
id: "ADR-a5d227fb-d2fe-4c39-9386-3b862c4c2614"
type: adr
name: "ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す"
description: "決定を変えた ADR は、狭める・広げる変更と読み替えも含めて後継から supersedes を張って deprecated にし、部分改訂の関係と注記は持たない。改訂を伴わない参照は references で表し、全決定に後継が揃うまで deprecated にしない。既存の有効な ADR への supersedes の追加と、後継へのリンクと references の張り替えは改訂に当たらない。"
section: authoring
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-da15d310-2a19-44f4-af58-afcf91950380"
references:
  - "ADR-8d622d33-d655-4ed1-83df-f6b60b3874ef"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:02:00+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:06+09:00"
---
# ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す

- ステータス: stable
- 日付: 2026-12-20
- 関連: [ADR は単独で覆せる決定ごとに 1 本にする](adr-one-overturnable-decision-each.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。ADR の改訂は丸ごとの置き換えで表す ADR を書き直した

## 背景

ADR の決定を変える表し方には、節単位の部分改訂と、ADR の丸ごとの置き換えがある。部分改訂を積み重ねると、
古い ADR のどこがいまも有効かを、読者が改訂注記から組み立て直すことになる。
[ADR は単独で覆せる決定ごとに 1 本にする](adr-one-overturnable-decision-each.md) と決めたので、決定の変更は
ADR の丸ごとの置き換えになる。

決定を狭める・広げる、あるいは読み替える ADR が `supersedes` を張らずに起こされると、前の ADR は有効なまま、
変わる前の範囲を述べ続ける。また、置き換える ADR の決定を既に持つ有効な ADR があるとき、その ADR まで
書き直すのか、古い ADR を指していた文書をどう扱うのかも決めておく必要がある。

## 決定

ADR の改訂は丸ごとの置き換えで表す。

- 決定を変えた ADR は、後継の ADR から `supersedes` を張り、ステータスを `deprecated` にする
- 決定を狭める・広げる変更と、前の決定を「…と読む」と読み替える記述も、決定を変える改訂に数える
- ADR は部分改訂の関係（`revises` / `is_revised_by`）と改訂注記を持たない
- 改訂を伴わない参照は `references` で表し、`supersedes` とは併用しない
- 古い ADR は、全決定に後継が揃うまで `deprecated` にしない
- 次の 2 つは改訂に当たらない
  - 古い ADR の決定の全部か一部を既に持つ有効な ADR に `supersedes` を加え、`references` から古い ADR を外すこと
  - `deprecated` にした ADR を指す有効な文書のリンクと `references` を、後継へ張り替えること

`deprecated` にできる条件、`supersedes` を張る時期、`deprecated` にした ADR に残すもの、改訂に当たらない付け替えの細目は、
[設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) の「改訂は丸ごとの置き換えで表す」節が持つ。

## 根拠

置き換えだけで改訂を表せば、有効な ADR は本文だけで読める。失効した ADR は冒頭のバナーで後継へ
誘導するので、どの決定がいまも有効かを注記から組み立て直す必要が無い。狭める・広げる変更と読み替えを
改訂に数えなければ、古い ADR の文がそのまま有効に読めてしまい、この利点が失われる。

`supersedes` を部分改訂に誤用する心配は、1 本に 1 決定の粒度で消える。決定の変更は必ず ADR 丸ごとの
失効になる。

全決定に後継が揃うまで `deprecated` にしないのは、有効な決定が「読まなくてよい」ADR の中に
取り残されるのを防ぐため。

`supersedes` を加えても、加えた ADR の決定は 1 つも変わらず、後継を frontmatter から機械的に辿れるようになる。
リンクの張り替えも、張り替えた文書の決定を変えない。

## 棄却した代替案

### 部分改訂の関係（`revises`）を残す

部分改訂が残り、1 本に 1 決定の粒度の利点が消える。

### 1 決定の後継ができた時点で `deprecated` にする

残りの決定に後継が無いまま `deprecated` にすると、有効な決定が読まれない ADR に取り残される。

### 決定をすべて含む既存の ADR も書き直して後継にする

決定を変えない ADR まで書き直すことになり、人が確認し直す本数だけが増える。

### 決定の一部だけを持つ既存の ADR には `supersedes` を張らず、後継の一覧にだけ書く

どの ADR が後継かを frontmatter から機械的に辿れない。

### `deprecated` にした ADR を指すリンクを張り替えない

有効な文書が失効した決定を指したまま残ると、読み手がリンクの先の古い決定をいまの決定として読む恐れがある。
冒頭の後継の一覧から辿れるとしても、読み手に 1 回余分に辿らせることになる。
