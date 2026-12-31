---
id: "ADR-36a75f02-d577-4831-910f-8cf60eb34f68"
type: adr
name: "更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する"
description: "基準のリビジョンを渡さない check と fresh は generated_update_check_skipped だけを記録し、欠けたグラフの check は働かせなかった契約の名前を contracts_not_run に並べる。どちらも result.info のキーで、text 出力には 1 行ずつ出す。"
section: json-output
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
supersedes:
  - "ADR-049c9595-1d45-41ab-aa94-892f905ef66a"
  - "ADR-e2dbdd69-660f-44ed-9dbc-090797ffb5ae"
references:
  - "ADR-ec85f440-0a5f-49fe-9230-7b012d67bd57"
  - "ADR-125fc60b-eff5-45b5-b924-11953dfae43e"
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-626becd1-fffd-40a8-ade3-815d919fc39a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:10+09:00"
---
# 更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する

- ステータス: stable
- 日付: 2026-12-30
- 関連: [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md), [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](prevalidation-violations-limit-check-like-skipped-files.md), [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](gap-text-shows-info-sections-after-items.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定。check は、働かせなかった契約の名前を result.info の contracts_not_run に並べる ADR と、基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す ADR を書き直した

## 背景

generated の更新漏れの検査は、基準のリビジョンを渡した実行だけで働く。要件は、渡さない実行では `check` と `fresh` が、検査
しなかったことを結果に記録すると決めている。更新漏れが無かったのか、検査しなかったのかを、結果を読む側が区別できるようにする
ためである。

`check` は、読み飛ばしたファイルか検証の前段の違反があるグラフで、item 1 つで判定できる契約だけを働かせ、働かせなかった契約の
名前を結果の情報に記録する。更新漏れの契約は、基準のリビジョンが無いときと、グラフが欠けているときの、2 つの理由で働かない。
どちらのキーに記録するかを決める必要がある。

`check`・`gap`・`fresh` の item は、1 つの文書が 1 つの契約に反したことを表す。`gap` の情報の節と到達率は、
item にせず `result.info` に置くと決めてある。`result.info` の既存のキーは、写した JSON のキーに揃えた
スネークケースである。トップレベルの `info` は、設定ファイルのパスと暗黙の入力を記録する場所である。

## 決定

- 基準のリビジョンを渡さない `check` と `fresh` は、generated の更新漏れを検査しなかったことを、`result.info` のキー
  `generated_update_check_skipped` で記録する。値は真偽値で、`true` にする。基準のリビジョンを渡した実行では、欠けたグラフで検査
  しなかったときも、このキーを出さない
- `check` が欠けたグラフで働かせなかった契約の名前を、`result.info` のキー `contracts_not_run` に契約名の列で並べる。順は
  item の並びと同じにする
- 更新漏れの契約 `generated_not_updated` は、欠けたグラフの `check` に基準のリビジョンを渡したときだけ、`contracts_not_run` に
  並べる。渡さない実行では、グラフが欠けていても並べない
- `contracts_not_run` に並べる契約が無い実行では、このキーを出さない
- どちらの記録も item にしない
- text 出力は、同じ結果から、item のあとに `contracts_not_run: <契約名>, <契約名>` の 1 行を出し、そのあとに
  `generated_update_check_skipped: true` の 1 行を出す

## 根拠

`gap` の情報の節と到達率と同じく、文書の契約の違反でない情報を `result.info` に置ける。受け入れテストが
確かめる範囲も `result.info` の下なので、記録を受け入れテストで確かめられる。キーの綴りは、`result.info` の既存のキーに
揃えてスネークケースにする。読み飛ばしを指す語に skip を使っているので、紛れないように、契約の名前のキーには skipped を使わない。

2 つのキーは、検査しなかった理由で分かれる。`generated_update_check_skipped` は利用者が基準のリビジョンを渡さなかったこと、
`contracts_not_run` はグラフが欠けていることを表す。1 つの契約を 1 つの理由だけで記録すれば、`contracts_not_run` があることが、
グラフが欠けていることの印になる。

基準のリビジョンを渡した実行で `generated_update_check_skipped` を出さなければ、写した契約テストの `--base` ありの実行の期待
（`result.info` のキーの集合）が変わらない。写した期待のうち読み替えるのは、`--base` が無い実行の 1 点だけで済む。

## 棄却した代替案

### 基準のリビジョンを渡さない実行で、更新漏れの契約を両方のキーに記録する

`--base` の無いすべての実行で `contracts_not_run` が出て、欠けたグラフの印として使えなくなる。

### 検査しなかったことを item（警告）にする

item は 1 つの文書が 1 つの契約に反したことを表す。検査しなかったことには文書が無い。

### トップレベルの `info` に置く

トップレベルの `info` は、設定ファイルのパスと暗黙の入力を記録する場所である。検査の結果を置くと役割が 2 つに
なり、受け入れテストが確かめる範囲の外にもなる。

### text 出力の行だけにする

`--json` の結果に残らない。

### 基準のリビジョンを渡した実行では `generated_update_check_skipped` に `false` を出す

`--base` を渡した実行のキーの集合が変わり、写した期待の読み替えが 1 点で済まなくなる。

### `contracts_not_run` の text 出力を、`gap` の情報の節と同じ見出しと行にする

見出しと行で 2 行ずつになり、1 行で出すという決定と合わない。
