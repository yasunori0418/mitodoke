---
id: "TC-5edde429-3676-482f-8c8a-e2880ca0a4e5"
type: test_condition
name: "new は型の接頭辞と UUIDv4 の ID を採番し、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す"
description: "new は型の接頭辞と UUIDv4 の ID を採番し、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:43:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:45+09:00"
---

# new は型の接頭辞と UUIDv4 の ID を採番し、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す

## 検証のテーマ

`new` が新しい item の ID を型の prefix と UUIDv4 の組で採番し、`adr` でも連番を使わないことを確かめる。
`--json` の無い実行で起票に成功したときに、標準出力に `id:` と `file:` の 2 行だけを出し、`id:` の値が書いた
item の frontmatter の `id` と同じで、`file:` の値が書いたファイルのパスであることも確かめる。規則は
[new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../../requirements/new-prints-id-and-file.md) が定める。

拾う失敗の向きは、[new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る](../../risks/new-writes-wrong-item-or-output-lines.md) のうち、ID の形を誤る向き、`id:` と `file:` の行を出さないか 2 行のほかの行を出す向き、
`id:` と `file:` の値が書いた item と食い違う向きである。

## テスト設計

ID の採番と 2 行の出力は型によって分かれうるので、型を因子にして equivalence_partitioning を選んだ。要件が
`adr` も同じ形で採番すると名指すので、`adr` とほかの型を別のクラスにした。どちらも起票を受け付ける入力なので、
有効のクラスにした。
