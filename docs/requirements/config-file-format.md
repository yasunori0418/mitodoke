---
id: "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
type: requirement
name: "設定ファイルは YAML の mitodoke.yaml とする"
description: "設定ファイルは YAML の mitodoke.yaml とし、独自の型・relation・フィールドは組み込む版の sara-core が model.yaml として受け付ける書き方で書けるようにする。"
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:56:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:57:43+09:00"
---
# 設定ファイルは YAML の mitodoke.yaml とする

## 仕様

mitodoke の設定ファイルは、YAML で書く `mitodoke.yaml` とする。独自の型・relation・フィールドは、
mitodoke が組み込む版の sara-core が model.yaml として受け付ける書き方（YAML のタグ、アンカー、
エイリアスを含む）のすべてで書ける。

- 「書き方のすべて」の正本は、組み込む版の sara-core である。書き方の一覧は要件に持たない
- フィールドの型を表す `field_type: !enum` と `!list text`、YAML のアンカーとエイリアスもこの書き方に
  含まれる
- 組み込みの型への追加だけは例外で、組み込みの型と同じ型の定義に、加えるフィールドと張れる relation だけを書く。
  この定義は sara の model.yaml の型の定義としては成り立たないので、mitodoke が先に取り出して組み込みの定義に重ねる

設定ファイルを読むすべてのサブコマンドは、読むときに設定を検証する。不正な設定と、組み込みの定義を変える
設定は、処理を始める前に exit code 2 で拒む。

- `init` は設定ファイルを読まないので、この検証の対象にしない
- 拒むときは、検査や報告の結果を出さず、ファイルを書かずに終わる
- 何が不正な設定に当たるかは、設定のそれぞれの入力を定める要件が決める。組み込みの定義を変える設定に
  当たるものは、[組み込みの定義は設定で削除も変更もできない](builtin-definitions-immutable.md) が決める
- mitodoke が定めていない項目を持つ設定は、不正な設定である。独自の定義の中は、組み込む版の sara-core の
  読み方に従う
- 省ける項目の空の値は、省いたときと同じに扱う。中身が空の設定ファイルは、必須の項目が無い不正な設定である

## 出典

根拠の決定は次の ADR が持つ。

- [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](../adr/config-file-mitodoke-yaml.md)
- [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](../adr/invalid-config-rejected-before-processing.md)
- [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](../adr/config-notation-follows-embedded-sara-core.md)
- [mitodoke が定めていないキーを持つ設定を不正な設定として拒み、独自の定義の中は sara-core の読み方に従う](../adr/unknown-config-keys-rejected-except-in-custom-definitions.md)
- [省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む](../adr/empty-optional-keys-and-value-rules-for-languages-and-intervals.md)
- [組み込みの型への追加は同じ id の項目に fields と allowed_targets だけを書き、mitodoke が取り出して組み込みの定義に重ねる](../adr/builtin-type-additions-under-same-id-fields-and-targets-only.md)
