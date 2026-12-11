---
id: "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
type: requirement
name: "new は区切りの後のオプションで新しい item の frontmatter の値を受け取る"
description: "new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け取り、name が無ければ slug を name にして、検査に違反しない frontmatter を書く。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:55:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:38+09:00"
---
# new は区切りの後のオプションで新しい item の frontmatter の値を受け取る

## 仕様

- `new` は、区切りの `--` の後のオプションで、新しい item の frontmatter の値を受け取る。`--` の後は frontmatter の値だけを受け取る
- `--name` は `name` の値を、`--description` と `-d` は `description` の値を受け取る
- モデルがその型に持つフィールドの値は、フィールド名の `_` を `-` にした綴りのオプション（`stale_after` なら `--stale-after`）で受け取る
- 値は、オプションに続く引数か、オプションの直後の `=` に続けて渡す。どちらの綴りでも同じ値を書く
- `--by`・`--json`・`--help` は `--` の前に置く
- リストを値に持つフィールドと relation をオプションで渡す形は、この要件では定めない
- `--name` が無いときは、slug を `name` に書く
- `new` が書く item の frontmatter は、`check` の構造の契約のうち、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約に違反しない

構造の契約の項目は [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](default-inspection-strength.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける](../adr/new-field-options-follow-model-fields.md)
- [new は name のオプションが無いとき、slug を name にする](../adr/new-name-defaults-to-slug.md)
- [new が書く frontmatter は、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約の検査に違反しない](../adr/new-written-frontmatter-passes-form-contracts.md)
