---
id: "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
type: requirement
name: "人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない"
description: "mitodoke verify は、human:<id> の <id> を設定に定義したコマンドの出力から取り、出力が不正なときやコマンドが失敗したときは何も書かずにエラーにする。"
specification: |
  The configuration file mitodoke.yaml SHALL be able to define the command that yields the `<id>` of
  `human:<id>`. After the terminal confirmation, mitodoke verify SHALL run that command in the
  environment of the person running it and SHALL take `<id>` from its output. mitodoke verify SHALL
  remove exactly one trailing newline from the output before applying the rejection rules, and SHALL
  remove a trailing CRLF as one newline. When the output after the removal is empty, spans more
  than one line, or contains a double quote, a backslash, or a newline, or when the command fails,
  mitodoke verify SHALL write nothing and SHALL end with an error. A CR that remains after the
  removal SHALL be rejected as a newline in the same way as an LF.
specification_ja: |
  設定ファイル mitodoke.yaml には、`human:<id>` の `<id>` を取るコマンドを定義できなければならない。
  mitodoke verify は、端末での確認のあと、そのコマンドを実行する人の環境で実行し、その出力から
  `<id>` を取らなければならない。mitodoke verify は、拒む規則を当てる前に、出力の末尾の改行を 1 つだけ
  取り除かなければならず、末尾の CRLF は 1 つの改行として取り除かなければならない。取り除いたあとの
  出力が空のとき、複数行のとき、二重引用符・バックスラッシュ・改行を含むとき、またはコマンドが失敗
  したときは、mitodoke verify は何も書かずにエラーで終わらなければならない。取り除いたあとに残る CR は、
  LF と同じく改行として拒まなければならない。
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:22+09:00"
---
# 人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない

## 仕様

- `mitodoke.yaml` には、`human:<id>` の `<id>` を取るコマンドを定義できる（例: `gh api user --jq .login`、`git config user.name`）
- `mitodoke verify` は、端末での確認のあと、そのコマンドを実行する人の環境で実行し、その出力から `<id>` を取る
- 拒む規則を当てる前に、出力の末尾の改行を 1 つだけ取り除く。末尾の CRLF は 1 つの改行として取り除く
- 取り除いたあとの出力が空のとき、複数行のとき、`"`・`\`・改行を含むとき、またはコマンドが失敗したときは、何も書かずにエラーで終わる。改行が 2 つ続いて終わる出力は、改行が 1 つ残るので拒む
- 取り除いたあとに残る CR は、LF と同じく改行として拒む

## 出典

根拠の決定は次の ADR が持つ。

- [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](../adr/human-id-from-command-output-after-one-trailing-newline.md)
