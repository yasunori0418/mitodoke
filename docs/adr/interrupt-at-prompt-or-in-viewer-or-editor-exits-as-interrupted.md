---
id: "ADR-85c27fec-1083-493d-b8f2-c85e44068edc"
type: adr
name: "verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことを中断とし、割り込みを表す exit code で終える"
description: "verify は、対話の入力待ちに SIGINT を受けたときと、ビューアかエディタが 130 か SIGINT で終わったときに exit code 130 で終わる。対話ではそこまでの記録を残し、item を渡した実行では何も書かない。ビューアとエディタの実行中の SIGINT では終わらない。"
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
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:34:29+09:00"
---
# verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことを中断とし、割り込みを表す exit code で終える

- ステータス: stable
- 日付: 2026-12-31
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。人の割り込みで中断したときに割り込みを表す exit code で終える ADR を書き直した

## 背景

exit code の共通の規則は 0・1・2 の意味を定め、人が割り込みで止めたときの exit code を別に決めることにしている
（[exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)）。
割り込みは、`verify` の対話の入力待ちのほか、ビューアかエディタを開いている間にも起きる。端末の Ctrl-C は、`mitodoke` と、
起動したビューアやエディタの両方に SIGINT を届ける。どの割り込みを中断とみなすかを決める必要があった。

## 決定

exit code の共通の規則に、130 を `verify` の中断として書く。中断とするのは、次の 2 つである。

- 対話の入力待ちに SIGINT を受けたとき。端末のキー操作でも、外から送られた信号でも同じにする
- ビューアかエディタが割り込みで終わったとき。終わり方の見分け方は、下の表のとおりとする

対話の中断では、そこまでの記録を残してコミットし、130 で終わる。コミットに失敗したときの exit code は
[verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
が決める。`mitodoke verify <item> -e` のエディタでの中断では、
何も書かずに 130 で終わる
（[verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md)）。

ビューアかエディタの実行中に SIGINT を受けても、`mitodoke` は終わらない。続けるかは、ビューアかエディタの終わり方で決める。

| ビューアかエディタの終わり方 | `verify` の扱い |
|---|---|
| exit code 0 | 続ける |
| exit code 130 か SIGINT | 中断 |
| ほかの終わり方と、起動の失敗 | 失敗（exit code 2） |

## 根拠

- 130 は、端末の割り込みで終わったプロセスの慣用の値である。呼び出す側は、人が止めた実行と、入力や環境の誤りで止まった実行と、最後まで終えた実行を見分けられる
- 人がそれまでに確認して記録した item は、割り込みと関わりなく確認済みである。捨てると、人は同じ item をもう一度確認することになる
- ビューアやエディタは、Ctrl-C を自分の操作に使い、終わらずに続けることがある。子の終わり方で決めれば、人がその操作をしただけで対話を止めない

## 棄却した代替案

### 中断も exit code 2 にする

2 は入力や環境の誤りである。人が自分で止めたことを、誤りとして扱うことになる。

### 中断も exit code 0 にする

最後まで終えた実行と、割り込みで残りを見ずに止めた実行を、exit code で見分けられなくなる。
