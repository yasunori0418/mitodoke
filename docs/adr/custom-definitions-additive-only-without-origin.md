---
id: "ADR-31104a30-7bf2-4198-a492-9a3e93e36455"
type: adr
name: "独自の型・relation・フィールドは追加だけを許し、組み込みの定義は変えさせない"
description: "設定では型・relation・フィールドのすべてを独自に追加でき、組み込みの定義は削除も変更もできない。"
section: model-config
status: deprecated
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
supersedes:
  - "ADR-c5dd9c1d-aaa0-44fd-b1d8-e0544f01b0dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:33:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:25:52+09:00"
---
# 独自の型・relation・フィールドは追加だけを許し、組み込みの定義は変えさせない

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 型・relation・フィールドのすべてを、設定で独自に追加できる → [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md)
> - 組み込みの 12 型と、その relation・フィールドは、設定で削除も変更もできず、独自の定義は追加だけにする → [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md)
> - 組み込みの型から独自の型へ張れる relation（`allowed_targets`）を加えることは許す → 張り先が独自の型だけで `direction` が `upstream` の独自の relation に限る決定に変えて [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md) と [組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る](builtin-types-gain-only-upstream-custom-relations.md)
> - `infrastructure.dod` は製品のフィールドにせず、独自のフィールドにする → [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md)

- ステータス: deprecated
- 日付: 2026-12-06
- 関連: [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), [ADR の起点は本文の起点の行にだけ書き、frontmatter に持たない](adr-origin-written-only-in-body-line.md), GitHub Issue #181, GitHub Issue #4
- 起点: issue #181 の grilling（2026-12-06）で確定。独自の型・relation・フィールドは追加だけを許す ADR を、独自の定義の追加の決定と起点の置き場所の決定に分けて書き直した

## 背景

model.yaml を設定ファイルから生成すると決めたので
（[model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md)）、
設定で表せない独自の型やフィールドを追加する手段が別に要る。

sara は model.yaml に無い frontmatter のキーをエラーにせずに受け付けるが、検査もせず、
`sara check --format json` の出力にも含めない。sara は model.yaml を部分的に重ねず、全体を
置き換える。そのため mitodoke は、組み込みの定義と独自の定義を合わせた model.yaml を設定から
生成することになる。sara の model.yaml では、型（prefix・ID の書式・親の型・フィールド・張れる
relation）と relation（逆向きの名前・向き・primary か）を自由に定義できる。一方で、「この型は
relation X を必ず持つ」という規則や、型ごとの検査を加える口は sara に無い。

前の ADR は、`adr` の `origin` を製品の任意フィールドにすることも決めていた。起点の置き場所は
[ADR の起点は本文の起点の行にだけ書き、frontmatter に持たない](adr-origin-written-only-in-body-line.md)
に分けたので、この ADR は前の ADR の決定のうち `origin` のほかをすべて写す。

## 決定

型・relation・フィールドのすべてを、設定で独自に追加できる。

組み込みの 12 型と、その relation・フィールドは、設定で削除も変更もできない。独自の定義は
追加だけにし、組み込みの型から独自の型へ張れる relation（`allowed_targets`）を加えることは許す。

DoD の項目を指す `infrastructure.dod` は製品のフィールドにせず、使う適用先の製品が設定に書く
独自のフィールドにする。

## 根拠

設定で宣言したフィールドは sara の検査と JSON 出力に入るが、宣言の無いキーはどちらにも入らない。
適用先の製品が独自の情報を持つには、宣言する手段が要る。

受け入れた代償: フィールドだけでなく型と relation も追加できるようにした。その代わりに組み込みの
定義を変えられなくし、組み込みの型と relation を前提にした検査の契約を製品として保つ。

## 棄却した代替案

### 既存の型への独自フィールドの追加だけを許す（推奨だった案）

設定で追加できるのを既存の型へのフィールド（名前・field_type・必須か・placeholder）に限り、
型と relation の追加は許さない案だった。型や relation まで追加できるようにすると、つながりの
欠けや再確認待ちの判定が前提にしている型の組が変わり、検査の契約を製品として決めておけなくなる、
というのが推奨の理由だった。採らずに型と relation の追加も許し、検査の契約は組み込みの定義を
変えられないことで保つ。

### 独自の追加を許さない

適用先の製品が独自の情報を持つ手段が、宣言の無いキーしか無くなる。宣言の無いキーは、sara の検査
にも JSON 出力にも入らない。

### 組み込みの型・relation・フィールドも設定で削除・変更できるようにする

型の組だけでなく検査の規則も適用先の製品ごとに変わるので、mitodoke が保証する内容を決めて
おけない。

### 追加だけを許す決定と `infrastructure.dod` の決定を 2 本に分ける

`dod` の文は独自のフィールドの追加を許す決定の当てはめで、追加だけを許す決定を覆すと意味を失う。
