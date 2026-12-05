---
id: "TC-42edd9ab-2bc3-481a-8b63-eb249ba50a6e"
type: test_condition
name: "outturn の crate と、出力のサンプルを照らす schema の検査は、同じ outturn のリビジョンを使う"
description: "outturn の crate と、出力のサンプルを照らす schema の検査は、同じ outturn のリビジョンを使う"
status: stable
mitigates:
  - "RISK-34528968-f847-44ef-ad02-eddbaba6d254"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:54+09:00"
---

# outturn の crate と、出力のサンプルを照らす schema の検査は、同じ outturn のリビジョンを使う

## 検証のテーマ

mitodoke が依存する outturn の crate のリビジョン（`Cargo.lock`）と、`--json` の出力のサンプルを照らす schema
の検査が使う outturn のリビジョン（flake の input）が一致することを、機械で確かめる。

[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](../../risks/outturn-spec-change-breaks-conformance.md)
のうち、[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md)
への辺が指す面を拾う。エンベロープの型は crate が依存したコミットに固定され、型の変わらない規則の変化は
コンパイルを素通りする。schema の検査が crate と別のリビジョンを見ていると、版を上げても規則の変化が検査に
届かず、
[すべてのサブコマンドの --json の出力のサンプルは、依存する outturn の schema に適合する](json-output-conforms-to-outturn-schema.md)
が、crate と違う版の schema に照らして通ってしまう。
