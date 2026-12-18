---
id: "ADR-041e9b82-82f5-4fc1-b5f3-9af4ef87867e"
type: adr
name: "設定の文字列の欄は、YAML が文字列として読む値だけを受け付ける"
description: "設定の文字列の欄は、YAML が文字列として読む値だけを受け付ける。"
section: model-config
status: stable
sources:
  - id: "issue-277"
    resource: "https://github.com/yasunori0418/mitodoke/issues/277"
    title: "設定とモデルの生成（#30）の残り — custom の数値風の値が変わる欠陥と、要件・risk・test_condition の補足"
justifies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-0d1bff6d-f08a-42e8-bdc7-b38b80da1cb1"
  - "ADR-abdfcc7e-c1dc-4d87-ad39-7ee58e689712"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-17T22:48:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-18T21:24:16+09:00"
---
# 設定の文字列の欄は、YAML が文字列として読む値だけを受け付ける

- ステータス: stable
- 日付: 2026-12-17
- 関連: [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く](config-notation-from-embedded-sara-core-except-rejected.md), [どの入力にも共通する拒む規則を設定ファイルの要件にまとめ、1 つの入力に固有の規則はその入力の要件に書く](input-independent-rejections-held-by-config-file-requirement.md), GitHub Issue #277
- 起点: issue #277 の作業の途中で方針を見直し（2026-12-17）、確定

## 背景

YAML は、引用符の無い `1.10` を数値、`True` を真偽値、`~` を null として読む。独自の定義の文字列の欄にこれらを書くと、生成した model.yaml では `1.1` や `true` に変わり、数値風の `id` や `prefix` の重なりも検証を通り抜ける。利用者には誤りも警告も出ない。

## 決定

設定の文字列の欄は、YAML が文字列として読む値だけを受け付ける。YAML が数値・真偽値・null として読む値を引用符を付けずに書いた設定は、値の型の誤りとして拒み、引用符で囲むよう案内する。

- 独自の定義の中にも外にも当て、キーに書く型の名前も同じに扱う
- YAML の読み方は、組み込む YAML のライブラリに従う。標準の読み方と違う値は設計に書く

## 根拠

YAML の仕様どおりに読めば、エディタなどほかのツールと同じ解釈になる。書いた値が黙って変わることは無く、利用者は引用符を付けるだけで直せる。受け付けた名前はどれも文字列なので、重なりも文字のまま比べられる。

## 棄却した代替案

### 引用符の無い値を、書かれた文字のままの文字列として読む

YAML の仕様から外れた独自の読み方になる。エディタの言語サーバーなどほかのツールの解釈と食い違い、利用者を迷わせる。

### 数値や真偽値として読んだ値を、文字列に直して受け付ける

`1.10` が `1.1` になるように、書いた値が黙って変わる。

### 独自の定義の中だけに当てる

中と外で読み方が違い、外ではほかのツールの解釈との食い違いが残る。

### YAML の標準の読み方に厳密に合わせる

引用符の有無を調べるために、YAML を別に読む処理が要る。
