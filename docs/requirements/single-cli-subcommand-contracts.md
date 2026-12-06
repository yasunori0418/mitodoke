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
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:41:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:46:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:39+09:00"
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

- 0 は、該当なしか、書き込みの成功である
- 1 を返すのは 3 つの場合だけである。`gap` と `fresh` に該当があるとき、`check` に失敗の強さの指摘か
  読み飛ばしがあるとき、`index` と `model` の `--check` に差分があるとき
- 2 は入力や環境の誤りで、検査や報告の結果を出さず、ファイルを書かずに終わる。`--json` のときは、誤りを
  載せたエンベロープを出す。拒んだ起票と記録、設定の誤り、読むべきファイルが無いこと、テスト資産の一覧を
  作れないこと、基準のリビジョンを解決できないことを含む
- ほかの要件が「拒む」「エラーで終わる」と書く終わり方は、どれも exit code 2 である
- `--check` の無い `init`・`new`・`index`・`model`・`verify` と、`matrix`・`export` は 1 を返さない
- `check` のほかのサブコマンドが item か対の JSON を読めないときは 2 で終わる。`check` では、読み飛ばされた
  item を専用のコードの `status` が failed の item で、読めない対の JSON を構造の契約の違反として報告する
  （どちらも 1）

2 に当たる誤りの個別の規則は、その入力を定める要件が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [検査・起票・生成を 1 つの CLI のサブコマンドとして持つ](../adr/single-cli-with-subcommands.md)
- [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](../adr/external-processes-limited-to-git-and-configured-commands.md)
- [exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則にする](../adr/exit-codes-shared-by-all-subcommands.md)
