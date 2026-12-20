---
id: "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
type: requirement
name: "check・gap・fresh の item は契約と文書の組を単位とする"
description: "check・gap・fresh の結果エンベロープは、1 つの文書が 1 つの契約に反したことを item 1 つで表し、成り立った組は item にしない。"
section: json-output
status: stable
derives_from:
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:03:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:49:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:30+09:00"
---
# check・gap・fresh の item は契約と文書の組を単位とする

## 仕様

`check`・`gap`・`fresh` は、検査の結果を、契約と文書の組を単位とする item で表す。1 つの文書が
1 つの契約に反したこと（`gap` と `fresh` では、1 つの文書が 1 つの節に該当したこと）が、item
1 つになる。item の `kind` は契約の名前、`key` は文書の ID である。

- 読み飛ばされたファイルのような、文書の ID を持たない item の `key` と `label` は、設定ファイルのある
  ディレクトリからの相対パスにする
- 文書を表す item の `label` は、文書の `name` にする
- 文書を表す item には、どのサブコマンドでも、文書のファイルの、設定ファイルのあるディレクトリからの
  相対パスを添える
- 有効な risk を持たない品質特性を表す item の `key` と `label` は、文書の ID を持たない item の規則によらず、
  品質特性の値（モデルの enum の値）にする
- `gap` と `fresh` の文書を表す item は、節ごとに、文書の ID の順に並べる
- item は、`subject.name` が `documents` の、`results[]` のただ 1 つの要素に置く。`check`・`gap`・
  `fresh` は読むだけのサブコマンドなので、`dryRun` を `true` にし、`changes[]` を出さない

その実行で指摘に働く強さは、その指摘がその実行の exit code を 0 でなくするかどうかで決まる。0 でなく
するなら失敗、しないなら報告である。

- 失敗の指摘を持つ組は、`status` が `failed` の item で表す
- 報告の指摘だけを持つ組も item にし、`status` が `success` で、指摘を `warnings` に持つ item で表す
- 成り立った組は item にしない
- 単体の `gap` と `fresh` では、節に該当した組はすべて失敗で、該当した組があれば exit code 1 で終わる
- `check` は強さの設定に従う。報告の指摘だけなら exit code 0 で終わり、`status` は `success` になる
- `gap` の情報の節（`risk_exempt` を持つ要件の一覧、`human_judgement` を持つテスト条件の一覧と、
  `infrastructure_exempt` を持つ `quality` の一覧）と到達率は、item にせず、`result.info` に置く。一覧の
  行が持つ文書のファイルのパスも、設定ファイルのあるディレクトリからの相対パスにする
- 基準のリビジョンを渡さない `check` と `fresh` で、generated の更新漏れを検査しなかったことは、item に
  せず、`result.info` のキー 1 つで記録する。text 出力は、同じ結果から 1 行を出す

指摘に付けるコードは
[契約の違反と報告は E_MITODOKE_ と W_MITODOKE_ のコードで表す](error-and-warning-codes.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [check・gap・fresh の item を契約 × 文書の単位にする](../adr/result-items-per-contract-and-document.md)
- [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](../adr/finding-strength-decided-by-nonzero-exit-code.md)
- [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](../adr/findings-as-failed-items-or-success-item-warnings-by-strength.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
- [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](../adr/envelope-changes-dry-run-label-and-path-keys.md)
- [基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す](../adr/skipped-update-check-recorded-in-result-info.md)
- [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](../adr/gap-and-fresh-items-ordered-by-id.md)
- [文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える](../adr/document-items-carry-config-relative-file-path.md)
- [有効な risk を持たない品質特性を表す item は、key と label を品質特性の値にする](../adr/quality-characteristic-items-keyed-by-enum-value.md)
