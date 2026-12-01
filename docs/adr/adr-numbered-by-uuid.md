---
id: "ADR-27fcf759-b6a9-4990-b9af-11e48a40f31d"
type: adr
name: "ADR も UUID で採番する"
description: "ADR も他の item と同じく UUID で採番し、連番を使わない。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。ADR は UUID だけで採番する ADR を書き直した"
justifies:
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-3e5b9994-a905-44d8-8256-2bd65b12b87e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:57:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:14+09:00"
---
# ADR も UUID で採番する

- ステータス: stable
- 日付: 2026-11-29
- 関連: [ADR は UUID だけで採番する](adr-uuid-only-numbering.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。ADR は UUID だけで採番する ADR を書き直した

## 背景

item の ID は UUID で採番する。ADR を連番で採番すると、複数の作業が並行して ADR を起こしたときに
同じ番号を取り合い、マージ後に採り直しが要る。

## 決定

ADR も他の item と同じく UUID で採番し、連番を使わない。

## 根拠

UUID なら、並列の作業で ADR を起こしても同じ ID を取り合わない。マージ後の振り直しと参照の書き換えが
構造的に起きない。

## 棄却した代替案

### ADR だけ連番を続け、衝突はマージ後の検査で検出する

並列の作業が増えると、衝突のたびに振り直しが起きる。採番の時点で衝突しない方式を選ぶ。
