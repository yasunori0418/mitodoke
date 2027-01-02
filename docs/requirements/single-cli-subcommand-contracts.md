---
id: "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
type: requirement
name: "1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める"
description: "mitodoke は文書の検査・起票・生成を 1 つの CLI のサブコマンドとして持ち、サブコマンドごとに入力・出力・exit code を定める"
section: product-scope
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:41:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:46:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:15+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:51+09:00"
---
# 1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める

## 仕様

mitodoke の機能は、1 つの CLI のサブコマンドとして提供する。文書の契約ごとの検査、item の
起票、index.md などの派生するファイルの生成は、どれも同じ CLI の中にあり、同じモデル・設定・
frontmatter を 1 か所で読む。

検査・起票・生成を、別の実行ファイルや shell script として CLI の外に置かない。CLI が実行中に呼ぶ外部の
プロセスは、次のものだけにする。

- git
- 設定ファイルに書かれたコマンド（人の識別子を取るコマンド、テスト資産を列挙するコマンド、`verify` の
  ビューアとエディタ）

sara は crate として組み込み、sara の CLI は呼ばない。sara の CLI を mitodoke と一緒に配ることは、実行中に
呼ぶこととは別で、この要件では定めない。

各サブコマンドは、受け取る入力・出す出力・exit code を定める。利用者と CI は、この取り決めを
頼りにサブコマンドを外から組み合わせる。サブコマンドの分け方と名前、出力の形は、それぞれの要件が
定める。exit code は、次の節の共通の規則に従う。

### exit code の共通の規則

exit code は、すべてのサブコマンドに共通の 1 つの規則に従う。

- 0 は、該当なしか、書き込みの成功か、使い方の表示である
- 1 を返すのは 3 つの場合だけである。`gap` と `fresh` に該当があるとき、`check` に失敗の強さの指摘か
  読み飛ばしがあるとき、`index` と `model` の `--check` に差分があるとき。`fresh` の見直しの候補は、該当に数えない
- 2 は入力や環境の誤りで、検査や報告の結果を出さず、ファイルを書かずに終わる。`--json` のときは、誤りを
  載せたエンベロープを出す。拒んだ起票と記録、設定の誤り、読むべきファイルが無いこと、テスト資産の一覧を
  作れないこと、基準のリビジョンを解決できないこと、基準の側の内容を読めないことを含む
- 未知のオプション、余分な引数、足りない引数、値の無いオプションは、入力の誤りとして 2 で終わる
- 2 で終わるときの診断の文は、原因になった入力を名指す。名指すのは、オプションの名前、環境変数の名前、
  ファイルのパス、ref である
- `verify` の対話を始めたあとに、ビューア、エディタ、入力の読み取り、`verified` の書き込み、コミットのどれかが
  失敗したときは、それまでの記録を残してコミットし、2 で終わる。`model` の書き込みが途中で失敗したときは、
  先に書いたファイルを残して 2 で終わる。`index` も同じにする。`new` の書き込みが途中で失敗したときは、
  書きかけのファイルを消さずに 2 で終わる。「ファイルを書かずに終わる」の例外は、この 4 つだけである。
  `mitodoke verify <item>` の失敗は例外に加えず、コミットに失敗したときは、書いたファイルを元の内容に戻して 2 で終わる。
  元の内容に戻す書き込みも失敗したときは、コミットの失敗でも中断でも、戻せなかったファイルのパスを診断に出して 2 で終わる。
  コミットの git が 130 か SIGINT で終わったときの扱いは、下の項が定める
- 130 は、`verify` を人が割り込みで中断したときである。中断とするのは、対話の入力待ちに SIGINT を受けたときと、
  ビューアかエディタが 130 か SIGINT で終わったときと、`mitodoke verify <item>` のコミットの git が 130 か SIGINT で終わり、
  未コミットの変更が残ったときの 3 つである。対話では、そこまでの記録を残してコミットする。対話の中断のあとの
  コミットに失敗したときは 2 で終わる。`mitodoke verify <item>` では、エディタの中断なら何も書かずに終わり、
  コミットの中断なら書いたファイルを元の内容に戻して終わる
- `mitodoke verify <item>` は、記録を書く直前（`-e` ではエディタを開く直前）までは SIGINT を既定の動作のままにし、何も
  書かずにその場で終わる。この終わり方は、上の中断に数えない
- `mitodoke verify <item>` が記録を書く直前（`-e` ではエディタを開く直前）に SIGINT を受け始めたあとと、対話のビューアか
  エディタかコミットの実行中は、SIGINT を受けても `mitodoke` は終わらない。ビューアかエディタが 0 で終われば続け、130 か SIGINT で終われば中断とし、ほかの終わり方と起動の失敗は
  失敗とする
- コミットの git が 130 か SIGINT で終わったときは、対象のファイルに未コミットの変更があるかを git でもう一度調べる。無ければ
  コミットは済んでいるので、`mitodoke verify <item>` では成功として 0 で終わり、対話ではコミットの失敗に数えない。
  あれば、`mitodoke verify <item>` では中断とし、対話ではコミットの失敗に数える。調べ直しの git が失敗したときは、
  どちらの実行でもコミットの失敗と同じに扱う
- どのサブコマンドも `--help` を受け付ける。短い形は `-h` である。`--help` は使い方を標準出力に出して 0 で
  終わる。設定ファイルもグラフも読まず、ほかの入力が欠けていても誤りにしない。`--help` と引数の誤りは、引数を
  左から読んで先に現れたほうで決まる
- ほかの要件が「拒む」「エラーで終わる」と書く終わり方は、どれも exit code 2 である
- `--check` の無い `init`・`new`・`index`・`model`・`verify`・`keep` と、`matrix`・`export` は 1 を返さない
- `check` のほかのサブコマンドが item か対の JSON を読めないときは 2 で終わる。`check` では、読み飛ばされた
  item を専用のコードの `status` が failed の item で、作業ツリーの側の読めない対の JSON を構造の契約の違反として報告する。
  `check` の exit code は、次のとおりである
  - 読み飛ばしは強さの設定に依らず 1
  - 作業ツリーの側の読めない対の JSON は既定の強さで 1。設定で報告に下げると、この違反だけでは 1 を返さない
  - generated の更新漏れの検査で、基準の側の対の JSON か item を読めないときは、強さの設定に依らず 2

2 に当たる誤りの個別の規則は、その入力を定める要件が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ](../adr/subcommands-held-inside-one-cli.md)
- [サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする](../adr/subcommands-define-inputs-outputs-and-exit-codes.md)
- [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](../adr/external-processes-limited-to-git-and-configured-commands.md)
- [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](../adr/exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)
- [未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](../adr/argument-errors-exit-as-input-errors.md)
- [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](../adr/input-error-diagnostics-name-the-cause.md)
- [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](../adr/written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
- [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](../adr/interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [引数の読み取りに usage-rs を使う](../adr/arguments-parsed-by-usage-rs.md)
- [使い方の表示と引数の誤りは先に現れたほうで決め、使い方の表示が決めた実行は --json があっても使い方だけを出す](../adr/help-or-argument-error-decided-by-first-occurrence.md)
