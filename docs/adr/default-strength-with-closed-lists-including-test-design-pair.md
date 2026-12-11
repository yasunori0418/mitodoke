---
id: "ADR-bf630802-0578-4943-89b1-08c4ea105fd6"
type: adr
name: "構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、テスト設計の対の JSON を含めて列挙を閉じる"
description: "検査の既定の強さを、構造の契約は失敗、つながりの欠けと見直しの義務は CI での報告とし、構造の契約にテスト設計の対の JSON を加えて 3 つの分類の列挙を閉じ、どの検査も設定で強さを変えられるようにする。"
section: inspection
status: deprecated
sources:
  - id: "issue-113"
    resource: "https://github.com/yasunori0418/mitodoke/issues/113"
    title: "epic: test_condition にテスト設計の技法を表すフィールドを加える — technique と対の JSON、その検査"
  - id: "issue-72"
    resource: "https://github.com/yasunori0418/mitodoke/issues/72"
    title: "cli-upstream: 1 use_case と requirement を見直し、欠けている要件を起こす"
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
supersedes:
  - "ADR-4209761c-9d82-4f6c-ac1b-206558491425"
  - "ADR-3ff9f355-a667-476e-b10d-087248cdbfcf"
  - "ADR-7967c58b-2d03-40d6-89b4-680be30fa5d1"
references:
  - "ADR-bf25a81b-d588-4c7e-9365-fe514ee4d626"
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:40:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:53+09:00"
---
# 構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、テスト設計の対の JSON を含めて列挙を閉じる

> **廃止（2026-12-09）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 全体 → [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、follows の先がすべて deprecated の test_case を含めて列挙を閉じる](default-strength-with-closed-lists-including-test-cases-under-deprecated-plans.md)

- ステータス: deprecated
- 日付: 2026-11-29
- 関連: [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、それぞれの列挙を閉じる](default-strength-with-closed-lists.md), [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), [sara check を strict モードで回す](sara-check-strict-mode.md), GitHub Issue #113, GitHub Issue #72, GitHub Issue #4
- 起点: issue #113 の grilling（2026-11-29）で確定。構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、それぞれの列挙を閉じる ADR を書き直した

## 背景

mitodoke の検査には、item の構造が契約に合っているかを見るもの、relation の欠けを見るもの、
上流の変更などで人が見直すべき item を見るものがある。どれを失敗にし、どれを報告に留めるかの
既定を、製品として決める必要がある。

写した script の運用では、`sara check`（strict）と独自の検査が CI の job を失敗させ、
`sara-fresh` は報告だけを出す。`sara-gap` は CI で実グラフに当てておらず、手で実行したときだけ
該当ありを exit 1 で返す。

コンセプト文書は、機械は特定して報告し、人間が評価して判断すると書く（§4.2）。また、
test_condition は検討すべき観点で、必ず実行することを意味しないと書く（§5.1・§5.2）。

3 つの分類の列挙は閉じている。issue #113 では `technique` を持つ `test_condition` の因子を、同じ slug の
対の JSON に置くと決めた（[テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md)）。
対の JSON と `test_condition` の食い違いをどの分類で検査するかは、閉じた列挙に入っていない。

## 決定

検査の既定の強さを次のように分け、3 つの分類に当たる検査をそれぞれ次のものとする。

- 構造の契約は失敗にする。構造の契約は、`sara check`（`solution` の `stale_after` の欠けを含む）、
  frontmatter の形、ID の置き場所、test_case とテスト資産の 1:1、risk の level の導出、supersedes の先が
  deprecated であること、index.md の差分、`test_case` の `covers` と `follows`、宣言の無い frontmatter の
  キー、OKF のキーの形と値、OKF に重ねる制約のうち構造の契約として検査するもの、型と置き場所の一致、
  テスト資産の重複、テスト設計の対の JSON とする
- テスト設計の対の JSON の検査は次の 5 つを失敗にする。孤立した JSON（対の `test_condition` が無いか、
  `technique` を持たない）、JSON の欠け（`technique` を持つ `test_condition` に対の JSON が無い）、
  `technique` の不一致、JSON として読めない、Schema に合わない
- つながりの欠けは CI で報告する。つながりの欠けは、covers されない test_condition、mitigates されない
  risk、threatens されない requirement、satisfies されない quality、有効な requirement を持たない有効な
  use_case、親の use_case がすべて deprecated の有効な requirement、有効な risk を持たない品質特性とする
- 見直しの義務は CI で報告する。見直しの義務は、上流の変更による再確認待ち、generated の更新漏れ、人の
  確認が無い high の risk、人の確認が無い有効な solution と use_case、stale_after の期限切れ、
  stale_after の間隔の超過とする

どの検査も、設定で強さを変えられる。CI のどの job を必須にするかは、mitodoke ではなく適用先の
製品が決める。

## 根拠

つながりの欠けを報告にすれば、CI を失敗させずに、毎回の CI で欠けを見えるようにできる。

つながりの欠けのうち、報告に留める根拠がコンセプトにあるのは test_condition の扱いだけである。
test_condition は必ず実行するものではないので、covers されない test_condition で CI を失敗させると
コンセプトと食い違う。mitigates されない risk、threatens されない requirement、satisfies されない
quality を報告にするのは、推奨した側の判断である。コンセプトはリスクから明示的なテスト条件が
導出されている状態を目指すと書いており（§3）、これらを失敗にする読み方もできる。その場合は、
設定で強さを上げられる。

列挙を閉じれば、ある検査の既定の強さを、列挙を読むだけで決められる。テスト設計の対の JSON はファイルの
有無と形を見る検査で、frontmatter の形や型と置き場所の一致と同じく、item の構造が契約に合っているかを
見る。そのため構造の契約に加える。JSON の欠けを失敗にするのは、因子の表を伴わない `technique` の宣言が
残ると、展開の中身を誰も確かめられないためである。

## 棄却した代替案

### 写した script の今の扱いのまま

`sara-gap` は CI で実グラフに当てず、手で実行したときだけ exit 1 の失敗にし、`sara-fresh` は報告に
する案。つながりの欠けが、手で実行したときにしか見えない。`sara-gap` をそのまま CI につなぐと、
covers されない test_condition が 1 件でもあれば CI が失敗し、test_condition を必須の実行としない
コンセプトと食い違う。

### すべての検査で失敗を既定にし、設定で緩める

covers されない test_condition で CI を失敗させると、test_condition を必須の実行としないコンセプトと
食い違うので採らなかった。

### JSON の欠けを報告だけにする

因子の表を伴わない `technique` の宣言が残り、展開の中身を誰も確かめられない。
