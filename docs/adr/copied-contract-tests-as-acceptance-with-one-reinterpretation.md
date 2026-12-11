---
id: "ADR-10513046-977b-4fb5-b188-2f658efa242e"
type: adr
name: "写した契約テストを CLI の受け入れテストにし、要件と食い違う 1 つの期待だけを読み替える"
description: "写した契約テストを CLI の受け入れテストにして写した fixture と同じ期待で確かめ、--base が無い実行で更新漏れのキーを持たないという期待だけを、検査しなかったことの記録のキーを持つ期待に読み替える。"
section: json-output
status: deprecated
sources:
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
supersedes:
  - "ADR-2388688a-0bb5-42c3-8e71-76e6e733cf2c"
references:
  - "ADR-7bef3ffc-d2db-4da1-98d0-3678f57c3ea6"
  - "ADR-e2dbdd69-660f-44ed-9dbc-090797ffb5ae"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:01+09:00"
---
# 写した契約テストを CLI の受け入れテストにし、要件と食い違う 1 つの期待だけを読み替える

> **廃止（2026-12-09）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 全体 → [写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える](copied-contract-tests-as-acceptance-with-listed-reinterpretations.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [写した契約テストを CLI の受け入れテストにする](contract-tests-as-cli-acceptance-tests.md), [基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す](skipped-update-check-recorded-in-result-info.md), [サブコマンドを new・gap・fresh・index・matrix・model・verify・export・check に分ける](subcommands-split-by-function.md), GitHub Issue #4, GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定。写した契約テストを CLI の受け入れテストにする ADR を書き直した

## 背景

mitodoke のリポジトリには、文書を管理する shell script と、その契約テストを写した。契約テストは、
結果を `ok   - <説明>` か `FAIL - <説明>` の行で出し、失敗の有無を exit code にする。報告の script
（`sara-gap` と `sara-fresh`）は `--json` で JSON を出し、exit code は 0（該当なし）・1（該当あり）・
2（`sara check` の失敗や引数の誤り）の 3 つである。スキルは、起票の script（`sara-new`）が出す
`id:` と `file:` の 2 行を前提にしている。

報告と起票の script の契約テストには、環境変数で偽の sara に差し替え、JSON の形の異常で exit
code 2 になることや、`sara init` の exit code 3 がそのまま返ることを確かめる節がある。sara-core を
組み込む CLI には差し替える sara の CLI が無いので、これらの節はそのままでは使えない。

[写した契約テストを CLI の受け入れテストにする](contract-tests-as-cli-acceptance-tests.md) は、写した
契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめると決めた。その後、基準の
リビジョンを渡さない `check` と `fresh` は、generated の更新漏れを検査しなかったことを `result.info` の
キーで記録すると決めた。写した `sara-fresh` の契約テストは、`--base` が無い実行の JSON が更新漏れの
キーを持たないことを期待にしている。この期待をそのまま引き継ぐと、要件が求める記録と食い違う。

## 決定

写した契約テストを CLI の受け入れテストにする。CLI のサブコマンドを、写した fixture と同じ期待で
確かめる。

ただし、写した期待のうち「`--base` が無い実行では更新漏れのキーを持たない」という期待は、「検査しなかった
ことの記録のキーを持つ」という期待に読み替える。記録のキーは
[基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す](skipped-update-check-recorded-in-result-info.md)
の `generated_update_check_skipped` である。読み替える期待は、この 1 点だけである。

揃えるのは、JSON のキー、exit code（0 は該当なし、1 は該当あり、2 は入力や環境の誤り）、起票で
出す `id:` と `file:` の 2 行である。JSON のキーは outturn のエンベロープの `result.info` の下で
揃え、該当あり（exit code 1）は `failed` の item で表す。text 出力の見出しと行の形式は揃えない。
偽の sara に差し替える節は外す。

単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、`check` が強さの設定に従って失敗か
報告かを決めることは別に扱い、受け入れテストは前者を確かめる。

## 根拠

script と CLI を同じテストで確かめておけば、写した script を CLI に置き換えるときに、同じ入力で
同じ判定になると示せる。

JSON のキーと `id:`・`file:` の 2 行を揃えるのは、スキルの手順を書き換えずに CLI へ移るため
だった。`--json` を outturn のエンベロープにしたので、キーは `result.info` の下で揃えることに
なり、スキルが JSON を読む箇所はパスを直す。

要件と食い違う期待を、テスト計画で名指しして読み替えれば、写した期待を受け入れテストに使う原則を
保ったまま、要件が求める記録を確かめられる。読み替える期待を 1 点に限って名指しするので、ほかの期待は
写した fixture と同じまま残る。

## 棄却した代替案

### 受け入れテストにしない

CLI のテストは Rust で新しく書き、写した契約テストは script を置き換えるときに捨てる案。置き換えた
あとに、script と CLI の判定が一致しているかを確かめる手段が無い。

### text 出力の見出しと行の形式まで揃える

受け入れテストにし、text 出力の見出し（日本語の節の名前）と行の形式まで揃える案。text 出力の
見出しや並びを変えるたびに、テストも直すことになる。

### 写した `sara-fresh` のほうを直して期待を変える

写した `sara-fresh` に記録を足し、契約テストの期待を変える案。開発用のスクリプトとそのテストを、製品の
要件に合わせて変えることになる。テスト計画で読み替えるほうが、変える範囲が狭い。
