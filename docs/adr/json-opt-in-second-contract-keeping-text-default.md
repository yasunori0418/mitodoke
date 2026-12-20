---
id: "ADR-1a490b44-4b87-4129-b13e-4723ae3252a6"
type: adr
name: "--json は選んだときだけ出す第 2 の契約にし、既定の text 出力は変えない"
description: "--json は利用者が選んだときだけ出す第 2 の契約にし、--json を付けない実行の既定の text 出力は変えない。"
section: json-output
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
supersedes:
  - "ADR-4de11190-40c0-442d-890b-ed92f3c786b9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:51+09:00"
---
# --json は選んだときだけ出す第 2 の契約にし、既定の text 出力は変えない

- ステータス: stable
- 日付: 2026-12-20
- 関連: [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../requirements/json-outturn-envelope.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。サブコマンドの --json は outturn のエンベロープにし、standalone まで適合させる ADR の「決定」節のうち、--json と既定の text 出力の関係の決定を書き直した

## 背景

mitodoke のサブコマンドは、既定では text で結果を出す。検査と検出の結果を CI やほかのツールへ渡すためには、
`--json` で outturn のエンベロープを出す。`--json` の出力と既定の text 出力の関係を決める必要がある。

## 決定

`--json` は、利用者が選んだときだけ出す第 2 の契約とする。`--json` を付けない実行の既定の text 出力は変えない。

## 根拠

`--json` は、結果を CI やほかのツールへ渡すための出力である。選んだときだけ出せば、outturn のエンベロープに
適合させることの影響は `--json` を選んだ実行に限られ、`--json` を付けない実行の text 出力には及ばない。

## 棄却した代替案

元の ADR に、この決定と比べた別案は無い。
