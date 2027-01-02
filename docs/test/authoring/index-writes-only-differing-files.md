---
id: "TC-853582fb-2cd3-4583-b516-1fa848b0f971"
type: test_condition
name: "index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない"
description: "index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない"
status: stable
mitigates:
  - "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:52+09:00"
---

# index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない

## 検証のテーマ

`--check` の無い `index` が、生成する `index.md` ごとに、無いファイルを書いて `add` の item にし、生成した内容と違う
ファイルを書き直して `modify` の item にし、同じ内容のファイルを書かずに item にもしないことを確かめる。書かないことは、
ファイルの更新時刻が変わらないことで見る。どの
`index.md` も生成した内容と同じなら、何も書かずに text 出力が `No findings.` の 1 行になることも確かめる。
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md) が
`index` を index.md の生成とし、違うファイルだけを書くことは
[index は設定と読み込んだ item から index.md の内容を組み立て、違うファイルだけを書くか、--check で差分と残ったファイルを報告する](../../design/index-files-assembled-from-config-and-loaded-items.md)
が定める。

拾う失敗の向きは [index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) のうち、`--check` の無い `index` が
生成した内容と同じ `index.md` も書き、加えていない変更を `changes[]` で報告する向きである。`--check` の差分の報告は
[index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる](index-check-detects-diff-from-committed-file.md)
が確かめるので、ここでは `--check` の無い実行だけを扱う。

fixture では、1 度生成したあとに一部の `index.md` を書き換え、一部を消してから、もう 1 度生成する。ファイルの 3 つの
状態（無い・生成した内容と違う・同じ）が 1 つの実行で揃う。

既にある `index.md` を読めないときは 1 本も書かずに exit code 2 で終わることと、書けない `index.md` があるときは
そこで止まり、それより前に書いたファイルを残して exit code 2 で終わることは、別の実行で確かめる。読めない `index.md` は、
同じ名前のディレクトリにする。どちらの
実行でも、問題のファイルより前に書く順に、無いか生成した内容と違う `index.md` を置き、前者ではそれが書かれず、
後者では書かれて残ることを見る。後者では、問題のファイルより後に書く順にも、無いか生成した内容と違う `index.md` を置き、
それが書かれないことを見る。この終わり方は
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
が定める。問題のファイルの状態と置く順で合否が決まるので、因子の表に起こさず、テスト設計を持たない。
