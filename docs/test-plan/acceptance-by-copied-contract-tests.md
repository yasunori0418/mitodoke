---
id: "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
type: test_plan
name: "CLI の受け入れは、写した契約テストで確かめる"
description: "mitodoke の CLI の受け入れは、写した契約テストで、result.info の下の JSON のキー・exit code・起票の id: と file: の 2 行を写した fixture と同じ期待で確かめ、要件と食い違う 1 つの期待だけを読み替える。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:04:07+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:08:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:03+09:00"
---
# CLI の受け入れは、写した契約テストで確かめる

## 仕様

mitodoke の CLI の受け入れテストには、写した契約テストを使う。CLI のサブコマンドを、写した
fixture と同じ期待で確かめる。

ただし、写した期待のうち「`--base` が無い実行では更新漏れのキーを持たない」という期待は、「検査しなかった
ことの記録のキーを持つ」という期待に読み替える。記録のキーは、
[結果エンベロープを outturn のモジュールで組み立てる](../design/result-envelope-assembly.md) が決める
`result.info` の `generated_update_check_skipped` である。そのまま引き継ぐと、基準のリビジョンを渡さない
`check` と `fresh` が検査しなかったことを記録する、という要件と食い違うからである。読み替える期待は、この
1 点だけである。

揃えるのは次の 3 つで、text 出力の見出しと行の形式は揃えない。

- outturn のエンベロープの `result.info` の下の JSON のキー
- exit code（0 は該当なし、1 は該当あり、2 は入力や環境の誤り）。exit code 1 になる該当は、
  `status` が `failed` の item として確かめる
- 起票で出す `id:` と `file:` の 2 行

写した契約テストのうち、偽の sara に差し替えて確かめる節（JSON の形の異常で exit code 2 になる
こと、`sara init` の exit code 3 がそのまま返ること）は外す。

単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、`check` が強さの設定に従って
失敗か報告かを決めることは別に扱い、受け入れテストは前者を確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [写した契約テストを CLI の受け入れテストにし、要件と食い違う 1 つの期待だけを読み替える](../adr/copied-contract-tests-as-acceptance-with-one-reinterpretation.md)
