---
id: "TC-17697f64-6804-49df-95c7-1d92aefff5d9"
type: test_condition
name: "コマンド・設定ファイル・crate・flake の出力の名前は小文字の mitodoke を、環境変数とエラーと警告のコードの接頭辞は大文字の MITODOKE を含む"
description: "コマンド・設定ファイル・crate・flake の出力の名前は小文字の mitodoke を、環境変数とエラーと警告のコードの接頭辞は大文字の MITODOKE を含む"
status: stable
mitigates:
  - "RISK-698d990d-942d-4605-b786-77f8c565f08b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:44+09:00"
---

# コマンド・設定ファイル・crate・flake の出力の名前は小文字の mitodoke を、環境変数とエラーと警告のコードの接頭辞は大文字の MITODOKE を含む

## 検証のテーマ

製品が自身を指す名前が、[設定ファイル・環境変数・コードの接頭辞の名前は製品名から決める](../../requirements/names-derived-from-product-name.md)
の決めた大小で製品名を含むことを、名前の棚卸しで確かめる。小文字の `mitodoke` はコマンド・設定ファイル・
crate・flake の出力の名前に、大文字の `MITODOKE` は製品が読む環境変数の名前とエラーと警告のコードの接頭辞に
含まれる。

[設定ファイル、環境変数、コードの接頭辞の名前が製品名から外れる](../../risks/names-not-derived-from-product-name.md)
の 3 つの失敗の向きを拾う。どれも「製品が定める名前は製品名を決まった大小で含む」という 1 つの不変条件の
破れなので、1 つのテーマにまとめた。

- 小文字の `mitodoke` を使う名前が製品名から外れる
- 大文字の `MITODOKE` を使う環境変数の名前が製品名から外れる
- 大文字の `MITODOKE` を使うエラーと警告のコードの接頭辞が製品名から外れる

採点した環境変数の向きは、製品が読む環境変数の名前がすべて `MITODOKE_` で始まることで確かめる。写した
ままの `SARA_NEW_GENERATED_BY` のような名前が残ると、この確かめで表に出る。
