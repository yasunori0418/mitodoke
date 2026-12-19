---
id: "ADR-1981bd28-c4da-4e4a-a508-83e41f4ca5c1"
type: adr
name: "verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える"
description: "verify の対話の途中でビューアが失敗したときはそれまでの記録を、model の書き込みが途中で失敗したときは先に書いたファイルを残して exit code 2 で終わる。exit code 2 はファイルを書かずに終わるという共通の規則の例外を、この 2 つだけにする。"
section: product-scope
status: deprecated
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-84755e6c-e600-461a-bb7b-a1739628b01d"
references:
  - "ADR-129503e0-8fb2-4f7b-a136-c608ee69f57a"
  - "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:59+09:00"
---
# verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える

> **廃止（2026-12-19）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - verify の対話の途中でビューアが失敗したときは、それまでの記録を残して 2 で終わる → [verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-index-new-write-fails.md)
> - model の書き込みが途中で失敗したときは、先に書いたファイルを残して 2 で終わる → [verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-index-new-write-fails.md)
> - 「ファイルを書かずに終わる」の例外は、この 2 つだけである → index と new の書き込みの途中の失敗を加えた 4 つだけにする決定に変えて [verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-index-new-write-fails.md)

- ステータス: deprecated
- 日付: 2026-12-16
- 関連: [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、使い方の表示を成功として扱う](exit-code-rule-shared-and-usage-display-succeeds.md), [人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える](interrupt-keeps-records-and-exits-as-interrupted.md), [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](model-writes-only-differing-files-and-reports-outdated-file.md), GitHub Issue #30, GitHub Issue #183
- 起点: issue #30 の設計の文書のレビュー（2026-12-16）で確定。verify の対話の途中でビューアが失敗したときは、それまでの記録を残して入力や環境の誤りで終える ADR を書き直した

## 背景

exit code の共通の規則は、2 を入力や環境の誤りとし、検査や報告の結果を出さず、ファイルを書かずに終わると
定める。

写した契約テストは、`verify` の対話の途中でビューアのコマンドが失敗したときに、exit code 2 で終わり、
それまでの記録を残すことを確かめている。記録を残す期待は、ファイルを書かずに終わるという規則と食い違うので、
この場合をただ 1 つの例外にすると決めていた。

`model` は model.yaml と sara.toml の 2 つのファイルを書く。1 つを書いたあとでもう 1 つを書けないと、入力や環境の
誤りで終わるときに、先に書いたファイルがすでにある。

## 決定

exit code の共通の規則に、次の文を書く。

- `verify` の対話の途中でビューアが失敗したときは、それまでの記録を残して 2 で終わる
- `model` の書き込みが途中で失敗したときは、先に書いたファイルを残して 2 で終わる
- 「ファイルを書かずに終わる」の例外は、この 2 つだけである

## 根拠

人がそれまでに確認して記録した item は、ビューアの失敗と関わりなく確認済みである。捨てると、人は同じ
item をもう一度確認することになる。割り込みで中断したときにそこまでの記録を残すことと揃う。

`verify` の例外をビューアの失敗に限るのは、写した契約テストが確かめているのがビューアの失敗だけだからである。

`model` は、2 つのファイルの差分を両方調べてから書く。途中で失敗しても、もう一度 `model` を実行すれば、違うファイルだけが
書かれる。

## 棄却した代替案

### 期待を読み替え、それまでの記録も書かずに exit code 2 で終わる

人の確認の手間を捨てることになる。割り込みでは残すのに失敗では捨てるという差も生まれる。

### 選ぶ画面とエディタの失敗も、同じ例外にする

写した契約テストに無い挙動で、確かめる期待が無い。

### 書き込みに失敗したら、先に書いたファイルを元に戻す

戻す処理が増え、その処理も失敗しうる。
