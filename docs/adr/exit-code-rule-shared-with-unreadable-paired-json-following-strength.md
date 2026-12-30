---
id: "ADR-d0a74e83-22db-488d-9e8a-cd2f79e3226c"
type: adr
name: "exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる"
description: "exit code の 0・1・2 の意味と 1 を返す場合と --help の扱いを、すべてのサブコマンドに共通の 1 つの規則として要件 1 本に置き、check では読み飛ばしを強さの設定に依らず 1、読めない対の JSON を既定の強さで 1 とする。"
section: product-scope
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-129503e0-8fb2-4f7b-a136-c608ee69f57a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:13+09:00"
---
# exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、読めない対の JSON の exit code は強さの設定に従わせる

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `check` は、読めない対の JSON を構造の契約の違反として報告し、強さの設定に従わせる → 作業ツリーの側に限り、基準の側は 2 で終える決定に変えて [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)
> - 2 は入力や環境の誤りで、結果を出さず、ファイルを書かずに終わる → 当たる誤りに、基準の側の内容を読めないことを加える決定に変えて [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)
> - そのほかの決定のすべて（規則を要件 1 本に書くこと、0 と 1 の意味、`--help` の扱い、「拒む」と書いた要件、1 を返さないサブコマンド、読み飛ばし、2 に当たる誤りの個別の規則の置き場所） → [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする](subcommands-define-inputs-outputs-and-exit-codes.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、使い方の表示を成功として扱う ADR を書き直した

## 背景

exit code の 0・1・2 の意味と 1 を返す場合と `--help` の扱いは、要件 `single-cli-subcommand-contracts` に、すべての
サブコマンドに共通の 1 つの規則として置いてある。この規則は、`check` が読み飛ばされた item と読めない対の JSON を
報告する実行を、どちらも exit code 1 と書いていた。

読み飛ばしは読み込みの前提で、強さの設定の対象にしない。読めない対の JSON は構造の契約の違反で、設定で報告に
下げられる。同じ規則は、`check` が 1 を返すのを、失敗の強さの指摘か読み飛ばしがあるときに限っている。読めない対の JSON を
報告に下げた設定では、「どちらも 1」の文が成り立たない。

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
- `check` のほかのサブコマンドが item か対の JSON を読めないときは 2 で終わる
- `check` では、読み飛ばされた item を専用のコードの failed の item で報告する。読み飛ばしは、強さの設定に依らず 1 である
- `check` では、読めない対の JSON を構造の契約の違反として報告する。読めない対の JSON は、既定の強さで 1 である。設定で
  報告に下げると、この違反だけでは 1 を返さない

2 に当たる誤りは種類だけを並べ、個別の規則は、それぞれの入力を定める要件に任せる。「拒む」とだけ書いた
要件は、この規則のためには編集しない。2 の「ファイルを書かずに終わる」の例外と、割り込みの exit code は、
[verify の対話の途中でビューアが失敗したときと、model・index・new の書き込みが途中で失敗したときは、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-viewer-or-model-index-new-write-fails.md) と [人の割り込みで中断したときは、そこまでの記録を残し、割り込みを表す exit code で終える](interrupt-keeps-records-and-exits-as-interrupted.md) が決める。
引数の誤りの扱いと診断の文の名指しは、[未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](argument-errors-exit-as-input-errors.md) と [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](input-error-diagnostics-name-the-cause.md) が決める。

## 根拠

サブコマンドごとの要件に同じ文を書くと、いまある要件とこれから起こす要件に文が散り、サブコマンドの間で
exit code の意味が食い違いやすくなる。1 か所に置けば、食い違いを見つける場所も 1 つで済む。

読み飛ばしと読めない対の JSON を分けて書けば、`check` が 1 を返す場合を限った文と、対の JSON の違反の強さを設定で
変えられることの両方に合う。

起票と記録の拒否を 2 にするのは、1 の該当がエンベロープの中で failed の item として表されるからである。
拒んだ起票を 1 にすると、書かなかったファイルを item にすることになる。

入力や環境の誤りで止めるのは、
[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
と同じ理由による。誤った前提で続けると、結果が適用先に合っているかを、結果を読む側が見分けられない。

「拒む」とだけ書いた要件を編集しないのは、全体の規則の側の 1 文で意味が決まるからである。編集すると、
それらの要件のすべてが再確認待ちの起点になり、確認が増える。

`--help` を要件に書くのは、書かないと `--help` の exit code が要件から決まらず、写した契約テストの期待だけで
製品の挙動が決まるからである。

## 棄却した代替案

### 読み飛ばしと読めない対の JSON を、どちらも 1 と書いたままにする

強さの設定で成り立たなくなる文が、要件と ADR に残る。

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
