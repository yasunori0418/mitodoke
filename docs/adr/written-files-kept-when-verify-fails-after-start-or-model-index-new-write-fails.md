---
id: "ADR-6d99f450-193c-48db-a6c6-3373f96b3f58"
type: adr
name: "verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える"
description: "verify の対話を始めたあとの失敗ではそれまでの記録を、model と index の書き込みの途中の失敗では先に書いたファイルを、new の書き込みの途中の失敗では書きかけのファイルを、item を渡した verify で元の内容に戻せなかったときは書いた記録を残して exit code 2 で終わる。exit code 2 はファイルを書かずに終わるという共通の規則の例外を、この 5 つだけにする。"
section: product-scope
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-2689b076-ee89-43e6-9459-f4fc82adc8a5"
references:
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
  - "ADR-85c27fec-1083-493d-b8f2-c85e44068edc"
  - "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
  - "ADR-b296ce96-ec43-4144-8769-5ca3eee41058"
  - "ADR-7487ca4d-c1de-4240-b17c-a48cbb04323a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:51:26+09:00"
---
# verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える

- ステータス: stable
- 日付: 2026-12-31
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md), [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](model-writes-only-differing-files-and-reports-outdated-file.md), [index は生成した内容と違う index.md だけを書き、書いたファイルだけを結果に並べる](index-writes-only-differing-files.md), [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](new-writes-item-through-sara-core-init-with-runtime-template.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。verify のビューアの失敗と model・index・new の書き込みの失敗の 4 つを例外にした ADR を書き直した。item を渡した実行で元の内容に戻せなかったときの扱いは、計画の実行中の裁定（2027-01-01）で確定

## 背景

exit code の共通の規則は、2 を入力や環境の誤りとし、検査や報告の結果を出さず、ファイルを書かずに終わると定める
（[exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)）。
`verify` の対話は、始めたあとに、ビューア、エディタ、入力の読み取り、`verified` の書き込み、コミットのどれでも失敗しうる。
`index` と `model` は複数のファイルを書き、`new` は item のファイルを書く途中で失敗しうる。どれを規則の例外にするかを
決める必要があった。

## 決定

exit code の共通の規則に、次の文を書く。

- `verify` の対話を始めたあとに、ビューア、エディタ、入力の読み取り、`verified` の書き込み、コミットのどれかが失敗したときは、それまでの記録を残してコミットし、2 で終わる
- `model` と `index` の書き込みが途中で失敗したときは、先に書いたファイルを残して 2 で終わる
- `new` の書き込みが途中で失敗したときは、書きかけのファイルを消さずに 2 で終わる
- `mitodoke verify <item>` で、書いたファイルを元の内容に戻す書き込みが失敗したときは、書いた記録が残ったまま 2 で終わる
- 「ファイルを書かずに終わる」の例外は、この 5 つだけである

エディタが失敗した item は、記録に含めない。`mitodoke verify <item>` のほかの失敗は、書かないか元の内容に戻すので、例外に加えない。
元の内容に戻せなかった場合は、この ADR の名前が挙げる場合のほかに加える例外である。コミットに失敗したファイルの扱いは
[verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
が決める。

## 根拠

- 人がそれまでに確認して記録した item は、そのあとの失敗と関わりなく確認済みである。捨てると、人は同じ item をもう一度確認することになる。この理由は、失敗したのがビューアでもエディタでも変わらず、割り込みで中断したときに記録を残すこととも揃う
- `model` と `index` は、ファイルの差分をすべて調べてから書く。途中で失敗しても、もう一度実行すれば、違うファイルだけが書かれる
- `new` が書きかけのファイルを消さないのは、出力先に何も無いことを確かめてから書くまでの間に現れた他人のファイルを消さないためである
- 元の内容に戻せなかったときは、記録が未コミットのまま作業ツリーに残る。2 で終われば、人の対処が要ることを、呼び出す側へ exit code で伝えられる

## 棄却した代替案

### `verify` の例外を、ビューアの失敗に限る

エディタやコミットの失敗で、人がそれまでに確認した手間が捨てられる。

### エディタが失敗した item も記録に含める

人が書こうとしたコメントの抜けたコミットができる。

### `new` の書き込みが失敗したら、出力先のファイルを消す

sara-core が既にあったファイルを読んで失敗した場合と見分けられず、確かめてから書くまでの間に現れた他人の
ファイルを消しうる。
