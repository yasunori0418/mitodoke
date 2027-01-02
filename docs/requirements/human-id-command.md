---
id: "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
type: requirement
name: "人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない"
description: "mitodoke verify と keep は、human:<id> の <id> を設定に定義したコマンドの出力から取り、出力が不正なときやコマンドが失敗したときは何も書かずにエラーにする。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:44+09:00"
---
# 人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない

## 仕様

- `mitodoke.yaml` には、`human:<id>` の `<id>` を取るコマンドを定義できる（例: `gh api user --jq .login`、`git config user.name`）
- コマンドは、設定ファイルのキー `human_id_command` に段の列で書く。段は、起動するコマンドの `command` と、引数の列の `args`（省ける）を持つ。段を 2 つ以上並べると、前の段の標準出力を次の段の標準入力につなぐ
- コマンドはシェルを通さずに起動し、`PATH` から探す。作業ディレクトリは `mitodoke` を実行したディレクトリにする。最初の段の標準入力は閉じ、標準エラーは端末に流す
- 段のどれかを起動できないとき、どれかが 0 でない exit code で終わったとき、どれかが SIGPIPE のほかのシグナルで終わったときを、コマンドの失敗とする。最後でない段が SIGPIPE で終わったときは失敗に数えず、最後の段は SIGPIPE で終わっても失敗とする
- `mitodoke verify` は、端末からの実行であることを確かめたあと、item を表示する前に、そのコマンドを実行する人の環境で実行し、その出力から `<id>` を取る
- 拒む規則を当てる前に、出力の末尾の改行を 1 つだけ取り除く。末尾の CRLF は 1 つの改行として取り除く
- 取り除いたあとの出力が空のとき、複数行のとき、`"`・`\`・改行を含むとき、またはコマンドが失敗したときは、何も書かずにエラーで終わる。改行が 2 つ続いて終わる出力は、改行が 1 つ残るので拒む
- 取り除いたあとに残る CR は、LF と同じく改行として拒む
- `mitodoke keep` は、記録した者を引数でも環境変数でも渡されない端末からの実行で、同じコマンドを使い、出力に同じ規則を当てる。拒んだときは、据え置きの記録を書かずにエラーで終わる

`keep` が記録した者を取る順と、記録した者の値をほかに拒む条件は
[keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する](keep-records-review-candidates-with-reason.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](../adr/human-id-from-command-output-after-one-trailing-newline.md)
- [人の識別子は、端末からの実行であることを確かめたあと、item を表示する前に取る](../adr/human-id-taken-before-showing-items.md)
- [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](../adr/human-id-command-key-holds-stages-run-without-shell.md)
- [据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む](../adr/keep-actor-from-option-env-then-terminal-rejecting-human-prefix.md)
