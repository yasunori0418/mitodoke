---
id: "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
type: requirement
name: "new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す"
description: "new は ID を型の接頭辞と UUIDv4 で採番し、起票に成功したときに、書いた item の ID と書いたファイルのパスを id: と file: の 2 行で出す。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-11T10:25:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:47+09:00"
---
# new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す

## 仕様

- `new` は、新しい item の ID を `<型の prefix>-<UUIDv4>` の形で採番する。`adr` も同じ形で採番し、連番を使わない
- `--json` の無い実行では、起票に成功したときに、標準出力に `id: <ID>` と `file: <パス>` の 2 行を出す
- `id:` の値は、書いた item の frontmatter の `id` と同じ値にする。`file:` の値は、書いたファイルの `<置き場所>/<slug>.md` にする

## 出典

根拠の決定は次の ADR が持つ。

- [ADR も UUID で採番する](../adr/adr-numbered-by-uuid.md)
- [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](../adr/ids-written-only-in-frontmatter-links-in-body.md)
- [写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える](../adr/copied-contract-tests-as-acceptance-with-listed-reinterpretations.md)
