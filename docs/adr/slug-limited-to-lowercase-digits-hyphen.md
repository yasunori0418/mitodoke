---
id: "ADR-c22aa87b-e242-4ac3-a272-e15afc6c6cfb"
type: adr
name: "slug は英小文字・数字・ハイフンだけからなる空でない文字列に限る"
description: "slug は英小文字・数字・ハイフンだけからなる空でない文字列に限り、ほかの slug の起票を拒む。先頭と末尾のハイフンは拒まない。"
section: ids-and-filenames
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T12:24:01+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:17+09:00"
---
# slug は英小文字・数字・ハイフンだけからなる空でない文字列に限る

> **廃止（2026-12-19）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - slug は英小文字・数字・ハイフンだけからなる空でない文字列に限り、ほかの slug の起票を拒む → [slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る](slug-limited-to-lowercase-digits-hyphen-without-leading-hyphen.md)
> - 先頭や末尾のハイフンは拒まない → 先頭のハイフンを拒み、末尾のハイフンを受け付ける決定に変えて [slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る](slug-limited-to-lowercase-digits-hyphen-without-leading-hyphen.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

写した契約テストは、空・空白・`../escape`・`a/b`・`UPPER`・`under_score`・`dot.ted` の slug の起票を拒み、
`a1-b2` を受け付けることを期待する。[item のファイル名を同じディレクトリで一意な slug だけにする](item-filenames-are-unique-slugs.md)
は、ファイル名を slug にして同じディレクトリの中で一意にすると決めているが、slug に使える文字を決めていない。
要件にも定めが無かった。

## 決定

slug は英小文字・数字・ハイフンだけからなる空でない文字列に限り、ほかの slug の起票を拒む。文字種だけで決め、
先頭や末尾のハイフンは拒まない。

要件 [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md) に書く。

## 根拠

大文字と小文字を区別しないファイルシステムで、`Foo` と `foo` が別の slug として起こされて衝突することを
防げる。契約テストの期待のとおりで、読み替えが要らない。先頭や末尾のハイフンは契約テストが扱っていないので、文字種のほかの条件を足さない。

## 棄却した代替案

### ファイル名として使えない値だけを拒む

空、パスの区切り、`.` と `..` だけを拒む案である。契約テストの `UPPER`・`under_score`・`dot.ted` の拒否を
引き継げず、期待の読み替えが増える。
