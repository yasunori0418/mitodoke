---
id: "TP-2d0beccd-8660-4804-8637-4c4e83736efe"
type: test_plan
name: "outturn への適合は受け入れテストで --json の出力のサンプルを schema に照らして確かめる"
description: "outturn への適合を受け入れテストの範囲に入れ、mitodoke の --json の出力のサンプルを outturn の flake の lib.mkSchemaCheck で確かめ、item の id の導出は確かめない。"
specification: |
  The test process SHALL include conformance to outturn in the scope of the acceptance tests. The
  acceptance tests SHALL check samples of the --json output of mitodoke against the schema with
  lib.mkSchemaCheck of the outturn flake, which checks both the schema and the lint. The test
  process SHALL NOT check the derivation of item ids in mitodoke, which the tests of the outturn
  crate check. The acceptance tests SHALL check the recording in `info` that the standalone
  requirement asks for.
specification_ja: |
  テストプロセスは outturn への適合を受け入れテストの範囲に入れなければならない。受け入れテストは
  mitodoke の --json の出力のサンプルを、schema とリントの両方を確かめる outturn の flake の
  lib.mkSchemaCheck で、schema に照らして確かめなければならない。テストプロセスは、outturn の crate の
  テストが確かめる item の id の導出を、mitodoke で確かめてはならない。受け入れテストは、standalone が
  求める `info` への記録を確かめなければならない。
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:04:07+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:08:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:21+09:00"
---
# outturn への適合は受け入れテストで --json の出力のサンプルを schema に照らして確かめる

## 仕様

outturn への適合は受け入れテストの範囲に入れる。`mitodoke` の `--json` の出力のサンプルを、outturn の
flake の `lib.mkSchemaCheck` で schema に照らして確かめる。

item の `id` の導出は outturn の crate のテストが持つので、mitodoke では確かめない。

`lib.mkSchemaCheck` は、schema の検証とリントの両方を確かめる。要件が求める outturn への適合の 4 つの条件を
確かめる場所は、次のとおりである。

| 条件 | 確かめる場所 |
|---|---|
| schema の検証 | `lib.mkSchemaCheck` |
| リント | `lib.mkSchemaCheck` |
| id のテストベクタ | outturn の crate のテスト |
| `standalone` の `info` への記録 | 受け入れテスト |

## 出典

根拠の決定は次の ADR が持つ。

- [outturn への適合は、--json の出力のサンプルを schema で確かめる](../adr/outturn-conformance-checked-by-schema.md)
