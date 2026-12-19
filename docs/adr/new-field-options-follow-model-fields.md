---
id: "ADR-20ad91f1-6ad1-405a-9487-9555d44211dc"
type: adr
name: "new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける"
description: "new は区切りの後で frontmatter の値だけを受け取り、オプションの名前をモデルがその型に持つフィールドの名前から決め、name と description のオプションを加える。"
section: commands
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T12:42:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:51+09:00"
---
# new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける

> **廃止（2026-12-19）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `new` は `--` の後に、モデルがその型に持つフィールドごとのオプションと、`name`・`description` のオプションを受け付ける → [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](new-takes-field-relation-and-id-options-and-rejects-others.md)
> - フィールドのオプションの名前は、フィールド名の `_` を `-` にした綴りにする → [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](new-takes-field-relation-and-id-options-and-rejects-others.md)
> - 値は、オプションに続く引数か、オプションの直後の `=` に続けて渡す → [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](new-takes-field-relation-and-id-options-and-rejects-others.md)
> - `--` の後は frontmatter の値だけにし、`--by`・`--json`・`--help` は `--` の前に置く → [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](new-takes-field-relation-and-id-options-and-rejects-others.md)
> - リストを値に持つフィールドと relation の渡し方は定めない → 値を 1 つ以上並べて受け付け、同じオプションの繰り返しで後ろに足す決定に変えて [new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む](new-takes-field-relation-and-id-options-and-rejects-others.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

要件は起票の形を `new <型> <slug> <置き場所> -- ...` と定めるが、区切りの `--` の後に何を渡せるかを定めて
いなかった。写した契約テストは、`--` の後の `--name`・`--description`（`-d`）・`--section`・`--stale-after`・
`--quality-characteristic`・`--status` の値が frontmatter に入ることを期待する。写した開発用のスクリプトは
`--` の後を別の CLI へそのまま渡しているが、製品はその CLI を呼ばないので、渡す先が無い。

## 決定

`new` は `--` の後に、モデルがその型に持つフィールドごとのオプションと、`name`・`description` のオプションを
受け付ける。

- フィールドのオプションの名前は、フィールド名の `_` を `-` にした綴りにする。これに `--name`・`--description`・
  `-d` を加える
- 値は、オプションに続く引数か、オプションの直後の `=` に続けて渡す
- `--` の後は frontmatter の値だけにし、`--by`・`--json`・`--help` は `--` の前に置く
- リストを値に持つフィールドと relation の渡し方は定めない

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

写した開発用のスクリプトの今の動作に最も近く、設定で加えた独自のフィールドも起票で渡せる。

`--` の前後で役割を分ければ、独自のフィールドに `by` や `json` の名前を付けても、サブコマンドのオプションと
意味が衝突しない。リストのフィールドと relation は契約テストが扱っていないので、新しい挙動を足さない。

## 棄却した代替案

### 契約テストが使う 6 つのオプションだけを受け付ける

独自のフィールドと、`risk_exempt` や `technique` などの任意のフィールドを、起票で渡せない。

### オプションを列挙せず、名前は詳細設計に任せる

名前が要件から決まらず、契約テストの期待だけで製品のオプションの名前が決まる。

### `--by`・`--json`・`--help` を `--` の前後のどちらに置いてもよいことにする

独自のフィールドに `by` や `json` の名前を付けたときに、どちらの意味かが決まらない。
