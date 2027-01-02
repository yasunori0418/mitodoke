---
id: "ADR-e915bda7-f8e2-4315-8516-53ec53997073"
type: adr
name: "verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する"
description: "verify の対話は、viewer_command が無ければ item のファイルの中身をそのまま stdout に出し、editor_command が無ければエディタを開かずに空のコメントで記録する。無いキーごとに、警告 1 行を対話の前に 1 回だけ stderr に出す。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-dd2c1fb4-e5b0-4366-bfda-9259207c601d"
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:41:17+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:17+09:00"
---
# verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](viewer-and-editor-commands-as-single-mapping-keys.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](viewer-and-editor-commands-as-single-mapping-keys.md)
は、ビューアとエディタを設定のキーで書くと決め、キーが無いときの動作を決めていない。どちらのキーも省けるので、
設定に無いときに対話をどう進めるかを決める必要があった。

## 決定

`verify` の対話は、キーが無いときに次のように動く。

| 無いキー | 動作 |
|---|---|
| `viewer_command` | `mitodoke` が、item のファイルの中身をそのまま stdout に出す |
| `editor_command` | エディタを開かず、コメントを空として記録する |

- 無いキーごとに、警告 1 行を、対話の前に 1 回だけ stderr に出す。`warning:` で始まる英語の文にする
- エディタの警告は、記録を 1 件も選ばない対話でも出す
- 環境変数 `EDITOR` と `PAGER` は読まない

`mitodoke verify <item>` はビューアを使わないので、`-e` を付けない実行では警告を出さない。`-e` を付けて
`editor_command` が無いときの扱いは
[verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md)
が決める。

## 根拠

- ビューアとエディタのどちらも設定していないリポジトリでも、対話で人の確認を記録できる
- 警告を対話の前に出せば、人は、コメントを書けないことを item を読む前に知れる

## 棄却した代替案

### 環境変数 `EDITOR` と `PAGER` を読む

[実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md)
と食い違う。

### キーが無ければ対話を拒む

設定を書くまで対話を使えない。

### 警告を item ごとに出す

同じ文が並ぶ。
