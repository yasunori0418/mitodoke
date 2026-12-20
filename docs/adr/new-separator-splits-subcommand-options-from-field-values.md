---
id: "ADR-43e10f69-accc-4865-8ec8-c3d79c3e7b4c"
type: adr
name: "new は区切りの前と後でオプションを分けて読み、区切りの前の --json だけで引数の誤りの出し方を決める"
description: "mitodoke new は区切りの後に書いた --json・--help・--by・--config を型に無いフィールドのオプションとして拒み、区切りの前の --by の 2 回の指定を拒み、引数の誤りを JSON で出すかを区切りの前の --json だけで決める。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:25+09:00"
---
# new は区切りの前と後でオプションを分けて読み、区切りの前の --json だけで引数の誤りの出し方を決める

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

`mitodoke new` は `--` の後を frontmatter の値にし、`--by`・`--json`・`--help` を `--` の前に置くと決めている。`--` の後に
これらを書いた起票、`--` の前に `--by` を 2 回書いた起票、`--` の後の `--json` で引数の誤りを JSON で出すかは決めて
いなかった。サブコマンドに共通の引数の読み方は、引数の列のどこかに `--json` があれば、引数の誤りをエンベロープで出す。
引数を読む部品は、同じオプションを 2 回書くと後の値を黙って使う。

## 決定

`mitodoke new` は、`--` の前と後でオプションを分けて読む。

- `--` の後に書いた `--json`・`--help`・`--by`・`--config` は、型に無いフィールドのオプションとして起票を拒む
- `--` の前の `--by` を 2 回書いた起票は拒む
- 引数の誤りを JSON で出すかは、`--` の前の `--json` だけで決める

## 根拠

`--` の後の語を frontmatter の値としてだけ読めば、独自のフィールドの名前とサブコマンドのオプションの意味が衝突しない。
`--by` の 2 回の指定を拒めば、後の値が前の値を黙って上書きしない。

## 棄却した代替案

### 個別に決める

変えたいものが挙がらなかった。
