---
id: "ADR-da15d310-2a19-44f4-af58-afcf91950380"
type: adr
name: "ADR の改訂は丸ごとの置き換えで表す"
description: "決定を変えた ADR は後継から supersedes を張って deprecated にし、部分改訂の関係と注記は持たない。改訂を伴わない参照は references で表し、全決定に後継が揃うまで deprecated にしない。"
section: authoring
status: deprecated
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-3ff9f355-a667-476e-b10d-087248cdbfcf"
  - "ADR-3e5b9994-a905-44d8-8256-2bd65b12b87e"
references:
  - "ADR-8d622d33-d655-4ed1-83df-f6b60b3874ef"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:57:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:24+09:00"
---
# ADR の改訂は丸ごとの置き換えで表す

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 決定を変えた ADR は、後継から `supersedes` を張って `deprecated` にする → 狭める・広げる変更と読み替えも改訂に数える決定に変えて [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md)
> - 部分改訂の関係（`revises` / `is_revised_by`）と改訂注記を持たない → [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md)
> - 改訂を伴わない参照は `references` で表し、`supersedes` と併用しない → [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md)
> - 全決定に後継が揃うまで `deprecated` にしない → [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md)
> - 細目を置く場所（quality の「改訂は丸ごとの置き換えで表す」節） → 改訂に当たらない付け替えの細目も同じ節に置く決定に変えて [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md)

- ステータス: deprecated
- 日付: 2026-11-29
- 関連: [ADR の失効は supersedes と 廃止 で表す](adr-supersedes-and-deprecated-status.md), [ADR は UUID だけで採番する](adr-uuid-only-numbering.md), [ADR は単独で覆せる決定ごとに 1 本にする](adr-one-overturnable-decision-each.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。ADR の失効は supersedes と 廃止 で表す ADR と、ADR は UUID だけで採番する ADR を書き直した

## 背景

ADR の決定を変える表し方には、節単位の部分改訂と、ADR の丸ごとの置き換えがある。部分改訂を積み重ねると、
古い ADR のどこがいまも有効かを、読者が改訂注記から組み立て直すことになる。

[ADR は単独で覆せる決定ごとに 1 本にする](adr-one-overturnable-decision-each.md) と決めたので、決定の変更は
ADR の丸ごとの置き換えになる。

## 決定

ADR の改訂は丸ごとの置き換えで表す。

- 決定を変えた ADR は、後継の ADR から `supersedes` を張り、ステータスを `deprecated` にする
- ADR は部分改訂の関係（`revises` / `is_revised_by`）と改訂注記を持たない
- 改訂を伴わない参照は `references` で表し、`supersedes` とは併用しない
- 古い ADR は、全決定に後継が揃うまで `deprecated` にしない

`deprecated` にできる条件、`supersedes` を張る時期、`deprecated` にした ADR に残すものの細目は、
[設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) の「改訂は丸ごとの置き換えで表す」節が持つ。

## 根拠

置き換えだけで改訂を表せば、有効な ADR は本文だけで読める。失効した ADR は冒頭のバナーで後継へ
誘導するので、どの決定がいまも有効かを注記から組み立て直す必要が無い。

`supersedes` を部分改訂に誤用する心配は、1 本に 1 決定の粒度で消える。決定の変更は必ず ADR 丸ごとの
失効になる。

全決定に後継が揃うまで `deprecated` にしないのは、有効な決定が「読まなくてよい」ADR の中に
取り残されるのを防ぐため。

## 棄却した代替案

### 部分改訂の関係（`revises`）を残す

部分改訂が残り、1 本に 1 決定の粒度の利点が消える。

### 1 決定の後継ができた時点で `deprecated` にする

残りの決定に後継が無いまま `deprecated` にすると、有効な決定が読まれない ADR に取り残される。
