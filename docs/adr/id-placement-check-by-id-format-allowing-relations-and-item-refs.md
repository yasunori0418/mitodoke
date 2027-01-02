---
id: "ADR-9b1853b9-1437-4c58-a37d-0868191baad5"
type: adr
name: "ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す"
description: "ID の置き場所の検査は、フル ID を id と、モデルのすべての relation の名前の値と、item を指す独自のフィールドの値だけに許し、省略形はどこにあっても違反にし、UUIDv7 の ID の形の型も同じに検査して、UUID を持たない ID の形の型を検査から外す。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
supersedes:
  - "ADR-ff21526c-db0c-4fa9-b1f3-c0fa60889bfd"
references:
  - "ADR-c85c0904-78d8-4b49-8997-9402a965ab13"
  - "ADR-4b2212ca-92b5-419a-a0c4-6dd5a9413406"
  - "ADR-a777cb18-5b0e-4c55-af79-28772e1528cf"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:25+09:00"
---
# ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す

- ステータス: stable
- 日付: 2026-12-25
- 関連: [フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](full-ids-written-only-in-frontmatter-and-keep-records.md), [frontmatter の外のフル ID と省略形は起票の機械化と契約テストで防ぐ](frontmatter-only-ids-checked-by-contract-test.md), [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。ID の置き場所の検査は、モデルが持つすべての型の接頭辞を拾い、フル ID を書いてよい場所と省略形の形を定める ADR を書き直した

## 背景

構造の契約の「ID の置き場所」は、モデルが持つすべての型の接頭辞の ID を拾い、フル ID を frontmatter の `id` と relation の
リストの外に書くことと、8 文字の省略形を書くことを違反にすると決めていた。この規則をそのまま当てると、sara-core と
`mitodoke new` が受け付けた item を `check` が失敗にする組み合わせがある。

- sara-core は、relation の値が文字列 1 つでも辺として読み、逆向きの名前のキーも読む
- 設定では、item を指す値を持つ独自のフィールド（型の宣言が `item_ref`）を加えられ、`new` はその値にフル ID を受け付ける
- 設定では、UUIDv4 でない ID の形を持つ独自の型を加えられる。連番の形の ID は、8 文字の省略形と同じ形になることがある

また、フル ID の前後の境界、UUID のどの桁まで見るか、YAML のコメントに書いた ID の扱いは決まっていなかった。

## 決定

- 拾う接頭辞は、モデルが持つすべての型の接頭辞とする。独自の型の接頭辞も拾う
- フル ID を書いてよい場所は、frontmatter の `id` の値と、モデルのすべての relation の名前（逆向きを含む）の値と、型の
  宣言が `item_ref` かそのリストの、独自のフィールドの値だけとする。値は列でも文字列 1 つでもよい。H1 見出し、本文、
  frontmatter のほかのキー、リンク文字列、リンク先のパス、コードスパンとコードブロック、frontmatter の YAML のコメントに
  あれば違反にする
- フル ID は、前後の境界を見ず、UUID の version と variant の桁まで見る。ファイル名に続けて書いた ID も違反になり、
  UUIDv4 でない文字列は ID と読まない
- 8 文字の省略形は、英数字と `-` のどちらにも続かない接頭辞と区切り、小文字の 16 進の 8 桁が並び、そのあとに 16 進の
  文字も `-` も続かない文字列とする。どこにあっても違反にする
- 大文字の 16 進は拾わない
- ID の形が UUIDv7 の型は、UUIDv7 の ID と省略形を、UUIDv4 の型と同じに検査する。区切りが `-` でない UUID の形の型は、
  UUID の前が接頭辞と文字だけなら検査する。UUID を持たない形（連番、日付）の型の接頭辞は、検査から外す
- 写した契約テストが持つ、例示の ID を特定のファイルで許す例外と、走査しないディレクトリは、製品の検査に持ち込まない

## 根拠

拾う形を要件で決めれば、受け入れテストの期待を要件から導ける。接頭辞をモデルから取れば、ID の置き場所をすべての型に
働かせる契約と揃う。

relation と item を指すフィールドの値に書いた ID は、sara-core が item への参照として読む。その型が受け付けない relation の
キーは、宣言の無いキーの契約が報告する。

連番の形の型は、正しい `id` が省略形の形に一致し、検査すると直せない違反になる。

省略形の前後の境界は、語に続く文字列や、より長い 16 進の並びを省略形と取り違えないために置く。小文字に限るのは、写した
契約テストが小文字だけを拾い、その期待のまま確かめられるためである。

文書の書き方の規範 [フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](full-ids-written-only-in-frontmatter-and-keep-records.md) は、フル ID を `id` と relation のリストと
据え置きの記録だけに書くと決めている。この検査は、独自の item を指すフィールドの分だけ規範より緩い。書き方の規範は変えない。用語の
[フル ID](../ubiquitous-language/full-id.md) は UUIDv4 の形だけを指すので、UUIDv7 の形は「UUIDv7 の ID」と書き分ける。

## 棄却した代替案

### フル ID を許す relation を、その型が受け付けるキーに限る

型に無いキーは宣言の無いキーの契約がすでに報告するので、二重の指摘になる。

### relation の値は列だけを許す

sara-core が辺として読む書き方を狭める。

### item を指す独自のフィールドの値も違反のままにする

このフィールドが使えなくなる。

### item を指す独自のフィールドや、UUIDv4 でない ID の形を、設定で拒む

sara でできることを狭める。

### UUIDv4 でない ID の形の型を、すべて検査から外す

UUIDv7 の ID を本文に書いても見逃す。

### どの ID の形の型も同じに検査する

連番の型で、正しい `id` が直せない違反になる。

### 区切りが `-` の形だけを検査する

区切りを変えた型のフル ID を見逃す。

### フル ID にも省略形と同じ境界を置く

ファイル名に続けて書いた ID を見逃す。

### フル ID は桁の数だけを見る

UUIDv4 でない文字列まで ID と読む。

### frontmatter は YAML の値だけを見る

コメントに書いた ID を見逃す。

### 「フル ID」と「8 文字の省略形」の語だけを書き、形は定めない

受け入れテストの期待が要件から導けない。

### 接頭辞を組み込みの型に限る

独自の型のフル ID を本文に書いても見逃し、すべての型に働かせる決定と食い違う。
