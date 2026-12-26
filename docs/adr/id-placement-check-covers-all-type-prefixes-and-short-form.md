---
id: "ADR-ff21526c-db0c-4fa9-b1f3-c0fa60889bfd"
type: adr
name: "ID の置き場所の検査は、モデルが持つすべての型の接頭辞を拾い、フル ID を書いてよい場所と省略形の形を定める"
description: "ID の置き場所の検査は、モデルが持つすべての型の接頭辞の ID を拾い、フル ID は frontmatter の id と relation のリストの外で、8 文字の省略形は前後の文字と小文字の 16 進 8 桁で決まる形で違反にする。"
section: inspection
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-71df7cf4-e940-4705-84e2-1a41c1670eb2"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:21+09:00"
---
# ID の置き場所の検査は、モデルが持つすべての型の接頭辞を拾い、フル ID を書いてよい場所と省略形の形を定める

> **廃止（2026-12-25）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 拾う接頭辞は、独自の型を含むモデルのすべての型のものとする → UUID を持たない ID の形の型を外す決定に変えて [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
> - フル ID を書いてよい場所は、frontmatter の `id` と relation のリストだけとする → すべての relation の名前の値と、item を指す独自のフィールドの値も許す決定に変えて [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
> - 8 文字の省略形の形を定め、どこにあっても違反にする → 接頭辞のあとの区切りを `-` に限らない決定に変えて [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
> - 大文字の 16 進は拾わない → [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
> - 例示の ID の例外と走査しないディレクトリを、製品の検査に持ち込まない → [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
> - 独自の型が UUID でない ID の形を持つときの扱いは定めない → ID の形ごとに検査するかを定める決定に変えて [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](id-placement-check-by-id-format-allowing-relations-and-item-refs.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md), [frontmatter の外のフル ID と省略形は起票の機械化と契約テストで防ぐ](frontmatter-only-ids-checked-by-contract-test.md), [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

構造の契約の列挙には「ID の置き場所」があるが、検査が何を ID として拾い、どこにあれば違反にするかは
要件に無かった。フル ID を書く場所と 8 文字の省略形を使わないことは、[フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md) が文書の書き方として決めて
いる。省略形を拾う文字列の形は、[frontmatter の外のフル ID と省略形は起票の機械化と契約テストで防ぐ](frontmatter-only-ids-checked-by-contract-test.md) の根拠の節に、開発用の契約テストの判定として書かれているだけで
ある。

[組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md) は、ID の置き場所を、独自の型を含むすべての型の item に働かせる契約に数える。ただし、独自の型の
接頭辞を ID として拾うかは書いていない。

## 決定

ID の置き場所の検査は、次のとおりにする。

- 拾う接頭辞は、モデルが持つすべての型の接頭辞とする。独自の型の接頭辞も拾う
- フル ID（`<接頭辞>-<フル UUIDv4>`）を書いてよい場所は、frontmatter の `id` と relation のリストだけと
  する。H1 見出し、本文、frontmatter のほかのキー、リンク文字列、リンク先のパス、コードスパンとコード
  ブロックの中にあれば違反にする
- 8 文字の省略形は、英数字と `-` のどちらにも続かない接頭辞、`-`、小文字の 16 進の 8 桁が並び、そのあと
  に 16 進の文字も `-` も続かない文字列とする。どこにあっても違反にする
- 大文字の 16 進は拾わない
- 写した契約テストが持つ、例示の ID を特定のファイルで許す例外と、走査しないディレクトリは、製品の検査に
  持ち込まない。独自の型が UUID でない ID の形を持つときの扱いは定めない

## 根拠

拾う形を要件で決めれば、受け入れテストの期待を要件から導ける。決めないと、拾う形が実装で決まる。

接頭辞をモデルから取れば、ID の置き場所をすべての型に働かせる契約と揃う。組み込みの型の接頭辞に限ると、
独自の型の item の本文に書いた独自の型のフル ID を見逃す。

省略形の前後の境界は、語に続く文字列や、より長い 16 進の並びを省略形と取り違えないために置く。小文字に
限るのは、写した契約テストが小文字だけを拾い、その期待のまま確かめられるためである。

## 棄却した代替案

### 「フル ID」と「8 文字の省略形」の語だけを書き、形は定めない

受け入れテストの期待が要件から導けない。

### 接頭辞を組み込みの型に限る

独自の型のフル ID を本文に書いても見逃し、すべての型に働かせる決定と食い違う。
