---
id: "ADR-cb0654d4-d4c4-46a6-9dff-68bd5eb1dcab"
type: adr
name: "型を消す誤りの扱いを使わず、公開の関数は具体の誤りの型を返す"
description: "anyhow などの型を消す crate と、公開の関数の戻り値の Box<dyn Error> を使わず、公開の関数が返す誤りをどれも自分の具体の誤りの型にする。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
references:
  - "ADR-5179a0ee-8c54-45b8-b8eb-75aec3274697"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:04:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:17+09:00"
---
# 型を消す誤りの扱いを使わず、公開の関数は具体の誤りの型を返す

- ステータス: stable
- 日付: 2026-12-15
- 関連: [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

誤りの扱いには、誤りの型を消して 1 つの型にまとめる方式（`anyhow` などの crate、`Box<dyn Error>`）がある。入力や環境の
誤りで終えるときは、原因ごとに共通コードを置くと決めている。共通コードを選ぶには、どの原因の誤りかを区別できなければな
らない。

## 決定

`anyhow` などの型を消す crate を使わない。公開の関数が返す誤りは、どれも自分の具体の誤りの型にし、`Box<dyn Error>` を
公開の関数の戻り値にしない。

## 根拠

共通コードを選ぶのはサブコマンドの層で、そこで誤りの型と variant を match して原因を区別する。型を消すと、原因の区別は
型の取り出し直しか文字列の読み分けに頼ることになり、原因が増えたときに写し漏れをコンパイルで気づけない。

## 棄却した代替案

### サブコマンドの層だけ `anyhow` を使う

共通コードを選ぶのはその層で、そこで型が要る。
