---
id: "TC-3d327cc4-ebf7-45de-8297-23ed7702956d"
type: test_condition
name: "new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く"
description: "new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:26+09:00"
---

# new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く

## 検証のテーマ

`new` が区切りの `--` の後のオプションで frontmatter の値を受け取り、受け取った値をそのフィールドと relation に書くことを
確かめる。受け取るオプションは `--id`・`--name`・`--description`・`-d` と、モデルがその型に持つフィールドと relation の `_` を `-` に
した綴りのオプションで、値は続く引数か `=` の後に渡す。リストのフィールドと relation は値を 1 つ以上並べ、同じオプションの
繰り返しで値を後ろに足す。型の名前の引数は、モデルの型の名前のほか、`_` を `-` にした綴りと接頭辞の小文字でも受け、
`type` にはモデルの型の名前を書く。`--name` の無い起票では slug を `name` に書くことと、
書いた frontmatter が `check` の構造の契約のうち frontmatter の形、OKF のキーの形と値、OKF に重ねる制約に
違反しないことも確かめる。指定しなかった必須のフィールドのうちモデルが仮の値を持つものに仮の値を書くこと、`type` のほかの値を
二重引用符で囲んで書くこと、本文を `# <name>` の 1 行だけにすることも確かめる。規則は [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../../requirements/new-field-options.md) が定める。

拾う失敗の向きは、[new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る](../../risks/new-writes-wrong-item-or-output-lines.md) のうち、オプションの値を別のフィールドか relation に書くか片方の綴りやリストの一部で値を落とす向き、型の名前の別の綴りで
モデルの型の名前でない `type` を書く向き、`--id` で指定した ID と違う ID を書く向き、
slug でない値を `name` に書く向き、書いた frontmatter を `check` が違反にする向き、仮の値を書かないか値を二重引用符で
囲まずに書くか本文にほかの行を書く向きである。この risk は、任意の
フィールドの値を落とす向きで採点されている。

## テスト設計

オプションの種類、値の綴り、値の中身、型の名前の綴り、`--name` の有無のそれぞれで書き方が分かれ、各クラスから代表値を 1 つ選べば足りるので、
equivalence_partitioning を選んだ。オプションの種類は要件が挙げるオプションから取り、モデルのフィールドは
組み込みのフィールドと、設定で加えた独自のフィールドに分け、リストのフィールドと relation と `--id` を加えた。リストのフィールドと
relation の値の綴りは、値を 1 つ並べる、複数並べる、同じオプションを繰り返すで書く列が分かれうるので、値の綴りのクラスにした。値の中身は、二重引用符で囲んで
書くときにエスケープが要る文字と、雛形の構文に当たる文字の列で書き方が分かれうるので因子にし、書いた frontmatter を読み戻した値が
渡した値と同じであることを確かめる。見出しにも書く `name` を含めて選ぶ。必須のフィールドは、指定したときと、モデルが仮の値を持つ
ものを省いたときで書く値が分かれるので、因子にした。どのクラスも起票を受け付ける入力なので、すべて
有効のクラスにした。書いた frontmatter を確かめる 3 つの構造の契約は、入力の有効か無効かの区別を持たないので、
因子にしていない。
