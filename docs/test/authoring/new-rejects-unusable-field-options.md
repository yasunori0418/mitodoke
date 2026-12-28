---
id: "TC-4de3cf88-d7c7-43f7-8a23-bfa4641dc2b2"
type: test_condition
name: "new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める"
description: "new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:45+09:00"
---

# new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める

## 検証のテーマ

`new` が、区切りの `--` の後のオプションのうち、モデルがその型に持つフィールドと relation のオプションと `--id`・`--name`・
`--description`・`-d` のほかのオプションと、使えない値を持つ起票を拒むことを確かめる。拒むオプションは、型に無いフィールドと
relation のオプション（`--type`・`--generated`・`--verified` と、`--` の後の `--json`・`--help`・`--by`・`--config` を含む）、
下流の向きの relation のオプション、値が 1 つのオプションの 2 回の指定、値の無いオプションである。拒む値は、長さ 0 の値、改行
（LF と CR）かほかの制御文字を含む値、行と段落の区切りか BOM などを含む値、選択肢に無い値、時刻として読めない日時の値、
relation と item を指すフィールドで ID の形でない値である。モデルに無い型の名前の綴りと、`--` の前の 2 回の `--by` も拒む
ことと、引数の誤りを JSON で出すかを `--` の前の `--json` だけで決めることも確かめる。
規則は [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../../requirements/new-field-options.md) が定める。

拾う失敗の向きは、[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](../../risks/new-accepts-wrong-location-or-missing-description.md) のうち、型に無いフィールドか relation の
オプション、下流の向きの relation のオプション、値が 1 つのオプションの 2 回の指定、使えない値を持つ起票を受け付ける向きである。受け付けるオプションの値をそのフィールドに
書くことは [new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く](new-accepts-arguments-and-field-options.md)
が確かめるので、ここでは扱わない。

## テスト設計

オプションの種類、値、型の名前の綴り、`--by` の指定の回数、`--json` の位置のそれぞれで受け付けるか拒むかが分かれ、各クラスから
代表値を 1 つ選べば足りるので、equivalence_partitioning を選んだ。クラスは要件の拒む規則から取った。無効のクラスは 1 つずつ、
それ以外を有効にした起票で確かめ、起票を拒んでファイルもディレクトリも残さないことを確かめる。空白だけの値、型のリストのフィールドと relation のオプション、`--id`、ID の形の参照の値、
型の名前の 2 つの別の綴りは、要件が受け付けると定めるので有効のクラスにした。受け付けた値を書くことは、上に挙げた test_condition が確かめる。`--json` の位置は、どちらも引数の誤りの起票で、出し方が JSON か text かを確かめるので、
どちらも有効のクラスにした。
