---
id: "ADR-f6b9c0f0-c5f1-4008-9c23-2a32b4b15b55"
type: adr
name: "generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む"
description: "new は generated.by の出どころを値が空かどうかでなく指定があるかで選ぶ。選んだ出どころの値が空なら、次の出どころへ移らずに起票を拒む。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
references:
  - "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:35:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:51:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:40+09:00"
---
# generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む

- ステータス: stable
- 日付: 2026-12-04
- 関連: [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md), [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](id-command-output-rules-applied-to-new.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)
で、`mitodoke new` は `generated.by` を引数 `--by`、環境変数 `MITODOKE_GENERATED_BY`、端末からの実行に限る
人の識別子の順に取ると決めた。
[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md)
は、空の値を拒むと決めている。

`--by` か環境変数に空の値が指定されたときに、無いものとして次の出どころへ移るのか、起票を拒むのかは
決めていなかった。写した `sara-new` は、環境変数が空なら exit code 2 で起票を拒む。

## 決定

`mitodoke new` は、`generated.by` の出どころを、値が空かどうかではなく、指定があるかで選ぶ。

- 空の値でも、指定があればその出どころを選ぶ
- 選んだ出どころの値が空なら、起票を拒み（exit code 2）、次の出どころへは移らない
- `--by x` を渡し、環境変数が空のときは、`--by` を選ぶので `x` を書く

取り方の規範は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md) が定める。

## 根拠

- 空の値で次の出どころへ移らなければ、環境変数を空に設定した誤りに起票の時点で気づける
- エージェントの実行で環境変数が空のまま端末から実行されても、人の識別子が書かれない
- 使わない出どころの値は判定しないので、外で空に設定された環境変数が、`--by` に渡した正しい値の起票を妨げない

## 棄却した代替案

### 空の値を無いものとして、次の出どころへ移る

環境変数を空に設定した誤りに気づけない。エージェントの実行で環境変数が空のときに、端末から実行していると
人の識別子が書かれるので採らなかった。

### 指定された値が 1 つでも空なら、使わない値でも拒む

`--by` に正しい値を渡しても、外で空に設定された環境変数のために起票できなくなるので採らなかった。
