---
id: "ADR-328c93b1-88df-401d-8a7d-c24b6ffcb162"
type: adr
name: "index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない"
description: "index は section の値を自分で調べず、設定に無い section の値と section の無い item が読み込みで読み飛ばしになることで止まり、読み飛ばしたファイルをすべてパスと理由で E_INPUT の診断に出す。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
  - "ADR-b5c8fdef-2cf3-41c0-9085-77088f467023"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:57+09:00"
---
# index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない

- ステータス: stable
- 日付: 2026-12-19
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), [section の値と見出しは型ごとに設定し、値を持つ型にだけ必須の section を生成し、risk を書いた設定を拒む](section-field-generated-only-for-types-with-values.md), [index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md) は、節に分ける型の item の `section` の値に設定が見出しを
持たないとき、`index` がその item のパスと値を診断に出し、`index.md` を 1 本も書かずに exit code 2 で終わると
定めている。読み飛ばしが 1 つでもあれば、`check` のほかのグラフを読むサブコマンドは処理を始めずに exit code 2 で
終えると決めている。

設定から組み立てたモデルは、`section` を持つ型の `section` に設定の値だけを許す。そのため、設定に無い
`section` の値を持つ item と、`section` の無い item は、読み込みの段で読み飛ばしになる。設定に無い `section` の
値の item の理由の文は、走査の根からの相対パスと、フィールドの名前と値を含む。

## 決定

`index` は、`section` の値を調べる処理を持たない。見出しの無い `section` の値で止まる条件は、読み飛ばしの扱いで
満たす。

- 診断には、読み飛ばしたファイルをすべて、パスと読み飛ばしの理由の文で出す。共通コードは `E_INPUT` にする
- `status` が `deprecated` の item でも止まる

## 根拠

見出しの無い値を持つ item は、どれも読み込みの段で読み飛ばしになり、`index` の処理に届かない。届かない入力を
調べる処理を持つと、テストで通せない処理が残る。読み飛ばしの理由の文がパスと値を含むので、診断にパスと値を出す
要件の文も満たす。

## 棄却した代替案

### `index` にも値を調べる処理を持つ

どの入力も届かないので、テストで通せない処理が残る。
