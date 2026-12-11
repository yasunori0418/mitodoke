---
id: "ADR-a7dab6af-b21e-496d-8780-a8fd8e5a919d"
type: adr
name: "new は name のオプションが無いとき、slug を name にする"
description: "new は name のオプションが無い起票で、slug をそのまま name に書く。"
section: commands
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:47:58+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:55+09:00"
---
# new は name のオプションが無いとき、slug を name にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

写した契約テストは、`--name` を渡さない起票で、`name` が slug になることを期待する。写した開発用のスクリプトは、
呼び出す CLI が仮のファイルの名前から `name` を作ることに頼っていた。`--name` が無いときの `name` は、要件にも
ADR にも定めが無かった。

## 決定

`new` は `--name` が無い起票で、slug をそのまま `name` に書く。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

`name` は index の見出しや一覧に出るので、あとで書き直す前提でも、空でない値が入っているほうがよい。契約テストの
期待のとおりで、読み替えが要らない。

## 棄却した代替案

### `--name` の無い起票を拒む

`description` と同じく必須にする案である。`--name` を省く今の起票の手順を書き直すことになり、契約テストの
期待も読み替えることになる。
