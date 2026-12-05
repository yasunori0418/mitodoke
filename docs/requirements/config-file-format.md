---
id: "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
type: requirement
name: "設定ファイルは YAML の mitodoke.yaml とする"
description: "設定ファイルは YAML の mitodoke.yaml とし、独自の型・relation・フィールドは sara の model.yaml と同じ書き方で書けるようにする。"
specification: |
  The configuration file of mitodoke SHALL be a YAML file named `mitodoke.yaml`. Custom
  types, relations, and fields SHALL be writable in `mitodoke.yaml` in every notation that
  the version of sara-core embedded in mitodoke accepts as model.yaml, YAML tags, anchors,
  and aliases included. Every subcommand that reads the configuration file SHALL validate the
  configuration when it reads the file, and SHALL reject an invalid configuration and a
  configuration that alters the built-in definitions with exit code 2 before it starts
  processing. `init` SHALL NOT be subject to this validation. What makes a configuration
  invalid SHALL be defined by the requirement that defines each input of the configuration.
specification_ja: |
  mitodoke の設定ファイルは、`mitodoke.yaml` という名前の YAML のファイルでなければならない。
  独自の型・relation・フィールドは、mitodoke が組み込む版の sara-core が model.yaml として受け付ける
  書き方（YAML のタグ、アンカー、エイリアスを含む）のすべてで `mitodoke.yaml` に書けなければ
  ならない。設定ファイルを読むすべてのサブコマンドは、読むときに設定を検証し、不正な設定と、組み込みの
  定義を変える設定を、処理を始める前に exit code 2 で拒まなければならない。`init` はこの検証の対象に
  しない。何が不正な設定に当たるかは、設定のそれぞれの入力を定める要件が決めなければならない。
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:56:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:21+09:00"
---
# 設定ファイルは YAML の mitodoke.yaml とする

## 仕様

mitodoke の設定ファイルは、YAML で書く `mitodoke.yaml` とする。独自の型・relation・フィールドは、
mitodoke が組み込む版の sara-core が model.yaml として受け付ける書き方（YAML のタグ、アンカー、
エイリアスを含む）のすべてで書ける。

- 「書き方のすべて」の正本は、組み込む版の sara-core である。書き方の一覧は要件に持たない
- フィールドの型を表す `field_type: !enum` と `!list text`、YAML のアンカーとエイリアスもこの書き方に
  含まれる

設定ファイルを読むすべてのサブコマンドは、読むときに設定を検証する。不正な設定と、組み込みの定義を変える
設定は、処理を始める前に exit code 2 で拒む。

- `init` は設定ファイルを読まないので、この検証の対象にしない
- 拒むときは、検査や報告の結果を出さず、ファイルを書かずに終わる
- 何が不正な設定に当たるかは、設定のそれぞれの入力を定める要件が決める。組み込みの定義を変える設定に
  当たるものは、[組み込みの定義は設定で削除も変更もできない](builtin-definitions-immutable.md) が決める

## 出典

根拠の決定は次の ADR が持つ。

- [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](../adr/config-file-mitodoke-yaml.md)
- [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](../adr/invalid-config-rejected-before-processing.md)
- [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](../adr/config-notation-follows-embedded-sara-core.md)
