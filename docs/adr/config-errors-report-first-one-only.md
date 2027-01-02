---
id: "ADR-899ae4ff-640c-4619-a2e4-2a0a84504ca7"
type: adr
name: "設定の誤りは 1 回の実行で最初に見つけた 1 つだけを報告する"
description: "設定の誤りは 1 回の実行で最初に見つけた 1 つだけを報告し、sara-core が独自の定義を拒んだ理由は位置を除いて設定の誤りの文に包み、設定ファイルを開いて読めたら中身が不正でも configFile を記録する。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-de680290-f34d-4283-8f47-6cd21ed8b73e"
  - "ADR-c40b2700-401d-4a80-b01a-7841fd8ff37c"
  - "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:19+09:00"
---
# 設定の誤りは 1 回の実行で最初に見つけた 1 つだけを報告する

- ステータス: stable
- 日付: 2026-12-15
- 関連: [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](input-error-diagnostics-name-the-cause.md), [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

不正な設定は、設定を読むサブコマンドが処理を始める前に exit code 2 で拒むと決めている。誤りが複数あるときに何を報告するかは決まっていなかった。YAML として読めない誤り、知らないキー、sara-core が見つける定義の不整合は、どれも 1 回の読み取りで 1 つしか取れない。sara-core の誤りの文は、mitodoke が組み立てたモデルの中の位置（項目の番号と行）を名指し、設定ファイルの位置とは違う。

## 決定

設定の誤りは、1 回の実行で最初に見つけた 1 つだけを報告する。

- sara-core が独自の定義を拒んだときは、理由から組み立てたモデルの中の位置（項目の番号と行と列）を取り除き、`invalid config file <path>: custom: <理由>` の文で報告する
- 設定ファイルを開いて読めたら、中身が不正で exit code 2 で終わるときも、読んだ設定ファイルのパスを `info` の `configFile` に記録する。ファイルが無いときと読めないときは記録しない

## 根拠

誤りの種類によっては 1 つしか取れないので、「すべて」の範囲が種類で揃わない。最初の 1 つに揃えれば、どの誤りでも同じ形で報告できる。組み立てたモデルの位置は利用者の設定ファイルのどこにも当たらないので、残すと読み違える。

## 棄却した代替案

### 誤りを全部報告する

YAML として読めない誤り、知らないキー、sara-core の不整合はどれも 1 つしか取れず、「全部」の範囲が誤りの種類で揃わない。
