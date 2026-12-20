---
id: "ADR-5fe4eb91-5de6-45ef-a7bb-ff64d0bfe408"
type: adr
name: "独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない"
description: "設定では型・relation・フィールドのすべてを独自に追加でき、組み込みの型に独自のフィールドを加えることも追加に当たる。組み込みの定義は削除も変更もできない。"
section: model-config
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
supersedes:
  - "ADR-31104a30-7bf2-4198-a492-9a3e93e36455"
  - "ADR-7a8b93d5-1ffe-4402-acd6-34ed83823f96"
references:
  - "ADR-a8ba58e1-b92b-481a-b566-49d9b303dcd9"
  - "ADR-e7f77675-7d60-4905-851b-7764754d3225"
  - "ADR-a72b6af7-c5d7-4d79-9192-30b0914cbe14"
  - "ADR-ad0828f8-6c2f-45df-b6e7-a3f160c29370"
  - "ADR-de680290-f34d-4283-8f47-6cd21ed8b73e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:29:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:21+09:00"
---
# 独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない

- ステータス: stable
- 日付: 2026-12-20
- 関連: [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md), [組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る](builtin-types-gain-only-upstream-custom-relations.md), [独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる](reserved-field-names-rejected-on-all-types.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。独自の型・relation・フィールドは追加だけを許し、組み込みの定義は変えさせない ADR と、組み込みの型に独自のフィールドを加えることを許し、組み込みのフィールドや OKF のキーと同じ名前は変更として拒む ADR を書き直した

## 背景

model.yaml を設定ファイルから生成すると決めたので
（[model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md)）、
組み込みの定義に無い独自の型やフィールドを、設定で追加する手段が要る。

sara は model.yaml に無い frontmatter のキーをエラーにせずに受け付けるが、検査もせず、
`sara check --format json` の出力にも含めない。sara は model.yaml を部分的に重ねず、全体を
置き換える。そのため mitodoke は、組み込みの定義と独自の定義を合わせた model.yaml を設定から
生成することになる。sara の model.yaml では、型（prefix・ID の書式・親の型・フィールド・張れる
relation）と relation（逆向きの名前・向き・primary か）を自由に定義できる。一方で、「この型は
relation X を必ず持つ」という規則や、型ごとの検査を加える口は sara に無い。

組み込みの定義を変えさせないとだけ決めると、組み込みの型に独自のフィールドを加えることも、定義の
変更として禁じられているように読める。追加と変更の境目を決めておく必要がある。

## 決定

型・relation・フィールドのすべてを、設定で独自に追加できる。組み込みの型に独自のフィールドを
加えることも追加に当たり、組み込みの定義の変更に当たらない。

組み込みの 12 型と、その relation・フィールドは、設定で削除も変更もできない。独自の定義は
追加だけにする。

DoD の項目を指す `infrastructure.dod` は製品のフィールドにせず、使う適用先の製品が設定に書く
独自のフィールドにする。

追加してよいものの範囲は、次の ADR が決める。

- 組み込みの型に加えてよい relation: [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md) と
  [組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る](builtin-types-gain-only-upstream-custom-relations.md)
- 独自のフィールドに使えない名前: [独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる](reserved-field-names-rejected-on-all-types.md)

## 根拠

設定で宣言したフィールドは sara の検査と JSON 出力に入るが、宣言の無いキーはどちらにも入らない。
適用先の製品が独自の情報を持つには、宣言する手段が要る。

組み込みの型へのフィールドの追加を許さなければ、`infrastructure.dod` を独自のフィールドにする上の決定が成り立たない。
risk の型に採点の軸のフィールドを加えられることも、要件
[level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../requirements/risk-matrix-configuration.md) が前提にしている。

受け入れた代償: フィールドだけでなく型と relation も追加できるようにした。その代わりに組み込みの
定義を変えられなくし、組み込みの型と relation を前提にした検査の契約を製品として保つ。

## 棄却した代替案

### 既存の型への独自フィールドの追加だけを許す

設定で追加できるのを既存の型へのフィールド（名前・field_type・必須か・placeholder）に限り、
型と relation の追加は許さない案。型や relation まで追加できるようにすると、つながりの
欠けや再確認待ちの判定が前提にしている型の組が変わり、検査の契約を製品として決めておけなくなるという
懸念に応える。検査の契約は組み込みの定義を変えられないことで保てるので、採らない。

### 独自の追加を許さない

適用先の製品が独自の情報を持つ手段が、宣言の無いキーしか無くなる。宣言の無いキーは、sara の検査
にも JSON 出力にも入らない。

### 組み込みの型・relation・フィールドも設定で削除・変更できるようにする

型の組だけでなく検査の規則も適用先の製品ごとに変わるので、mitodoke が保証する内容を決めて
おけない。

### 組み込みの型への独自のフィールドの追加も、変更として禁じる

`infrastructure.dod` を独自のフィールドにできず、risk の型に採点の軸のフィールドを加えられるとする要件とも食い違う。

### 追加だけを許す決定と `infrastructure.dod` の決定を 2 本に分ける

`dod` の文は独自のフィールドの追加を許す決定の当てはめで、追加だけを許す決定を覆すと意味を失う。
