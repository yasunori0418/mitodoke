---
id: "ADR-f314f58d-3de1-43af-ac8d-4409b1611d6d"
type: adr
name: "人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない"
description: "human:<id> の <id> は設定に定義したコマンドを利用者の環境で実行した出力から末尾の改行を 1 つ除いて取り、改行が残るときや不正な出力では何も書かない。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
justifies:
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
supersedes:
  - "ADR-8991b9d5-e3f4-4e60-8618-d2d41cabc864"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:52:09+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:09+09:00"
---
# 人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない

- ステータス: stable
- 日付: 2026-12-04
- 関連: [人の識別子は、設定に定義したコマンドの出力から取る](human-id-from-configured-command.md), [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md), [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](id-command-output-rules-applied-to-new.md), GitHub Issue #160, GitHub Issue #4
- 起点: issue #160 の grilling（2026-12-04）で確定。人の識別子は設定に定義したコマンドの出力から取る ADR を書き直した

## 背景

[verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md) で、
`mitodoke verify` は端末で人が確認したときだけ `human:<id>` を書くと決めた。`human:<id>` は文書に残って
コミットされる。git の `user.name` は自由な文字列で、空白を含む本名を設定している人もいる。git の設定は
リポジトリごとにも利用者全体にも書けるが、どちらもリポジトリにはコミットされない。

[人の識別子は、設定に定義したコマンドの出力から取る](human-id-from-configured-command.md) は、`<id>` を設定に
定義したコマンドの出力から取り、改行を含む出力を拒むと決めた。例に挙げた `gh api user --jq .login` と
`git config user.name` は、どちらも出力の末尾に改行を 1 つ付ける。この改行を「改行を含む」として拒むのか、
取り除いて受け付けるのかは決めていなかった。末尾が CRLF のときの扱いも無かった。

## 決定

`mitodoke.yaml` に、`<id>` を取るコマンドを定義する（例: `gh api user --jq .login`、`git config user.name`）。
`mitodoke verify` は端末での確認のあと、そのコマンドを利用者の環境で実行し、出力から `human:<id>` の `<id>` を
取る。

- 出力の末尾の改行を 1 つだけ取り除いてから、拒む規則を当てる。末尾の CRLF は 1 つの改行として取り除く
- 取り除いたあとの出力が空のとき、改行を含むとき、`"`・`\` を含むとき、コマンドが失敗したときは、何も書かずに
  エラーにする。取り除いたあとに残る CR は、LF と同じく改行として拒む。改行が残る出力は複数行の出力にあたる

コマンドは設定ファイルに書いてコミットするのでプロジェクトで共通だが、実行は利用者ごとの環境で
行うので、結果は利用者ごとに変わる。

定義と検証の内容は [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../requirements/human-id-command.md) が定める。

## 根拠

- git の設定のような特定の取り方を読むのではなく、取得のコマンドを設定に定義すれば、`gh` コマンドで GitHub のアカウントの ID を取ることも、git の設定から利用者の名前を取ることもできる。どちらで取るかをプロジェクトが選べる
- 末尾の改行を 1 つ取り除けば、例に挙げたコマンドの出力をそのまま受け付けられる。1 つに限るので、空行が続く出力は改行が残って拒まれ、「複数行は拒む」の境界が決まる
- `"`・`\`・改行は、YAML の二重引用符の中にそのまま書けない。CR も同じである。空や複数行の出力、コマンドの失敗では `<id>` が決まらない。これらのときは何も書かずにエラーにして、書けない値や決まらない値を記録に残さない

## 棄却した代替案

### 末尾の改行も拒む

要件が自分で挙げる例のコマンドの出力を拒むことになるので採らなかった。

### 末尾の改行をすべて取り除く

シェルのコマンド置換と同じく、末尾の改行をすべて取り除く案。空行が続く出力まで受け付けることになり、
「複数行は拒む」の境界が決まらないので採らなかった。

### CRLF を扱わず、CR を値の一部として受け付ける

CR を含む識別子が frontmatter に書かれる。改行を拒む理由（YAML の二重引用符の中にそのまま書けない）は CR にも
当てはまるので採らなかった。
