---
id: "ADR-129503e0-8fb2-4f7b-a136-c608ee69f57a"
type: adr
name: "exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、使い方の表示を成功として扱う"
description: "exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則として要件 1 本に置き、0 の意味に使い方の表示を含めて、どのサブコマンドも --help で使い方を出して exit code 0 で終わるようにする。"
section: product-scope
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-1065ece6-cd52-44a6-865c-184a064c7250"
  - "ADR-2a2d9fd1-b21d-4a6b-a070-c0fb909224cb"
  - "ADR-941d3900-029c-4806-bac8-79ae5e9df389"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:00:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:31+09:00"
---
# exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、使い方の表示を成功として扱う

> **廃止（2026-12-25）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - exit code の全体の規則を、要件 1 本に、すべてのサブコマンドに共通の規則として書く → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - 0・1・2 の意味と、1 を返す 3 つの場合と、1 を返さないサブコマンド → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - どのサブコマンドも `--help` を受け付け、使い方を出して 0 で終わる → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - ほかの要件が「拒む」「エラーで終わる」と書く終わり方は 2 である → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - `check` のほかのサブコマンドが item か対の JSON を読めないときは 2 で終わる → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - `check` は、読み飛ばされた item を専用のコードの failed の item で報告し、1 で終わる → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - `check` は、読めない対の JSON を構造の契約の違反として報告し、1 で終わる → 既定の強さでは 1 とし、強さの設定に従わせる決定に変えて [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)
> - 2 に当たる誤りは種類だけを並べ、「拒む」とだけ書いた要件は編集しない → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる](exit-code-rule-shared-with-unreadable-paired-json-following-strength.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則にする](exit-codes-shared-by-all-subcommands.md), [サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする](subcommands-define-inputs-outputs-and-exit-codes.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則にする ADR を書き直した

## 背景

exit code の 0・1・2 の意味と 1 を返す場合は、要件 `single-cli-subcommand-contracts` に、すべての
サブコマンドに共通の 1 つの規則として置いてある。この規則は、0 を「該当なしか、書き込みの成功」とだけ
書いていた。

写した契約テストは、いくつかのサブコマンドで `--help` が exit code 0 で終わることを確かめている。
`--help` を受け付けるかと、そのときの exit code を定める要件は無かった。

## 決定

exit code の全体の規則を、要件 `single-cli-subcommand-contracts` の 1 本に、すべてのサブコマンドに共通の
規則として書く。規則は次のとおりである。

- 0 は、該当なしか、書き込みの成功か、使い方の表示である
- 1 を返すのは 3 つの場合だけである。`gap` と `fresh` に該当があるとき、`check` に失敗の強さの指摘か
  読み飛ばしがあるとき、`index` と `model` の `--check` に差分があるとき
- 2 は入力や環境の誤りで、検査や報告の結果を出さず、ファイルを書かずに終わる。`--json` のときは、誤りを
  載せたエンベロープを出す。拒んだ起票と記録、設定の誤り、読むべきファイルが無いこと、テスト資産の一覧を
  作れないこと、基準のリビジョンを解決できないことを含む
- どのサブコマンドも `--help` を受け付ける。`--help` は使い方を標準出力に出して 0 で終わる。設定ファイルも
  グラフも読まず、ほかの入力が欠けていても誤りにしない。使い方の文面は定めない
- ほかの要件が「拒む」「エラーで終わる」と書く終わり方は、どれも exit code 2 である
- `--check` の無い `init`・`new`・`index`・`model`・`verify` と、`matrix`・`export` は 1 を返さない
- `check` のほかのサブコマンドが item か対の JSON を読めないときは 2 で終わる。`check` では、読み飛ばされた
  item を専用のコードの failed の item で、読めない対の JSON を構造の契約の違反として報告する（どちらも 1）

2 に当たる誤りは種類だけを並べ、個別の規則は、それぞれの入力を定める要件に任せる。「拒む」とだけ書いた
要件は、この規則のためには編集しない。2 の「ファイルを書かずに終わる」の例外と、割り込みの exit code は、
[verify の対話の途中でビューアが失敗したときと、model の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-write-fails.md) と [人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える](interrupt-keeps-records-and-exits-as-interrupted.md) が決める。
引数の誤りの扱いと診断の文の名指しは、[未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](argument-errors-exit-as-input-errors.md) と [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](input-error-diagnostics-name-the-cause.md) が決める。

## 根拠

サブコマンドごとの要件に同じ文を書くと、いまある要件とこれから起こす要件に文が散り、サブコマンドの間で
exit code の意味が食い違いやすくなる。1 か所に置けば、食い違いを見つける場所も 1 つで済む。

起票と記録の拒否を 2 にするのは、1 の該当がエンベロープの中で failed の item として表されるからである。
拒んだ起票を 1 にすると、書かなかったファイルを item にすることになる。

入力や環境の誤りで止めるのは、
[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
と同じ理由による。誤った前提で続けると、結果が適用先に合っているかを、結果を読む側が見分けられない。

「拒む」とだけ書いた要件を編集しないのは、全体の規則の側の 1 文で意味が決まるからである。編集すると、
それらの要件のすべてが再確認待ちの起点になり、確認が増える。

`--help` を要件に書くのは、書かないと `--help` の exit code が要件から決まらず、写した契約テストの期待だけで
製品の挙動が決まるからである。`--help` と 0 の意味の直しは 1 つの決定にした。`--help` を覆すと、0 の意味に
使い方の表示を含める直しが意味を失う。

## 棄却した代替案

### サブコマンドごとの要件に、exit code と `--help` をそれぞれ書く

同じ文が 10 本前後の要件に散り、サブコマンドの間で文面と exit code の意味が食い違う懸念を増やす。

### 起票と記録の拒否を 1（該当あり）にする

1 の該当は failed の item で表すと要件が決めている。書かなかったファイルを item にすることになり、意味が
合わない。

### 「拒む」とだけ書いた要件の本文に、全体の規則へのリンクを書き加える

読む人は辿りやすくなる。しかし、それらの要件のすべてが再確認待ちの起点になり、それを `threatens` する
risk と test_condition の確認が増える。意味は全体の規則だけで決まるので、増える確認に見合わない。

### `--help` は包括の定めで足りるとして、書かない

`--help` の exit code が要件から決まらないまま、写した契約テストの期待だけで製品の挙動が決まる。
