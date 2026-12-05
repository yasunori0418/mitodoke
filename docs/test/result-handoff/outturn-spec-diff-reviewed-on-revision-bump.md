---
id: "TC-7a838ff3-be9e-4903-a99a-e57a3fcf4764"
type: test_condition
name: "依存する outturn のリビジョンを上げるときは、人が仕様の差分を読み、エンベロープへの影響を判断する"
description: "依存する outturn のリビジョンを上げるときは、人が仕様の差分を読み、エンベロープへの影響を判断する"
human_judgement: "仕様の文面の変化がエンベロープの中身に及ぶかは schema の検査では決まらず、人が差分を読んで判断する。"
status: stable
mitigates:
  - "RISK-34528968-f847-44ef-ad02-eddbaba6d254"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:01+09:00"
---

# 依存する outturn のリビジョンを上げるときは、人が仕様の差分を読み、エンベロープへの影響を判断する

## 検証のテーマ

依存する outturn のリビジョンを上げるときに、人が上げる前と後の仕様の差分を読み、エンベロープの中身への
影響を判断することを確かめる。

[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../../requirements/json-outturn-envelope.md)
は、schema の検証に加えて §8 の `standalone` まで含めた適合を求める。`standalone` の満たし方は
[設定ファイルは作業ディレクトリから読み、作業ディレクトリを workingDirectory に、設定ファイルのパスと暗黙の入力を info に記録する](../../requirements/config-discovery-and-record.md)
が定める。schema の検査で分かるのは `workingDirectory` などのフィールドの形までで、暗黙の入力をすべて
`info` に記録したかという中身は分からない。

[draft の outturn の仕様が変わり、エンベロープが仕様に適合しなくなる](../../risks/outturn-spec-change-breaks-conformance.md)
のうち、schema に現れない仕様の文面の変化で、変わる前の形のままのエンベロープが適合しなくなる向きを拾う。
[すべてのサブコマンドの --json の出力のサンプルは、依存する outturn の schema に適合する](json-output-conforms-to-outturn-schema.md)
はこの向きを捕まえられないので、版を上げる時点の人の判断で補う。
