---
id: "QA-0c13507d-a425-49ac-b98b-eca5185dfb40"
type: quality
name: "バージョンは一次情報 1 か所から導き、タグとリリースノートは自動で作る"
description: "mitodoke のバージョンは一次情報 1 か所から導き、タグとリリースノートは自動で作ると定める。"
specification: "The version of mitodoke SHALL be derived from a single primary source, and tags and release notes SHALL be created automatically."
specification_ja: "バージョンは一次情報 1 か所から導かなければならず、タグとリリースノートは自動で作らなければならない。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-25T00:36:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:09:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:50:02+09:00"
---
# バージョンは一次情報 1 か所から導き、タグとリリースノートは自動で作る

## 仕様

mitodoke のバージョンは一次情報 1 か所から導く。タグとリリースノートは自動で作る。

## 出典

根拠の決定は次の ADR が持つ。

- [バージョンは一次情報 1 か所から導き、タグとリリースノートは自動で作る](../adr/single-version-source-and-automated-release.md)
