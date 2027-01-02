---
id: "ADR-d49fb81e-01f4-432d-bcbe-aab3f95af0cf"
type: adr
name: "読むべき設定ファイルが無いときは、init を除くサブコマンドが exit 2 で終える"
description: "読むべき設定ファイルが無いとき（`--config` を省いて作業ディレクトリに無いときと、`--config` が存在しないファイルを指すとき）は、init を除くサブコマンドが入力や環境の誤りとして exit code 2 で終える。"
section: model-config
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
references:
  - "ADR-76779bbf-4740-4036-82cc-e882499d3a22"
  - "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:21+09:00"
---
# 読むべき設定ファイルが無いときは、init を除くサブコマンドが exit 2 で終える

- ステータス: stable
- 日付: 2026-12-04
- 関連: [設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない](config-read-only-from-working-directory-without-config-option.md), [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

mitodoke は、`--config` で指された設定ファイルを読み、`--config` を省いたときは作業ディレクトリの設定
ファイルを読んで、上のディレクトリへは探さない。読んだ設定ファイルの絶対パスは、`--config` の有無に依らず
エンベロープのトップレベルの `info` に記録する。

読むべき設定ファイルが無いときの終わり方は、どこにも決まっていなかった。`--config` を省いて作業ディレクトリに
設定ファイルが無いときと、`--config` が存在しないファイルを指すときの 2 つである。`init` は設定ファイルを
作るサブコマンドで、設定ファイルが無い状態で動く。

## 決定

読むべき設定ファイルが無いときは、`init` を除くサブコマンドが、入力や環境の誤りとして exit code 2 で
終える。当たるのは、`--config` を省いて作業ディレクトリに設定ファイルが無いときと、`--config` が存在しない
ファイルを指すときである。既定の設定で続けることはしない。

## 根拠

読んだ設定ファイルの絶対パスを常に `info` に記録する、と要件が決めている。設定ファイルを読まずに続ける
実行は、この要件を満たせない。

[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
と同じ理屈も当てはまる。誤った前提で続けると、結果が適用先に合っているかを、結果を読む側が見分けられない。

## 棄却した代替案

### 設定ファイルが無いときに、既定の設定で続ける

読んだ設定ファイルの絶対パスを常に `info` に記録する要件を満たせない。
