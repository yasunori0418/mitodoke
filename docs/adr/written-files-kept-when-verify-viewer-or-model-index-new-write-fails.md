---
id: "ADR-2689b076-ee89-43e6-9459-f4fc82adc8a5"
type: adr
name: "verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える"
description: "verify の対話の途中でビューアが失敗したときはそれまでの記録を、model と index の書き込みが途中で失敗したときは先に書いたファイルを、new の書き込みが途中で失敗したときは書きかけのファイルを残して exit code 2 で終わる。exit code 2 はファイルを書かずに終わるという共通の規則の例外を、この 4 つだけにする。"
section: product-scope
status: deprecated
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-1981bd28-c4da-4e4a-a508-83e41f4ca5c1"
references:
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
  - "ADR-5bebc025-b9e6-4ae3-a8ed-7319168c1923"
  - "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
  - "ADR-b296ce96-ec43-4144-8769-5ca3eee41058"
  - "ADR-7487ca4d-c1de-4240-b17c-a48cbb04323a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:11+09:00"
---
# verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `verify` の対話の途中でビューアが失敗したときは、それまでの記録を残して 2 で終わる → エディタ、入力の読み取り、`verified` の書き込み、コミットの失敗にも広げる決定に変えて [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
> - `model` と `index` の書き込みが途中で失敗したときは、先に書いたファイルを残して 2 で終わる → [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
> - `new` の書き込みが途中で失敗したときは、書きかけのファイルを消さずに 2 で終わる → [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
> - 「ファイルを書かずに終わる」の例外は、この 4 つだけである → [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)

- ステータス: deprecated
- 日付: 2026-12-19
- 関連: [verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-write-fails.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える](interrupt-keeps-records-and-exits-as-interrupted.md), [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](model-writes-only-differing-files-and-reports-outdated-file.md), [index は生成した内容と違う index.md だけを書き、書いたファイルだけを結果に並べる](index-writes-only-differing-files.md), [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](new-writes-item-through-sara-core-init-with-runtime-template.md), GitHub Issue #216
- 起点: issue #216 の設計の文書のレビュー（2026-12-19）で、index と new の書き込みの途中の失敗を例外に加えると決め、確定。verify のビューアの失敗と model の書き込みの失敗の 2 つを例外にした ADR を書き直した

## 背景

exit code の共通の規則は、2 を入力や環境の誤りとし、検査や報告の結果を出さず、ファイルを書かずに終わると
定める。例外は、`verify` の対話の途中でビューアが失敗したときと、`model` の書き込みが途中で失敗したときの 2 つだけと
決めていた。

`index` は複数の `index.md` を書き、書けないファイルがあればそこで止め、それより前に書いたファイルを残す。`new` は、
item のファイルの書き込みが途中で失敗したとき、書きかけのファイルを消さない。どちらも、2 で終わるときに書いたものが残る。

## 決定

exit code の共通の規則に、次の文を書く。

- `verify` の対話の途中でビューアが失敗したときは、それまでの記録を残して 2 で終わる
- `model` と `index` の書き込みが途中で失敗したときは、先に書いたファイルを残して 2 で終わる
- `new` の書き込みが途中で失敗したときは、書きかけのファイルを消さずに 2 で終わる
- 「ファイルを書かずに終わる」の例外は、この 4 つだけである

## 根拠

人がそれまでに確認して記録した item は、ビューアの失敗と関わりなく確認済みである。捨てると、人は同じ
item をもう一度確認することになる。割り込みで中断したときにそこまでの記録を残すことと揃う。`verify` の例外を
ビューアの失敗に限るのは、写した契約テストが確かめているのがビューアの失敗だけだからである。

`model` と `index` は、ファイルの差分をすべて調べてから書く。途中で失敗しても、もう一度実行すれば、違うファイルだけが
書かれる。

`new` が書きかけのファイルを消さないのは、出力先に何も無いことを確かめてから書くまでの間に現れた他人のファイルを
消さないためである。

共通の規則の例外をすべて並べれば、`index` と `new` の書き込みの扱いが規則と食い違わない。

## 棄却した代替案

### `new` の書き込みが失敗したら、出力先のファイルを消す

sara-core が既にあったファイルを読んで失敗した場合と見分けられず、確かめてから書くまでの間に現れた他人の
ファイルを消しうる。

### ほかの例外の別案

`index` を例外に加えることには、記録に理由のある別案は無い。`verify` と `model` の例外の別案は、置き換えた
[verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-write-fails.md) が持つ。
