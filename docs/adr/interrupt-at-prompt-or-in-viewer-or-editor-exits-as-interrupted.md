---
id: "ADR-85c27fec-1083-493d-b8f2-c85e44068edc"
type: adr
name: "verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える"
description: "verify は、対話の入力待ちに SIGINT を受けたときと、ビューアかエディタが 130 か SIGINT で終わったときと、item を渡した実行のコミットの git が 130 か SIGINT で終わってコミットが済んでいなかったときに、exit code 130 で終わる。対話ではそこまでの記録を残し、item を渡した実行では記録を残さない。ビューア・エディタ・コミットの git の実行中の SIGINT では終わらない。"
section: product-scope
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-5bebc025-b9e6-4ae3-a8ed-7319168c1923"
references:
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
  - "ADR-8bf88bd6-6fc4-4569-9152-a5a133932d50"
  - "ADR-ad38c186-5707-41a2-a2d6-3605ae591b1e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:46:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:11+09:00"
---
# verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える

- ステータス: stable
- 日付: 2026-12-31
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md), [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。人の割り込みで中断したときに割り込みを表す exit code で終える ADR を書き直した。item を渡した実行のコミットの割り込みと、item を渡した実行が SIGINT を受け始める時点は、計画の実行中の裁定（2027-01-01）で確定

## 背景

exit code の共通の規則は 0・1・2 の意味を定め、人が割り込みで止めたときの exit code を別に決めることにしている
（[exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)）。
割り込みは、`verify` の対話の入力待ちのほか、ビューアかエディタを開いている間にも、コミットの git の実行中にも起きる。
端末の Ctrl-C は、`mitodoke` と、起動したビューア・エディタ・git の両方に SIGINT を届ける。どの割り込みを中断とみなすかを決める必要があった。

## 決定

exit code の共通の規則に、130 を `verify` の中断として書く。中断とするのは、次の 3 つである。

- 対話の入力待ちに SIGINT を受けたとき。端末のキー操作でも、外から送られた信号でも同じにする
- ビューアかエディタが割り込みで終わったとき。終わり方の見分け方は、下の表のとおりとする
- `mitodoke verify <item>` のコミットの git が 130 か SIGINT で終わり、コミットが済んでいなかったとき

対話の中断では、そこまでの記録を残してコミットし、130 で終わる。コミットに失敗したときの exit code は
[verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
が決める。対話のコミットの git が 130 か SIGINT で終わったときの扱いと、コミットが済んでいたかの確かめ方も、同じ ADR が決める。

`mitodoke verify <item> -e` のエディタでの中断では、何も書かずに 130 で終わる
（[verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md)）。
`mitodoke verify <item>` のコミットでの中断では、書いたファイルを元の内容に戻して 130 で終わる。元の内容に戻す書き込みが
失敗したときは 130 にせず、扱いは上のコミットの ADR が決める。どちらの中断でも、`--json` では
[results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md)
が決める中断の形のエンベロープを出す。

ビューアかエディタの実行中に SIGINT を受けても、`mitodoke` は終わらない。続けるかは、ビューアかエディタの終わり方で決める。

| ビューアかエディタの終わり方 | `verify` の扱い |
|---|---|
| exit code 0 | 続ける |
| exit code 130 か SIGINT | 中断 |
| ほかの終わり方と、起動の失敗 | 失敗（exit code 2） |

コミットの git の実行中に SIGINT を受けても、`mitodoke` は終わらない。

`mitodoke verify <item>` が SIGINT を受け始めるのは、記録を書く直前からとする。`-e` を渡したときは、エディタを開く直前からとする。

- 受け始める前は、SIGINT を既定の動作のままにする。`mitodoke` は何も書かずにその場で終わり、`--json` でもエンベロープを出さない
- 受け始めたあとは、`-e` を渡さないときでも、SIGINT では終わらない

## 根拠

- 130 は、端末の割り込みで終わったプロセスの慣用の値である。呼び出す側は、人が止めた実行と、入力や環境の誤りで止まった実行と、最後まで終えた実行を見分けられる
- 人がそれまでに確認して記録した item は、割り込みと関わりなく確認済みである。捨てると、人は同じ item をもう一度確認することになる
- ビューアやエディタは、Ctrl-C を自分の操作に使い、終わらずに続けることがある。子の終わり方で決めれば、人がその操作をしただけで対話を止めない
- `mitodoke verify <item>` のコミットの中断は、エディタの割り込みで何も書かずに 130 で終わる規則と揃う。130 か SIGINT で終わったことを割り込みと読む点も同じなので、子の終わり方の読み方が 1 つで済む。ファイルを元の内容に戻すので作業ツリーに何も残らず、人が止めたことをそのまま伝えられる
- 対話でコミットに失敗したときが 130 でなく 2 なのは、未コミットの記録が残るからである。`mitodoke verify <item>` の中断では残らない。元の内容に戻せずに記録が残ったときは、対話と同じ考え方で 2 にする
- `mitodoke verify <item>` が記録を書く直前まで SIGINT を既定の動作のままにすれば、確認の問いを読んで記録しないと決めた人が、Ctrl-C で止められる。書く前なので、何も残らない

## 棄却した代替案

### 中断も exit code 2 にする

2 は入力や環境の誤りである。人が自分で止めたことを、誤りとして扱うことになる。`mitodoke verify <item>` のコミットの中断でも、
人が止めたことが呼び出す側に伝わらない。

### `mitodoke verify <item>` で、コミットの実行中の SIGINT を受けずに `mitodoke` も終わる

記録が未コミットのまま残り、次の実行が未コミットの変更で拒まれる。

### `mitodoke verify <item>` で、起動の直後から SIGINT を受ける

記録を書く前の Ctrl-C が効かず、そのまま記録してコミットする。

### `mitodoke verify <item>` で、記録を書く前の SIGINT も受け、次の区切りで exit code 130 で終わる

処理の各段で、SIGINT を受けたかを確かめる実装が要る。

### 中断も exit code 0 にする

最後まで終えた実行と、割り込みで残りを見ずに止めた実行を、exit code で見分けられなくなる。
