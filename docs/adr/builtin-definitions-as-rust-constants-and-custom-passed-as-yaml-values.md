---
id: "ADR-8bbe229f-29bc-4822-87a6-82ea9ec384bf"
type: adr
name: "組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す"
description: "組み込みの定義は Rust の定数で持ち、直接の依存には serde の derive だけを加え、sara.toml は文字列で組み、独自の定義は設定のモジュールと生成のモジュールの間で serde_yaml の値のまま渡す。"
section: product-scope
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
supersedes:
  - "ADR-62978a60-3840-447c-8fef-382f78b98320"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:01:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:10+09:00"
---
# 組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す

- ステータス: stable
- 日付: 2026-12-15
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

組み込みの定義をコードの 1 か所に持つと決めた。CLI は役割ごとのモジュールに分け、crate の型はモジュールの外へ出さない。設定ファイルは YAML で、独自の定義は YAML のタグを含む sara の model.yaml の書き方で書く。

## 決定

組み込みの定義は Rust の定数で持つ。

- 直接の依存に加えるのは `serde`（derive）だけにする。sara.toml は文字列で組み、`toml` は加えない
- 独自の定義は、`serde_yaml` の値のまま、設定のモジュールから生成のモジュールへ渡す。この 2 つのモジュールの間では `serde_yaml` の型を出してよい
- サブコマンドの引数の型は、呼び分けの処理と同じモジュールに置く

## 根拠

定数で持てば、検査が組み込みの名前を参照するとき、綴りの誤りがコンパイルの誤りになる。YAML の値のまま渡せば、YAML のタグを 1 度だけ読む。

## 棄却した代替案

### model.yaml の形の YAML を埋め込む

名前を公開するには同じ名前の定数を別に持つことになり、定義が 2 か所になる。

### 独自の定義を文字列で渡す

YAML のタグの読み取りを 2 度することになる。
