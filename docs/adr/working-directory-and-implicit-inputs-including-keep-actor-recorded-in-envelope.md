---
id: "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
type: adr
name: "作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する"
description: "作業ディレクトリはエンベロープの `workingDirectory` に出し、読んだ設定ファイルの絶対パスは `--config` の有無に依らず、`MITODOKE_GENERATED_BY` と `MITODOKE_KEEP_BY` と設定のコマンドから取った値は実際に使ったときに、トップレベルの `info` に記録する。"
section: json-output
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
supersedes:
  - "ADR-7875434f-978c-4f4b-b57d-81d2bbaacd10"
references:
  - "ADR-f2d8d15d-b62b-4a7a-ace0-d3a6fbeab30e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:06+09:00"
---
# 作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する

- ステータス: stable
- 日付: 2027-01-02
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。作業ディレクトリは workingDirectory に出し、読んだ設定ファイルのパスと暗黙の入力の値をトップレベルの info に記録する ADR を書き直した

## 背景

mitodoke の `--json` は、outturn の §8 の `standalone` まで含めて適合させると決めている。outturn の仕様は、作業ディレクトリを
必須のフィールド `workingDirectory` で出すことと、暗黙の入力の解決結果をトップレベルの `info` に記録することを求める。
mitodoke は、設定ファイルと環境変数を読み、設定のコマンドから人の識別子を作る。環境変数から取る actor には、起票の
`generated.by` と、据え置きの記録をした者の 2 つがある。

## 決定

- 作業ディレクトリは、エンベロープの `workingDirectory` に出し、`info` には書かない
- 読んだ設定ファイルの絶対パスは、`--config` で指したときも省いたときも、トップレベルの `info` に記録する
- 環境変数 `MITODOKE_GENERATED_BY` と `MITODOKE_KEEP_BY` から取った値と、設定のコマンドから作った人の識別子も、トップレベルの `info` に記録する
- 環境変数の値を記録するのは、`MITODOKE_GENERATED_BY` なら `generated.by` を、`MITODOKE_KEEP_BY` なら据え置きの記録をした者を、実際にその環境変数から取ったときだけにする。使わなかった環境変数の値は記録しない

`generated.by` をどの順に取るかは、[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md) が決める。据え置きの記録をした者をどの順に取るかは、
[据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む](keep-actor-from-option-env-then-terminal-rejecting-human-prefix.md) が決める。

## 根拠

作業ディレクトリは outturn の必須のフィールドで出せるので、`info` に重ねて書かない。

読んだ設定ファイルのパスを常に記録すれば、結果を読む側が、`--config` の有無でキーがあるかを場合分けしなくてよい。
環境変数と設定のコマンドから取った値は暗黙の入力なので、outturn の求めに従って記録する。

## 棄却した代替案

### 設定ファイルのパスを、`--config` を省いて作業ディレクトリから読んだときだけ記録する

outturn が求める最小の範囲には合うが、結果を読む側がキーの有無で場合を分けることになる。

### 環境変数を読まない

解釈を挟まずに §8 に沿えるが、読んだ値を出力に記録すれば再現できるので、環境変数を読むのをやめる理由にならない。

### `MITODOKE_KEEP_BY` から取った値を記録しない

outturn の `standalone` は暗黙の入力の記録を求めている。`MITODOKE_GENERATED_BY` の扱いとも揃わなくなる。
