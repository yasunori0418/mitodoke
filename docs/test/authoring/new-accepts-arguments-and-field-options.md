---
id: "TC-3d327cc4-ebf7-45de-8297-23ed7702956d"
type: test_condition
name: "new は区切りの後のオプションで frontmatter の値を受け取り、name を省けば slug を name にして、検査に違反しない frontmatter を書く"
description: "new は区切りの後のオプションで frontmatter の値を受け取り、name を省けば slug を name にして、検査に違反しない frontmatter を書く"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:43:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:28+09:00"
---

# new は区切りの後のオプションで frontmatter の値を受け取り、name を省けば slug を name にして、検査に違反しない frontmatter を書く

## 検証のテーマ

`new` が区切りの `--` の後のオプションで frontmatter の値を受け取り、受け取った値をそのフィールドに書くことを
確かめる。受け取るオプションは `--name`・`--description`・`-d` と、モデルがその型に持つフィールドの `_` を `-` に
した綴りのオプションで、値は続く引数か `=` の後に渡す。`--name` の無い起票では slug を `name` に書くことと、
書いた frontmatter が `check` の構造の契約のうち frontmatter の形、OKF のキーの形と値、OKF に重ねる制約に
違反しないことも確かめる。規則は [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../../requirements/new-field-options.md) が定める。

拾う失敗の向きは、[new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る](../../risks/new-writes-wrong-item-or-output-lines.md) のうち、オプションの値を別のフィールドに書くか片方の綴りで値を落とす向き、
slug でない値を `name` に書く向き、書いた frontmatter を `check` が違反にする向きである。この risk は、任意の
フィールドの値を落とす向きで採点されている。

## テスト設計

オプションの種類、値の綴り、`--name` の有無のそれぞれで書き方が分かれ、各クラスから代表値を 1 つ選べば足りるので、
equivalence_partitioning を選んだ。オプションの種類は要件が挙げるオプションから取り、モデルのフィールドは
組み込みのフィールドと、設定で加えた独自のフィールドに分けた。どのクラスも起票を受け付ける入力なので、すべて
有効のクラスにした。書いた frontmatter を確かめる 3 つの構造の契約は、入力の有効か無効かの区別を持たないので、
因子にしていない。
