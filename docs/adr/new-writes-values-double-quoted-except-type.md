---
id: "ADR-99e8f2a9-0efa-4ea2-a9c0-3e41c3284fef"
type: adr
name: "new は frontmatter の type のほかの値をすべて二重引用符で囲んで書く"
description: "mitodoke new は frontmatter の id・name・description・フィールドの値・generated の値を二重引用符で囲み、type だけを囲まずに書く。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
references:
  - "ADR-13da89a5-66ea-4640-a612-87a86eae78b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:39+09:00"
---
# new は frontmatter の type のほかの値をすべて二重引用符で囲んで書く

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は generated の by と at の値を二重引用符で囲んで書く](generated-values-written-double-quoted.md), [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

`mitodoke new` は `generated.by` と `generated.at` の値を二重引用符で囲んで書くと決めている。ほかの値の書き方は決めて
いなかった。sara の起票の処理は、選択肢から選ぶ値と日時を引用符で囲まずに書く。YAML は、引用符の無い `1.10` や `true` を
数値や真偽値として読む。

## 決定

`mitodoke new` が frontmatter に書く値は、`type` を除いてすべて二重引用符で囲む（`id`・`name`・`description`・フィールドの値・
`generated`）。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

どの値も同じ書き方にすれば、数値や真偽値に見える選択肢の値も、文字列として書ける。

## 棄却した代替案

### sara-core と同じにする（選択肢から選ぶ値と日時は囲まない）

数値や真偽値に見える選択肢の値を書けない。
