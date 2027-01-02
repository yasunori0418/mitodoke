---
id: "ADR-7875434f-978c-4f4b-b57d-81d2bbaacd10"
type: adr
name: "作業ディレクトリは workingDirectory に出し、読んだ設定ファイルのパスと暗黙の入力の値をトップレベルの info に記録する"
description: "作業ディレクトリはエンベロープの `workingDirectory` に出し、読んだ設定ファイルの絶対パスは `--config` の有無に依らず、環境変数と設定のコマンドから取った値は実際に使ったときに、トップレベルの `info` に記録する。"
section: json-output
status: deprecated
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
supersedes:
  - "ADR-79c6a5d6-ee56-4516-a61b-98c611da9082"
references:
  - "ADR-f2d8d15d-b62b-4a7a-ace0-d3a6fbeab30e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:36+09:00"
---
# 作業ディレクトリは workingDirectory に出し、読んだ設定ファイルのパスと暗黙の入力の値をトップレベルの info に記録する

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 作業ディレクトリは `workingDirectory` に出し、`info` には書かない → [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
> - 読んだ設定ファイルの絶対パスを、常にトップレベルの `info` に記録する → [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
> - `MITODOKE_GENERATED_BY` から取った値と、設定のコマンドから作った人の識別子を、トップレベルの `info` に記録する → `MITODOKE_KEEP_BY` から取った値も記録する決定に変えて [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
> - 環境変数の値を記録するのは、実際に環境変数から `generated.by` を取ったときだけにする → 据え置きの記録をした者を環境変数から取ったときも記録する決定に変えて [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)

- ステータス: deprecated
- 日付: 2026-12-23
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定。作業ディレクトリは workingDirectory に出し、設定ファイルのパスは常に info に記録する ADR の「決定」節のうち、作業ディレクトリと、設定ファイルのパスと、暗黙の入力の記録の決定を書き直した

## 背景

mitodoke の `--json` は、outturn の §8 の `standalone` まで含めて適合させると決めている。outturn の仕様は、作業ディレクトリを
必須のフィールド `workingDirectory` で出すことと、暗黙の入力の解決結果をトップレベルの `info` に記録することを求める。
mitodoke は、設定ファイルと環境変数を読み、設定のコマンドから人の識別子を作る。

## 決定

- 作業ディレクトリは、エンベロープの `workingDirectory` に出し、`info` には書かない
- 読んだ設定ファイルの絶対パスは、`--config` で指したときも省いたときも、トップレベルの `info` に記録する
- 環境変数 `MITODOKE_GENERATED_BY` から取った値と、設定のコマンドから作った人の識別子も、トップレベルの `info` に記録する
- 環境変数の値を記録するのは、実際に環境変数から `generated.by` を取ったときだけにする。使わなかった環境変数の値は
  記録しない

`generated.by` をどの順に取るかは、[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md) が決める。

## 根拠

作業ディレクトリは outturn の必須のフィールドで出せるので、`info` に重ねて書かない。

読んだ設定ファイルのパスを常に記録すれば、結果を読む側が、`--config` の有無でキーがあるかを場合分けしなくてよい。
環境変数と設定のコマンドから取った値は暗黙の入力なので、outturn の求めに従って記録する。

## 棄却した代替案

### 設定ファイルのパスを、`--config` を省いて作業ディレクトリから読んだときだけ記録する

outturn が求める最小の範囲には合うが、結果を読む側がキーの有無で場合を分けることになる。

### 環境変数を読まない

解釈を挟まずに §8 に沿えるが、読んだ値を出力に記録すれば再現できるので、環境変数を読むのをやめる理由にならない。
