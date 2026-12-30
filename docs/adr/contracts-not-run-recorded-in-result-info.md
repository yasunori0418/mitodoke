---
id: "ADR-049c9595-1d45-41ab-aa94-892f905ef66a"
type: adr
name: "check は、働かせなかった契約の名前を result.info の contracts_not_run に並べる"
description: "check は、欠けたグラフで働かせなかった契約の名前を result.info の contracts_not_run に item の並びの順で並べ、text 出力には 1 行で出し、すべて働かせた実行ではキーを出さない。"
section: json-output
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
references:
  - "ADR-180c342c-e984-4599-9917-8e81cf7a9979"
  - "ADR-0dfa408f-376b-4c04-932a-fa542bc3c01e"
  - "ADR-e2dbdd69-660f-44ed-9dbc-090797ffb5ae"
  - "ADR-626becd1-fffd-40a8-ade3-815d919fc39a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:05+09:00"
---
# check は、働かせなかった契約の名前を result.info の contracts_not_run に並べる

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 働かせなかった契約の名前を `contracts_not_run` に item の並びと同じ順で並べる → 基準のリビジョンを渡さない実行の更新漏れの契約を並べない決定に変えて [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
> - すべての契約を働かせた実行では、キーを出さない → 並べる契約が無い実行では出さない決定に変えて [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
> - text 出力の 2 つの行の形と順 → [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [check は、読み飛ばしたファイルがあるとき、item 1 つで判定できる契約だけを働かせる](check-runs-only-single-item-contracts-when-files-skipped.md), [check は、検証の前段の違反があるグラフを、読み飛ばしたファイルがあるときと同じ範囲の契約で検査する](check-treats-prevalidation-violations-like-skipped-files.md), [基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す](skipped-update-check-recorded-in-result-info.md), [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](gap-text-shows-info-sections-after-items.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`check` は、読み飛ばしたファイルか検証の前段の違反があるグラフで、item 1 つで判定できる契約だけを働かせ、働かせなかった契約の
名前を結果の情報に記録する。記録するキーの名前と値の形、text 出力の形は決まっていなかった。

## 決定

- 働かせなかった契約の名前を、`result.info` のキー `contracts_not_run` に契約名の列で並べる。順は item の並びと同じにする
- すべての契約を働かせた実行では、このキーを出さない
- text 出力は、item のあとに `contracts_not_run: <契約名>, <契約名>` の 1 行を出す。更新漏れを検査しなかったことの 1 行は
  `generated_update_check_skipped: true` にし、そのあとに出す

## 根拠

`result.info` には、更新漏れを検査しなかったことの記録も置いてある。文書の契約の違反でない情報を、同じ場所で読める。

読み飛ばしを指す語に skip を使っているので、紛れないように、キーの名前に skipped を使わない。

## 棄却した代替案

### text 出力を、`gap` の情報の節と同じ見出しと行にする

見出しと行で 2 行ずつになり、1 行で出すという決定と合わない。
