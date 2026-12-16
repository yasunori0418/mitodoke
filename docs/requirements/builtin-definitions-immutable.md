---
id: "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
type: requirement
name: "組み込みの定義は設定で削除も変更もできない"
description: "設定は独自の型・relation・フィールドを追加できるが、組み込みの型・relation・フィールドを削除も変更もできない。"
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:57:47+09:00"
---
# 組み込みの定義は設定で削除も変更もできない

## 仕様

設定ファイルでは、独自の型・relation・フィールドを追加できる。組み込みの型と、その relation・
フィールドは、設定で削除も変更もできない。組み込みの定義を削除または変更する設定は、exit code 2 で拒む。

- 組み込みの型に独自のフィールドを加えることは、変更に当たらない
- 組み込みの型に、次の名前のフィールドを加えることは、変更に当たる: `status`・`stale_after`・`section`、OKF の
  キー `generated`・`verified`・`sources`、sara のキー `id`・`type`・`name`・`description`、その型の組み込みの
  フィールドの名前、`ubiquitous_term` では設定の言語から生成する `name_<言語>`
- 独自の型の定義に、`status`・`stale_after`・`section`・`generated`・`verified`・`sources`・`id`・`type`・`name`・
  `description` のフィールドを書く設定は、不正な設定として拒む
- 組み込みの型と同じ型の定義に、加えるフィールドと張れる relation のほかの属性を書くことは、値が組み込みの定義と
  同じでも変更に当たる
- 組み込みの型に加えてよい relation は、張り先（`allowed_targets`）が独自の型だけで、`direction` が `upstream` の、
  独自の relation に限る。独自の型が組み込みの relation で組み込みの型へ張る定義は、変更に当たらない
- 組み込みの relation の張り先に独自の型を加えることは、変更に当たる
- 張り先に組み込みの型を含む relation を加えることは、独自の型と組み込みの型が混ざる場合も含めて、変更に
  当たる

拒むときの扱いは [設定ファイルは YAML の mitodoke.yaml とする](config-file-format.md) が決める。

## 出典

根拠の決定は次の ADR が持つ。

- [独自の型・relation・フィールドは追加だけを許し、組み込みの定義は変えさせない](../adr/custom-definitions-additive-only-without-origin.md)
- [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](../adr/invalid-config-rejected-before-processing.md)
- [組み込みの型に独自のフィールドを加えることを許し、組み込みのフィールドや OKF のキーと同じ名前は変更として拒む](../adr/custom-fields-on-builtin-types-except-reserved-names.md)
- [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](../adr/builtin-types-gain-only-custom-relations-to-custom-types.md)
- [組み込みの型への追加は同じ id の項目に fields と allowed_targets だけを書き、mitodoke が取り出して組み込みの定義に重ねる](../adr/builtin-type-additions-under-same-id-fields-and-targets-only.md)
- [独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる](../adr/reserved-field-names-rejected-on-all-types.md)
- [組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る](../adr/builtin-types-gain-only-upstream-custom-relations.md)
