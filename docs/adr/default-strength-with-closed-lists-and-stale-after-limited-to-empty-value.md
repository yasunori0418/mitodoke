---
id: "ADR-a17b0757-498f-43a3-9560-0af8ca236247"
type: adr
name: "構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる"
description: "検査の既定の強さを、構造の契約は失敗、つながりの欠けと見直しの義務は CI での報告とし、sara check の項目に含める solution の stale_after の欠けを空の文字列に限って 3 つの分類の列挙を閉じ、どの検査も設定で強さを変えられるようにする。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
supersedes:
  - "ADR-5c5a008d-ab42-49df-b269-0662b7387e4b"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-869eb0c8-d2a2-4e2f-9016-2e9a0c55e627"
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
  - "ADR-bf25a81b-d588-4c7e-9365-fe514ee4d626"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:10+09:00"
---
# 構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [test_case は covers と follows をそれぞれ 1 本以上持つ](test-case-requires-covers-and-follows.md), [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), [sara check を strict モードで回す](sara-check-strict-mode.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、follows の先がすべて deprecated の test_case を含めて列挙を閉じる ADR を書き直した

## 背景

検査には、item の構造が契約に合っているかを見るもの、relation の欠けを見るもの、上流の変更などで人が見直すべき item を
見るものがある。どれを失敗にし、どれを報告に留めるかの既定と、それぞれに当たる検査の列挙を、製品として決めている。

構造の契約の「`sara check`」の項目は、`solution` の `stale_after` の欠けを含むと決めていた。sara-core は、`stale_after` の
キーが無い `solution` を読み飛ばし、値が空の文字列の `solution` だけを必須のフィールドの違反として返す。キーの欠けは
[読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md) の対象で、構造の契約では挙がらない。

## 決定

検査の既定の強さを次のように分け、3 つの分類に当たる検査をそれぞれ次のものとする。

- 構造の契約は失敗にする。構造の契約は、`sara check`（`solution` の `stale_after` が空の文字列であることを含む）、
  frontmatter の形、ID の置き場所、test_case とテスト資産の 1:1、risk の level の導出、supersedes の先が
  deprecated であること、index.md の差分、`test_case` の `covers` と `follows`、宣言の無い frontmatter の
  キー、OKF のキーの形と値、OKF に重ねる制約のうち構造の契約として検査するもの、型と置き場所の一致、
  テスト資産の重複、テスト設計の対の JSON とする
- `stale_after` のキーが無い `solution` は、構造の契約の違反にせず、読み飛ばしとして扱う
- テスト設計の対の JSON の検査は次の 5 つを失敗にする。孤立した JSON（対の `test_condition` が無いか、
  `technique` を持たない）、JSON の欠け（`technique` を持つ `test_condition` に対の JSON が無い）、
  `technique` の不一致、JSON として読めない、Schema に合わない
- つながりの欠けは CI で報告する。つながりの欠けは、covers されない test_condition、mitigates されない
  risk、threatens されない requirement、satisfies されない quality、有効な requirement を持たない有効な
  use_case、親の use_case がすべて deprecated の有効な requirement、`follows` の先の test_plan がすべて
  deprecated の有効な test_case、有効な risk を持たない品質特性とする
- 見直しの義務は CI で報告する。見直しの義務は、上流の変更による再確認待ち、generated の更新漏れ、人の
  確認が無い high の risk、人の確認が無い有効な solution と use_case、stale_after の期限切れ、
  stale_after の間隔の超過とする

どの検査も、設定で強さを変えられる。CI のどの job を必須にするかは、検査の側ではなく適用先の製品が決める。構造の契約の
「`sara check`」の項目に違反したグラフで `gap`・`fresh`・`verify` が止まることは、強さではなく読み込みの前提で、
[構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md) が決める。

## 根拠

`stale_after` のキーの欠けを読み飛ばしに任せれば、1 つの欠けを数える場所が 1 つに決まる。どちらの欠けも、既定では `check`
を失敗させる。

つながりの欠けを報告にすれば、CI を失敗させずに、毎回の CI で欠けを見えるようにできる。

つながりの欠けのうち、報告に留める根拠がコンセプトにあるのは test_condition の扱いだけである。test_condition は必ず
実行するものではないので、covers されない test_condition で CI を失敗させるとコンセプトと食い違う。mitigates されない
risk、threatens されない requirement、satisfies されない quality を報告にするのは、推奨した側の判断である。コンセプトは
リスクから明示的なテスト条件が導出されている状態を目指すと書いており、これらを失敗にする読み方もできる。その場合は、
設定で強さを上げられる。

列挙を閉じれば、ある検査の既定の強さを、列挙を読むだけで決められる。テスト設計の対の JSON はファイルの有無と形を見る
検査で、item の構造が契約に合っているかを見るので、構造の契約に入れる。JSON の欠けを失敗にするのは、因子の表を伴わない
`technique` の宣言が残ると、展開の中身を誰も確かめられないためである。

`follows` の先の `test_plan` がすべて `deprecated` の `test_case` は、上流の廃止で生じた欠けなので、つながりの欠けに入れる。
`follows` を 1 本も持たない `test_case` は自身の記述の欠けで、構造の契約に残す。同じ `test_case` が 2 つの分類に入らない。

## 棄却した代替案

### stale_after をモデルで必須にせず、mitodoke の契約で欠けを見る

必須を外して試すと、欠けが `sara check` でも `gap` でも見つからず、`new` が `stale_after` の無い `solution` を書けた。

### 写した開発用のスクリプトの今の扱いのまま

つながりの欠けを挙げるスクリプトは CI で実グラフに当てず、手で実行したときだけ exit 1 の失敗にし、見直しの義務を挙げる
スクリプトは報告にする案。つながりの欠けが、手で実行したときにしか見えない。スクリプトをそのまま CI につなぐと、covers
されない test_condition が 1 件でもあれば CI が失敗し、test_condition を必須の実行としないコンセプトと食い違う。

### すべての検査で失敗を既定にし、設定で緩める

covers されない test_condition で CI を失敗させると、test_condition を必須の実行としないコンセプトと食い違う。

### JSON の欠けを報告だけにする

因子の表を伴わない `technique` の宣言が残り、展開の中身を誰も確かめられない。

### `follows` を 1 本も持たない `test_case` もつながりの欠けに入れる

`follows` を 1 本も持たない `test_case` が、構造の契約とつながりの欠けの 2 つの分類に入る。列挙を読めば既定の強さが決まると
いう根拠と合わない。

### つながりの欠けには加えず、構造の契約を「有効な `test_plan` への `follows`」と読む

上流の `test_plan` を廃止しただけで、下流の `test_case` が既定で CI を失敗させる。

### どこにも加えない

`follows` の先がすべて `deprecated` の `test_case` がどこにも挙がらない。
