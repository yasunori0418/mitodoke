---
id: "RISK-ee97fa9f-4bf7-453f-8167-a97062282a62"
type: risk
name: "読み込みの前提が成り立たない欠けたグラフや、読み込みが返したのと違う item の集合のまま、検査や書き込みを続ける"
description: "読み込みの前提が成り立たない欠けたグラフや、読み込みが返したのと違う item の集合のまま、検査や書き込みを続ける"
likelihood: high
impact: medium
level: high
quality_characteristic: reliability
section: foundation
status: stable
threatens:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:42:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:53:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:22:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:16+09:00"
---
# 読み込みの前提が成り立たない欠けたグラフや、読み込みが返したのと違う item の集合のまま、検査や書き込みを続ける

## リスク

sara-core の読み込みがファイルを読み飛ばしたこと（scan warning）、モデルを読めないこと、ドキュメントグラフが
構造の契約の「`sara check`」の項目に違反していることを見逃し、欠けたドキュメントグラフを完全なものとして扱う
懸念である。sara-core の読み込みが item として返したファイルと違う集合を item にする懸念も含む。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md)
は、これらを検査ではなく読み込みの前提として扱うことと、item を読み込みが返したファイルとすることを求める。
失敗の向きは次の 6 つある。

- `check` が読み飛ばしを failed の item にせず、exit code 0 で終わる
- `new`・`index`・`gap`・`fresh`・`matrix`・`verify`・`export` が exit code 2 で止まらず、欠けたグラフで
  報告を出すか、`new` と `verify` が書き込む
- `gap`・`fresh`・`verify` が、構造の契約の「`sara check`」の項目に違反したグラフで exit code 2 で止まらず、
  欠けた結果を出すか、`verify` が書き込む
- モデルを読めないときに組み込みの型へ戻り、適用先の独自の定義を無視して検査する
- item が 0 件のグラフを誤りか該当にして、exit code 0 以外で終わる
- sara-core の読み込みが item として返したファイルと違う集合を item にする。自分でディレクトリを走査して
  frontmatter の無い文書を item に数えるか、返されたファイルを落とす

最も重い向きは、欠けたグラフのまま `new` と `verify` が書き込む向きで、この risk はこの向きで採点する。
読み飛ばされたファイルは item の集合から黙って消えるので、つながりの欠けも再確認待ちも少なく出るだけで、
誤りとしては目に見えない。

[ドキュメントグラフの読み込みを 1 つの結果にまとめる](../design/unified-graph-loading.md) への辺は、
読み飛ばしを失敗にする判定を、読み込みを 1 つにまとめるモジュールの 1 か所に置く設計に固有の面を指す。
この判定がそのモジュールから漏れると、それを経由しないサブコマンドだけが読み飛ばしを見逃す。サブコマンド
ごとに判定を持つ設計へ差し替えれば、この面は消え、代わりに判定の書き漏らしという別の懸念になる。

## 実現性

likelihood は high とした。変わりやすさは高い。扱いが `check` とほかの 7 つのサブコマンドで分かれ、
書き込む 2 つのサブコマンドには拒む規則が加わり、`init` と `model` は対象から外れるので、分岐が多い。
構造の契約の「`sara check`」の項目の違反は `gap`・`fresh`・`verify` だけを止めるので、分岐がさらに増える。
見逃しやすさも高い。写した契約テスト（`dev/tests/` の shell script）は、壊れた参照を持つグラフで
`gap`・`fresh`・`verify` が止まることを確かめるが、読み飛ばしとモデルを読めない場合はどれも確かめていない。

impact は medium とした。欠けたグラフで書いた item や報告は誤っているが、読み飛ばしの原因を直して
再実行すれば回復できる。書き込まれた item も git の差分に残るので、取り消せる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
