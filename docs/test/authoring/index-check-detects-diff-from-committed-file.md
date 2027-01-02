---
id: "TC-0dd7b0d1-bc0e-4b31-8fc4-f7846eb7137d"
type: test_condition
name: "index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる"
description: "index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる"
status: stable
mitigates:
  - "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:52:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:13+09:00"
---

# index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる

## 検証のテーマ

`index --check` が、生成した結果とコミットされた `index.md` の差分を該当として報告し、exit code 1 で
終わることを確かめる。生成の対象に無いのに残っている `index.md` も差分として `failed` の item にし、`changes[]` には
並べないことを確かめる。残った `index.md` の item は、差分と同じ `kind` の `outdated_file` で、指摘の文が
`is not a generated file` であることも確かめる。見る範囲は、型ごとの置き場所のディレクトリとテストの置き場所の、どちらも
下のすべての深さで、その外にある `index.md` は差分にしない。残った `index.md` は、
型ごとの置き場所とテストの置き場所のそれぞれで、2 段以上深いサブディレクトリにも置く。置き場所の下に
読めないディレクトリがあれば exit code 2 で終わることも確かめる。そのディレクトリは、item の読み込みの
走査が降りない `.` で始まる名前にする。同じ名前のディレクトリを置いた `index.md` でも exit code 2 で終わることを確かめる。差分が無いときは、該当なしの exit code 0 で終わる。

拾う失敗の向きは、[index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) のうち、[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md) の `index --check` が差分を見逃して exit code 0 で
終わる向きで、生成の対象に無いのに残っている `index.md` を見逃す向きを含む。この risk はこの向きで採点されている。差分の判定は `check` の構造の契約の `index.md` の差分と
共有する。`check` がこの差分を失敗の指摘にすることは
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](../inspection/check-fails-each-structural-contract-violation.md)
が確かめる。残った `index.md` は `--check` の無い実行でも消えないので、`--check` が差分にしなければ残り続ける。

差分の有無、残った `index.md` の有無、残った `index.md` が見る範囲の内か外か、置き場所の下に読めないディレクトリがあるかで合否が決まり、どれも 1 つの fixture の
置き方で決まるので、因子の表に起こさず、テスト設計を持たない。
