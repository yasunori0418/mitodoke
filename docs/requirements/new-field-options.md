---
id: "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
type: requirement
name: "new は区切りの後のオプションで新しい item の frontmatter の値を受け取る"
description: "new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け取り、型に無いオプションと使えない値を拒み、name が無ければ slug を name にして、検査に違反しない frontmatter と name の見出しだけの本文を書く。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:29+09:00"
---
# new は区切りの後のオプションで新しい item の frontmatter の値を受け取る

## 仕様

- `new` は、区切りの `--` の後のオプションで、新しい item の frontmatter の値を受け取る。`--` の後は frontmatter の値だけを受け取る
- `--id` は `id` の値を、`--name` は `name` の値を、`--description` と `-d` は `description` の値を受け取る
- モデルがその型に持つフィールドと relation の値は、名前の `_` を `-` にした綴りのオプション（`stale_after` なら `--stale-after`、`derives_from` なら `--derives-from`）で受け取る。下流の向きの relation のオプションは、型に無いオプションとして拒む
- 値は、オプションに続く引数か、オプションの直後の `=` に続けて渡す。どちらの綴りでも同じ値を書く
- リストを値に持つフィールドと relation のオプションは、続く引数を 1 つ以上値にし、同じオプションの繰り返しで値を後ろに足す。`=` の形は値 1 つにする。relation の先の ID があるかは確かめない
- `--by`・`--json`・`--help` は `--` の前に置く
- `--` の後の次のオプションは、どれも起票を拒む。モデルがその型に持たないフィールドと relation のオプション（`--type`・`--generated`・`--verified` と、`--` の後の `--json`・`--help`・`--by`・`--config` を含む）、値が 1 つのフィールドと `--id`・`--name`・`--description` の 2 回の指定、値の無いオプション
- `--` の後のオプションの次の値は、どれも起票を拒む。長さ 0 の値、改行（LF と CR）かほかの制御文字を含む値、行と段落の区切り（U+2028・U+2029）か U+FEFF・U+FFFE・U+FFFF を含む値、値を選択肢から選ぶフィールドで選択肢に無い値、日時のフィールドで時刻として読めない値、relation と item を指すフィールドで英数字・`-`・`_` だけからなる ID の形でない値。空白だけの値は受け付ける
- 型の名前の引数は、モデルの型の名前、その `_` を `-` にした綴り（`test-case`）、型の接頭辞の小文字（`tc`・`req`）を受け付ける。frontmatter の `type`・結果・`file:` には、モデルの型の名前と置き場所を使う
- `--` の前の `--by` を 2 回書いた起票は拒む。引数の誤りを JSON で出すかは、`--` の前の `--json` だけで決める
- 指定しなかった必須のフィールドのうち、モデルが仮の値を持つもの（`status`、risk の `likelihood`・`impact`・`level`、test_case の `resource`）には、モデルの仮の値を書く
- `--name` が無いときは、slug を `name` に書く
- `new` が書く item の frontmatter は、`check` の構造の契約のうち、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約に違反しない
- `new` は frontmatter の `type` のほかの値を、すべて二重引用符で囲んで書く
- `new` が書く item の本文は `# <name>` の 1 行だけにする

構造の契約の項目は [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](default-inspection-strength.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける](../adr/new-field-options-follow-model-fields.md)
- [new は name のオプションが無いとき、slug を name にする](../adr/new-name-defaults-to-slug.md)
- [new が書く frontmatter は、frontmatter の形、OKF のキーの形と値、OKF に重ねる制約の検査に違反しない](../adr/new-written-frontmatter-passes-form-contracts.md)
- [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](../adr/new-takes-field-relation-and-id-options-and-rejects-others.md)
- [new は区切りの前と後でオプションを分けて読み、区切りの前の --json だけで引数の誤りの出し方を決める](../adr/new-separator-splits-subcommand-options-from-field-values.md)
- [new は指定しなかった必須の欄のうち、モデルが仮の値を持つものに仮の値を書く](../adr/new-writes-model-placeholder-for-omitted-required-fields.md)
- [new は frontmatter の type のほかの値をすべて二重引用符で囲んで書く](../adr/new-writes-values-double-quoted-except-type.md)
- [new が書く item の本文は `# <name>` の 1 行だけにする](../adr/new-writes-only-name-heading-as-body.md)
