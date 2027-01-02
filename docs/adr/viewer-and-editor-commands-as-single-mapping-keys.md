---
id: "ADR-dd2c1fb4-e5b0-4366-bfda-9259207c601d"
type: adr
name: "verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く"
description: "verify が使うビューアとエディタは、mitodoke.yaml のトップレベルのキー viewer_command と editor_command に、command と省ける args を持つ mapping 1 つで書く。シェルを介さず、ファイルの絶対パスを引数の最後に足し、端末をそのまま渡して起動する。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
supersedes:
  - "ADR-d9fcb647-d672-4925-be78-fc5f47154b02"
references:
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
  - "ADR-f92ea990-92bb-45c1-9b2a-f71aebfbd9ac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:47:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:40+09:00"
---
# verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く

- ステータス: stable
- 日付: 2026-12-31
- 関連: [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。item を指定しない verify が対話で枝をたどる ADR の、ビューアとエディタの決定を書き直した

## 背景

`verify` は、item の表示にビューアを、コメントの入力にエディタを使う。
[実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md)
は、この 2 つを設定ファイルに書かれたコマンドに挙げている。キーの名前、値の形、起動の仕方は決まっていなかった。

人の識別子を取るコマンドは、段の列で書き、段をパイプでつなぐ
（[人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md)）。
ビューアとエディタは画面を描いてキーの入力を読むので、端末を直に使う。

## 決定

item の表示に使うビューアと、コメントの入力に使うエディタは、`mitodoke.yaml` で設定できる。キーはトップレベルの
`viewer_command` と `editor_command` にする。

- 値は、`command` と、省ける `args` を持つ mapping 1 つにする（例 `viewer_command: {command: less, args: [-R]}`）
- シェルを介さずに起動し、開くファイルの絶対パスを引数の最後に足す
- stdin・stdout・stderr は、端末をそのまま渡す
- 作業ディレクトリは、`mitodoke` を実行したディレクトリにする

キーが無いときの動作は、この ADR では決めない。

## 根拠

- 使うビューアとエディタを設定で選べれば、特定のビューアやエディタを入れていない環境でも対話を使える
- 端末を使うコマンドをつなぐことに意味は無いので、コマンド 1 つを書ける形で足りる
- 絶対パスなら、コマンドの作業ディレクトリに依らず、開くファイルが 1 つに決まる

## 棄却した代替案

### `human_id_command` と同じ段の列にする

ビューアとエディタは端末を使うので、パイプに意味が無い。

### キーの名前の頭に `verify_` を付ける

`human_id_command` にも、使うサブコマンドの名前を付けていない。

### 相対パスを渡す

コマンドがファイルを見つけられない場合がある。

### ビューアとエディタを製品で固定する

固定したビューアやエディタを入れていない環境では、対話を使えない。
