---
id: "ADR-79f17b4f-e816-4609-a4dd-84008ad1cc62"
type: adr
name: "slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る"
description: "slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限り、ほかの slug と先頭がハイフンの slug の起票を拒み、末尾のハイフンは受け付ける。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
supersedes:
  - "ADR-c22aa87b-e242-4ac3-a272-e15afc6c6cfb"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:42+09:00"
---
# slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る

- ステータス: stable
- 日付: 2026-12-19
- 関連: [slug は英小文字・数字・ハイフンだけからなる空でない文字列に限る](slug-limited-to-lowercase-digits-hyphen.md), [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で、先頭がハイフンの slug を拒むと決め、確定。slug は英小文字・数字・ハイフンだけからなる空でない文字列に限る ADR を書き直した

## 背景

写した契約テストは、空・空白・`../escape`・`a/b`・`UPPER`・`under_score`・`dot.ted` の slug の起票を拒み、
`a1-b2` を受け付けることを期待する。[item のファイル名を同じディレクトリで一意な slug だけにする](item-filenames-are-unique-slugs.md)
は、ファイル名を slug にして同じディレクトリの中で一意にすると決めているが、slug に使える文字を決めていない。

`mitodoke new` の引数を読む部品は、`-` で始まる位置の引数を受け付けず、引数の誤りにする。先頭がハイフンの slug は、
文字種の規則で受け付けても、起票できなかった。

## 決定

slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限り、ほかの slug の起票を拒む。

- 先頭がハイフンの slug は、使えない slug として拒む（`E_PRECONDITION`）。引数として渡せなかった場合は、引数の誤り（`E_INPUT`）のままにする
- 末尾のハイフンは受け付ける

要件 [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md) に書く。

## 根拠

大文字と小文字を区別しないファイルシステムで、`Foo` と `foo` が別の slug として起こされて衝突することを
防げる。契約テストの期待のとおりで、読み替えが要らない。規則を引数の読み方に合わせれば、受け付けると定めた slug が
起票できない食い違いが残らない。

## 棄却した代替案

### ファイル名として使えない値だけを拒む

空、パスの区切り、`.` と `..` だけを拒む案である。契約テストの `UPPER`・`under_score`・`dot.ted` の拒否を
引き継げず、期待の読み替えが増える。

### 実装で受け付ける（`new` の引数を `mitodoke` が自分で読む）

ほかのサブコマンドと引数の読み方が分かれ、使い方の文と誤りの出し方を別に作ることになる。
