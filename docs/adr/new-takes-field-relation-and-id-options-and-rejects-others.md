---
id: "ADR-6db0186a-7a16-44d1-bef8-05dd217548e4"
type: adr
name: "new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む"
description: "mitodoke new は区切りの後に、モデルがその型に持つフィールドと relation のオプションと id・name・description のオプションを受け付け、リストのフィールドと relation には値を 1 つ以上並べさせ、型の名前は id・id のハイフンの綴り・接頭辞の小文字で受け、型に無いオプション・下流の向きの relation・値 1 つのオプションの 2 回の指定・値の無いオプション・長さ 0 の値・改行や制御文字を含む値・選択肢に無い値・ID の形でない参照の値・時刻として読めない日時の値を拒む。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
supersedes:
  - "ADR-20ad91f1-6ad1-405a-9487-9555d44211dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:27+09:00"
---
# new は区切りの後に、型のフィールドと relation のオプションと id・name・description のオプションを受け付け、ほかのオプションと使えない値を拒む

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける](new-field-options-follow-model-fields.md), [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](new-writes-item-through-sara-core-init-with-runtime-template.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18〜19）で、区切りの後に受け付けるオプションと拒む値を決め、確定。new は区切りの後に、モデルがその型に持つフィールドごとのオプションと name・description のオプションを受け付ける ADR を書き直した

## 背景

要件は起票の形を `new <型> <slug> <置き場所> -- ...` と定めるが、区切りの `--` の後に何を渡せるかを定めて
いなかった。写した契約テストは、`--` の後の `--name`・`--description`（`-d`）・`--section`・`--stale-after`・
`--quality-characteristic`・`--status` の値が frontmatter に入ることを期待する。写した開発用のスクリプトは
`--` の後を別の CLI へそのまま渡しているが、製品はその CLI を呼ばないので、渡す先が無い。

sara の起票の CLI は、リストのフィールドと relation に値を 1 つ以上並べて受け、`--id` で ID を指定でき、型の名前を
id の `_` を `-` にした綴りと接頭辞の小文字で受ける。sara-core の起票は、選択肢に無い値を先頭の値に置き換え、型に無い
フィールドと下流の向きの relation を知らせずに捨て、relation の値を escape せずに書く。

## 決定

`new` は `--` の後に、モデルがその型に持つフィールドと relation ごとのオプションと、`--id`・`--name`・`--description` を
受け付ける。

- フィールドと relation のオプションの名前は、名前の `_` を `-` にした綴りにする。これに `--id`・`--name`・`--description`・
  `-d` を加える
- 値は、オプションに続く引数か、オプションの直後の `=` に続けて渡す
- リストを値に持つフィールドと relation のオプションは、続く `-` で始まらない引数を 1 つ以上値にし、同じオプションを
  繰り返すと値を後ろに足す。`=` の形は値 1 つにする。relation の先の ID があるかは起票では確かめず、`check` に任せる
- `--id` は item の ID を指定する。ID の形と、ほかのファイルが既に持つ ID かは、sara-core が確かめる
- `--` の後は frontmatter の値だけにし、`--by`・`--json`・`--help` は `--` の前に置く
- `--` の後の次のオプションと値は、どれも起票を拒む
  - モデルがその型に持たないフィールドと relation のオプションと、`--type`・`--generated`・`--verified`
  - 下流の向きの relation のオプション
  - 値が 1 つのフィールドと `--id`・`--name`・`--description` の 2 回の指定
  - 値の無いオプション
  - 長さ 0 の値。空白だけの値は受け付ける
  - 値を選択肢から選ぶフィールドで、選択肢に無い値
  - 改行（LF と CR）かほかの制御文字、行と段落の区切り（U+2028・U+2029）、BOM（U+FEFF）、U+FFFE・U+FFFF を含む値
  - relation と item を指すフィールドで、ID の形（英数字・`-`・`_`）でない値
  - 日時のフィールドで、時刻として読めない値。期限までの間隔の長さは調べず、`check` に任せる
- 型の名前の引数は、モデルの型の名前、その `_` を `-` にした綴り（`test-case`）、接頭辞の小文字（`tc`・`req`）を受け付ける。
  結果と `file:` には、モデルの型の名前と置き場所を使う

制御文字を拒む規則は `--` の後のオプションの値だけに当て、`generated.by` の値には当てない。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

sara の起票と同じオプションを受け付ければ、sara と同じ書き方で起票し、起票と同時に上流へ relation を張れる。設定で加えた
独自のフィールドと、必須のリストのフィールドを持つ独自の型も起票で渡せる。

sara の起票より狭くしたのは、ID の形でない参照の値、下流の向きの relation、YAML が改行や BOM として読む文字の 3 つで、
どれも sara が壊れた値を書くか、知らせずに捨てる場合である。

`--` の前後で役割を分ければ、独自のフィールドに `by` や `json` の名前を付けても、サブコマンドのオプションと
意味が衝突しない。受け付けないオプションと値を起票の時点で拒めば、`new` が書いた item は型に無いキーや読めない値を持たない。

## 棄却した代替案

### 契約テストが使う 6 つのオプションだけを受け付ける

独自のフィールドと、`risk_exempt` や `technique` などの任意のフィールドを、起票で渡せない。

### オプションを列挙せず、名前は詳細設計に任せる

名前が要件から決まらず、契約テストの期待だけで製品のオプションの名前が決まる。

### `--by`・`--json`・`--help` を `--` の前後のどちらに置いてもよいことにする

独自のフィールドに `by` や `json` の名前を付けたときに、どちらの意味かが決まらない。

### リストのフィールドと relation のオプションを拒む

起票と同時に上流へ relation を張れず、必須のリストのフィールドを持つ独自の型を起票できない。

### `--id` を拒む

ほかのツールからの移行や、ID を先に決めてから起こす使い方ができない。

### 型の名前はモデルの型の名前だけを受け付ける

sara と同じ書き方で起票できない。

### sara の起票と同じく、参照の値の形を確かめない

sara-core は relation と item を指すフィールドの値を escape せずに書くので、二重引用符を含む値は読めない item になり、
バックスラッシュは別の文字に化ける。

### sara の起票と同じく、下流の向きの relation を受けて捨てる

渡した値が書かれないのに起票が成功する。

### 行と段落の区切りと BOM を受けて書く

sara-core はこれらの文字を escape せずに書き、YAML は行と段落の区切りを改行として畳むので、読み戻した値が変わる。
