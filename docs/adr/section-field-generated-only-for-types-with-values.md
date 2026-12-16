---
id: "ADR-b5c8fdef-2cf3-41c0-9085-77088f467023"
type: adr
name: "section の値と見出しは型ごとに設定し、値を持つ型にだけ必須の section を生成し、risk を書いた設定を拒む"
description: "section の値と見出しは型ごとに設定し、値を持つ型には設定の値だけを許す必須の section を生成し、値を持たない型には生成せず、risk と重なる値と空の見出しを書いた設定を拒む。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-e5a7ce60-d40f-4034-ad37-5292830aa2fa"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:46+09:00"
---
# section の値と見出しは型ごとに設定し、値を持つ型にだけ必須の section を生成し、risk を書いた設定を拒む

- ステータス: stable
- 日付: 2026-12-15
- 関連: [index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にする](index-sectioned-for-types-with-configured-section-values.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

設定ファイルは型ごとに `section` の値と値ごとの見出しを持ち、生成する model.yaml はその型の `section` に設定の値だけを許すと決めている。risk の section の値はテストの区分の一覧から導く。値を持たない型の扱いと、書き方の誤りの扱いは決まっていなかった。

## 決定

`section` の値と見出しは、型の名前から `value` と `heading` の組の列への対応で設定する。独自の型も書ける。

- 値を持つ型には、必須の `section` のフィールドを生成し、設定の値だけを許す
- 値を持たない型には、`section` のフィールドを生成しない
- 同じ型の中で重なる `value`、空の `value`、空の `heading` を拒む
- `risk` を書いた設定を拒む

## 根拠

risk の値はテストの区分の一覧から導くので、別に書いた値は使われない。拒めば、使われない値に利用者が気づける。sara-core は値の無い enum を拒むので、値を持たない型には `section` を生成しない。

## 棄却した代替案

### `sections` の `risk` を無視する

書いた値が使われないことに、利用者が気づけない。

### 値を持たない型に、値の無い `section` を宣言する

sara-core が値の無い enum を拒む。
