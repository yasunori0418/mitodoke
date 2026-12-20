---
id: "ADR-b13e4beb-303c-4428-9d5c-c0cb165c3039"
type: adr
name: "すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる"
description: "mitodoke のすべてのサブコマンドの --json を outturn の結果エンベロープにし、§8 の standalone まで含めて適合させ、スキルが JSON を読む箇所は読むパスも直す。"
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
    at: "2026-12-20T23:26:09+09:00"
---
# すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる

- ステータス: stable
- 日付: 2026-12-20
- 関連: [--json は選んだときだけ出す第 2 の契約にし、既定の text 出力は変えない](json-opt-in-second-contract-keeping-text-default.md), [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), [export は sara 0.12 の items[] の形を写して固定し、OKF のキーを加える](export-shape-fixed-from-sara-items.md), [outturn の Rust の crate を outturn の側に作って使う](outturn-rust-crate-provided-by-outturn.md), [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../requirements/json-outturn-envelope.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。サブコマンドの --json は outturn のエンベロープにし、standalone まで適合させる ADR の「決定」節のうち、エンベロープへの適合と、スキルが JSON を読むパスの決定を書き直した

## 背景

mitodoke は、検査と検出の結果を CI やほかのツールへ渡すために、サブコマンドの `--json` で JSON を出す。

outturn は、stdout に 1 つの JSON 文書（結果エンベロープ）を出す規格である。トップレベルに `status`・`errors`・
`warnings`・`results` などを持ち、主体（subject）ごとの結果の中に item の配列を持つ。exit code は、0 を `success` に、
0 以外を `error` に結ぶ。適合の条件は、schema の検証、schema で表せない規則のリント、id のテストベクタの全件成功、
§8 の `standalone`（入力は stdin の JSON か明示した引数だけで、設定を暗黙に探さない）の 4 つである。

mitodoke の `--json` の出力を、この規格にどこまで合わせるかを決める必要がある。

## 決定

mitodoke のすべてのサブコマンドの `--json` を outturn のエンベロープにし、§8 の `standalone` まで含めて適合させる。

これに伴い、スキルが JSON を読む箇所は、サブコマンドの名前に加えて、読むパスも直す。

## 根拠

outturn は、単一の役割のツールを共通の結果の形で組み合わせるための規格で、利用者が示した UNIX 哲学の方針と合う。

エンベロープにすると JSON のキーの置き場所は変わるが、スキルの書き換えは、サブコマンドの名前の変更と一緒に
済ませられる。

## 棄却した代替案

### エンベロープの形だけを合わせ、standalone は求めない

schema・リント・id の導出だけを合わせる案。適合の条件のうち `standalone` を満たさないので、outturn に適合した
ツールとは言えない。

### outturn に合わせない

報告のサブコマンドの JSON のキーを写した script に揃え、`export` の形もそのまま出す案。mitodoke の JSON だけが、
outturn に適合したほかのツールと違う形になる。
