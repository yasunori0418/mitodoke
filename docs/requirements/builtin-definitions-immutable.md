---
id: "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
type: requirement
name: "組み込みの定義は設定で削除も変更もできない"
description: "設定は独自の型・relation・フィールドを追加できるが、組み込みの型・relation・フィールドを削除も変更もできない。"
specification: |
  The configuration file SHALL allow adding custom types, custom relations, and custom
  fields. The configuration file SHALL NOT delete or modify the built-in types or the
  relations and fields of the built-in types. Adding a custom field to a built-in type SHALL
  NOT count as a modification, except that adding a field with the same name as a built-in
  field or an OKF key SHALL count as a modification. The only relations that the
  configuration file MAY add to a built-in type SHALL be custom relations whose
  `allowed_targets` are all custom types. Adding a custom type to the `allowed_targets` of a
  built-in relation, and adding a relation whose `allowed_targets` include a built-in type
  (including a mix of custom and built-in types), SHALL count as a modification. mitodoke
  SHALL reject a configuration that deletes or modifies the built-in definitions with exit
  code 2.
specification_ja: |
  設定ファイルは、独自の型・relation・フィールドを追加できなければならない。設定ファイルは、
  組み込みの型と、その relation・フィールドを削除も変更もしてはならない。組み込みの型に独自の
  フィールドを加えることは変更に当たらないが、組み込みのフィールドや OKF のキーと同じ名前の
  フィールドを加えることは変更に当たらなければならない。設定ファイルが組み込みの型に加えてよい
  relation は、張り先（`allowed_targets`）が独自の型だけの、独自の relation に限らなければならない。
  組み込みの relation の張り先に独自の型を加えることと、張り先に組み込みの型を含む relation を
  加えること（独自の型と組み込みの型が混ざる場合を含む）は、変更に当たらなければならない。mitodoke
  は、組み込みの定義を削除または変更する設定を exit code 2 で拒まなければならない。
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:25+09:00"
---
# 組み込みの定義は設定で削除も変更もできない

## 仕様

設定ファイルでは、独自の型・relation・フィールドを追加できる。組み込みの型と、その relation・
フィールドは、設定で削除も変更もできない。組み込みの定義を削除または変更する設定は、exit code 2 で拒む。

- 組み込みの型に独自のフィールドを加えることは、変更に当たらない
- 組み込みのフィールドや OKF のキーと同じ名前のフィールドを加えることは、変更に当たる
- 組み込みの型に加えてよい relation は、張り先（`allowed_targets`）が独自の型だけの、独自の relation に限る
- 組み込みの relation の張り先に独自の型を加えることは、変更に当たる
- 張り先に組み込みの型を含む relation を加えることは、独自の型と組み込みの型が混ざる場合も含めて、変更に
  当たる

拒むときの扱いは [設定ファイルは YAML の mitodoke.yaml とする](config-file-format.md) が決める。

## 出典

根拠の決定は次の ADR が持つ。

- [独自の型・relation・フィールドは追加だけを許す](../adr/custom-definitions-additive-only.md)
- [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](../adr/invalid-config-rejected-before-processing.md)
- [組み込みの型に独自のフィールドを加えることを許し、組み込みのフィールドや OKF のキーと同じ名前は変更として拒む](../adr/custom-fields-on-builtin-types-except-reserved-names.md)
- [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](../adr/builtin-types-gain-only-custom-relations-to-custom-types.md)
