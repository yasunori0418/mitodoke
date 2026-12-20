---
id: "ADR-d325c096-2a83-4598-8fb1-718a196df82b"
type: adr
name: "index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする"
description: "index --check は、生成の対象に無いのに残っている index.md を、差分と同じ kind の outdated_file の failed の item にして指摘の文を is not a generated file にし、型ごとの置き場所とテストの置き場所のどちらもすべての深さで探す。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
references:
  - "ADR-e2fd62ad-7f07-44a6-aafe-6dde28cc1745"
  - "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:39+09:00"
---
# index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする

- ステータス: stable
- 日付: 2026-12-19
- 関連: [index の検査の実行は、生成の対象に無いのに残っている index.md も差分にする](index-check-reports-leftover-index-files.md), [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](model-writes-only-differing-files-and-reports-outdated-file.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

`index --check` は、生成の対象に無いのに残っている `index.md` も差分にし、そのファイルを `failed` の item にして
`changes[]` には並べないと決めている。内容が違うファイルと無いファイルの item は、`kind` を `outdated_file`
（コード `E_MITODOKE_OUTDATED_FILE`）にすると決めている。残った `index.md` の item の `kind` と指摘の文は
決めていなかった。見る範囲の「すべての深さ」が型ごとの置き場所のディレクトリにも掛かるかも、文から読み取りにくかった。

## 決定

`index --check` は、生成の対象に無いのに残っている `index.md` を、`kind` が `outdated_file`（コード
`E_MITODOKE_OUTDATED_FILE`）の `failed` の item にする。

- 指摘の文は `is not a generated file` にする
- 残った `index.md` の item は、`changes[]` に並べない
- 見る範囲は、型ごとの置き場所のディレクトリとテストの置き場所の、どちらも下のすべての深さとする

## 根拠

残った `index.md` も、コミットしたファイルが生成し直した結果と合わないことの 1 つなので、差分と同じ `kind` で
表せる。種類とコードが増えず、`check` の構造の契約の「`index.md` の差分」の指摘も 1 つの種類で表せる。指摘の文を
分けるので、内容が違うファイルと無いファイルの item とは文で見分けられる。

## 棄却した代替案

### 新しい種類 `leftover_file` を加える

種類とコードが 1 つ増え、`check` の構造の契約の「`index.md` の差分」の指摘も 2 つの種類を持つことになる。
