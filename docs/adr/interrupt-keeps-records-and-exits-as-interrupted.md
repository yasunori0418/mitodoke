---
id: "ADR-5bebc025-b9e6-4ae3-a8ed-7319168c1923"
type: adr
name: "人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える"
description: "verify の対話を人が割り込みで中断したときは、そこまでの記録を残して exit code 130 で終わると、exit code の共通の規則に書く。ビューアが 130 で終わったときも中断に数える。"
section: product-scope
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
references:
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:56+09:00"
---
# 人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 130 は、`verify` の対話を人が割り込みで中断したときで、そこまでの記録を残して終わる → SIGINT で中断するのを入力待ちに限り、何も書かずに終わる `mitodoke verify <item> -e` の中断を加える決定に変えて [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
> - ビューアが 130 で終わったときも中断に数える → エディタと、SIGINT で終わった場合にも広げる決定に変えて [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-write-fails.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

exit code の共通の規則は 0・1・2 の意味だけを定め、人が対話を割り込みで止めたときの exit code を定めて
いなかった。対話を持つサブコマンドは `verify` だけである。

写した契約テストは、`verify` の選ぶ画面での割り込みのキー操作、中断の信号、ビューアが exit code 130 で終わったときに、
そこまでの記録を残して exit code 130 で終わることを確かめている。

## 決定

exit code の共通の規則に、次の文を書く。

- 130 は、`verify` の対話を人が割り込みで中断したときである。そこまでの記録を残して終わる。ビューアが
  130 で終わったときも中断に数える

## 根拠

130 は、端末の割り込みで終わったプロセスの慣用の値である。呼び出す側は、人が止めた実行と、入力や環境の
誤りで止まった実行と、最後まで終えた実行を、exit code で見分けられる。

そこまでの記録を残すのは、人がそれまでに確認して記録した item は、割り込みと関わりなく確認済みだから
である。捨てると、人は同じ item をもう一度確認することになる。

## 棄却した代替案

### 中断も exit code 2 にする

2 は入力や環境の誤りである。人が自分で止めたことを誤りとして扱うことになる。

### 中断も exit code 0 にする

最後まで終えた実行と、割り込みで残りを見ずに止めた実行を、exit code で見分けられなくなる。
