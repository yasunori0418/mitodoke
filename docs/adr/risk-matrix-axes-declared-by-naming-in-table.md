---
id: "ADR-6696bef4-bb69-4cf0-a408-a32fa6604a9c"
type: adr
name: "導出表は軸の名前の列と値の組の行で書き、表が risk の独自のフィールドを名指すことを軸の追加の宣言にする"
description: "level の導出表は axes に軸の名前を並べ、rows の各行に軸の値を axes の順に並べて最後に level を置く形で書き、axes に risk の独自のフィールドを名指すことを採点の軸の追加の宣言にする。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
  - "ADR-29119264-b765-43b9-a0c5-795f20092b84"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:40+09:00"
---
# 導出表は軸の名前の列と値の組の行で書き、表が risk の独自のフィールドを名指すことを軸の追加の宣言にする

- ステータス: stable
- 日付: 2026-12-15
- 関連: [適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md), [level をすべての採点の軸の値の組を並べた 1 つの表で導く](risk-level-from-all-axis-combinations.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

適用先の製品は risk に独自のフィールドを足し、それを導出表の軸に加えられると決めている。導出表は、すべての採点の軸の値の組を並べた 1 つの表で、軸の名前を持つ。表の書き方と、軸を追加したことの宣言の仕方は決まっていなかった。

## 決定

導出表は、`axes` に軸の名前を並べ、`rows` の 1 行に軸の値を `axes` の順に並べて最後に `level` を置く。

- 採点の軸の追加は、`axes` に risk の独自のフィールドの名前を書くことで宣言する。別のキーは設けない
- 追加の軸にするフィールドは、利用者が独自の定義で risk に加える。そのフィールドの値の集合が low・medium・high でなければ拒む
- `axes` に `level` を書いた設定と、行の値の数が軸の数より 1 多くない設定を拒む

## 根拠

軸の追加を表の中で宣言すれば、同じ軸の名前を 2 か所に書かずに済み、2 か所の食い違いという誤りが生まれない。軸の名前を 1 度だけ書く形は、行の数が 3 の n 乗に増えても読める。

## 棄却した代替案

### `risk_axes` のような別のキーに追加する軸を並べる

同じ軸の名前を 2 か所に書かせて一致を確かめることになり、誤りうる設定が増える。

### 1 行を軸の名前から値への対応で書く

軸の名前を行の数だけ繰り返すことになる。
