---
id: "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
type: requirement
name: "new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む"
description: "new は item を置き場所と slug から決まるファイルに書き、英小文字・数字・ハイフンでない slug とハイフンで始まる slug と index の slug と既にある出力先を拒み、成功した起票では書いたファイルと作ったディレクトリのほかに何も残さない。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:17+09:00"
---
# new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む

## 仕様

- `new` は、item を `<置き場所>/<slug>.md` に書く。ファイル名に日付と ID を含めない
- slug は、英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列とする。ほかの slug の起票は拒む。末尾のハイフンは拒まない
- slug `index` は、`index` が生成する `index.md` と同じ名前になるので、起票を拒む。`index` で始まるほかの slug は受け付ける
- `<置き場所>/<slug>.md` が既にあるときは、上書きせずに起票を拒む
- 起票に成功したときは、書いた item のファイルと、作った置き場所のディレクトリのほかに、ファイルもディレクトリも残さない

## 出典

根拠の決定は次の ADR が持つ。

- [item のファイル名を同じディレクトリで一意な slug だけにする](../adr/item-filenames-are-unique-slugs.md)
- [slug は英小文字・数字・ハイフンだけからなる空でない文字列に限る](../adr/slug-limited-to-lowercase-digits-hyphen.md)
- [成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに何も残さない](../adr/new-leaves-only-written-item-file.md)
- [slug は英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない文字列に限る](../adr/slug-limited-to-lowercase-digits-hyphen-without-leading-hyphen.md)
