---
id: "REQ-a69171a6-7587-4d92-8fce-1cf84d62b36f"
type: requirement
name: "new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む"
description: "mitodoke new は置き場所を引数で受け取り、設定の型ごとの置き場所と合わない起票を拒む。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:31+09:00"
---
# new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む

## 仕様

- `mitodoke new` は、新しい item の置き場所を引数で受け取る。形は `mitodoke new <型> <slug> <置き場所> -- ...` とする
- 受け取った置き場所を設定の型ごとの置き場所と比べ、合わなければ起票を拒む
- 置き場所は、設定ファイルのあるディレクトリからの相対パスとして読む
- 置き場所は、`.` の要素と重なった `/` と末尾の `/` を除いた形に畳んでから比べ、型ごとの置き場所と要素ごとに同じときだけ合うとする。`..` を含むパスと絶対パスは拒み、型ごとの置き場所の下のサブディレクトリは合わないとする。シンボリックリンクは解決せず、大文字と小文字は区別する
- test_condition と test_case では、置き場所を畳んだ形が `docs/test/<区分>` であることと、その区分が設定にあることも確かめ、満たさなければ起票を拒む
- 設定に置き場所を持たない独自の型は、畳んだ置き場所を走査の範囲（型ごとの置き場所と `docs/test` をすべて含む最も深いディレクトリ）と比べ、範囲かその下にあり、ほかの型の置き場所とその下にも `docs/test` とその下にも無いときだけ起票する。ほかの置き場所は拒む
- 照合を通った置き場所のディレクトリが無いときは、ディレクトリを作って起票する。起票を拒んだときは、ディレクトリを作らない

## 出典

根拠の決定は次の ADR が持つ。

- [new は置き場所を引数で受け取り、型ごとの置き場所と比べる](../adr/new-takes-location-argument.md)
- [new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](../adr/new-creates-missing-location-directory.md)
- [new は引数の置き場所を、設定ファイルのあるディレクトリからの相対パスとして読む](../adr/new-location-read-from-config-directory.md)
- [new は引数の置き場所を畳んでから型の置き場所と要素ごとに比べ、畳んだ形を file: に出す](../adr/new-location-folded-and-matched-by-element.md)
- [new は置き場所を設定に持たない独自の型を、走査の範囲の下で、ほかの型とテストの置き場所の外に限って起票する](../adr/new-places-types-without-location-inside-scan-range.md)
