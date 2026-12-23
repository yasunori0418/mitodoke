---
id: "ADR-76779bbf-4740-4036-82cc-e882499d3a22"
type: adr
name: "設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない"
description: "設定ファイルは、`--config` を省いたときは作業ディレクトリのものを読み、上のディレクトリへは探さない。"
section: json-output
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
supersedes:
  - "ADR-79c6a5d6-ee56-4516-a61b-98c611da9082"
references:
  - "ADR-f2d8d15d-b62b-4a7a-ace0-d3a6fbeab30e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:36+09:00"
---
# 設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない

- ステータス: stable
- 日付: 2026-12-23
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定。作業ディレクトリは workingDirectory に出し、設定ファイルのパスは常に info に記録する ADR の「決定」節のうち、設定ファイルを読む場所の決定を書き直した

## 背景

mitodoke の `--json` は、outturn の §8 の `standalone` まで含めて適合させると決めている。`standalone` は、入力をすべて引数で
与えて実行できることと、暗黙の入力の解決結果を記録することを求める。設定ファイルは `--config` で指せるが、省いたときに
どこを読むかを決める必要がある。

## 決定

`--config` を省いたときは、作業ディレクトリの設定ファイルを読み、上のディレクトリへは探さない。

## 根拠

作業ディレクトリ 1 つを記録すれば読む場所が決まり、再現の手がかりが単純になる。`--config` があるので、入力をすべて引数で
与える実行もできる。

## 棄却した代替案

### 設定ファイルを `--config` で必ず受け取り、作業ディレクトリからは探さない

解釈を挟まずに §8 に沿える。作業ディレクトリと読んだ設定ファイルを出力に記録すれば、探す作りでも再現できるので、
探索をやめる理由にならない。
