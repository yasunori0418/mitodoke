---
id: "ADR-e2dbdd69-660f-44ed-9dbc-090797ffb5ae"
type: adr
name: "基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す"
description: "基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査しなかったことを result.info の真偽値のキー generated_update_check_skipped（値は true）で記録し、検査した実行ではこのキーを出さない。text 出力は同じ結果から 1 行を出す。"
section: json-output
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
references:
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:27:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:01+09:00"
---
# 基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 基準のリビジョンを渡さない実行で、`generated_update_check_skipped` を `true` にし、item にしない → [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
> - 基準のリビジョンを渡して検査した実行では、キーを出さない → 渡したが検査しなかった実行でも出さない決定に変えて [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
> - text 出力は、同じ結果から 1 行を出す → [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

generated の更新漏れの検査は、本文が変わったのに `generated.at` が変わっていない item を見つける。比べる
相手の基準のリビジョンを渡したときだけ動く。要件は、基準のリビジョンを渡さない実行では `check` と `fresh`
が、検査しなかったことを結果に記録すると決めている。更新漏れが無かったのか、検査しなかったのかを、結果を
読む側が区別できるようにするためである。記録の形は決まっていなかった。

`check`・`gap`・`fresh` の item は、1 つの文書が 1 つの契約に反したことを表す。`gap` の情報の節と到達率は、
item にせず `result.info` に置くと決めてある。`result.info` の既存のキーは、写した JSON のキーに揃えた
スネークケースである。トップレベルの `info` は、設定ファイルのパスと暗黙の入力を記録する場所である。

## 決定

基準のリビジョンを渡さない `check` と `fresh` は、generated の更新漏れを検査しなかったことを、`result.info`
のキー `generated_update_check_skipped` で記録する。値は真偽値で、検査しなかったときは `true` にする。
基準のリビジョンを渡して検査した実行では、このキーを出さない。この記録は item にしない。

text 出力は、同じ結果から、検査しなかったことを述べる 1 行を出す。

## 根拠

`gap` の情報の節と到達率と同じく、文書の契約の違反でない情報を `result.info` に置ける。受け入れテストが
確かめる範囲も `result.info` の下なので、記録を受け入れテストで確かめられる。

キーの綴りは、`result.info` の既存のキーに揃えてスネークケースにする。

基準のリビジョンを渡した実行でキーを出さなければ、写した契約テストの `--base` ありの実行の期待（`result.info`
のキーの集合）が変わらない。写した期待のうち読み替えるのは、`--base` が無い実行の 1 点だけで済む。

## 棄却した代替案

### item（警告）にする

item は 1 つの文書が 1 つの契約に反したことを表す。検査しなかったことには文書が無い。

### トップレベルの `info` に置く

トップレベルの `info` は、設定ファイルのパスと暗黙の入力を記録する場所である。検査の結果を置くと役割が 2 つに
なり、受け入れテストが確かめる範囲の外にもなる。

### text 出力の行だけにする

`--json` の結果に残らない。

### 基準のリビジョンを渡した実行では `false` を出す

`--base` を渡した実行のキーの集合が変わり、写した期待の読み替えが 1 点で済まなくなる。
