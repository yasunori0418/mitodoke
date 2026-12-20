---
id: "ADR-0089e7fa-5a67-4c80-b1f4-dff641126b6d"
type: adr
name: "new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる"
description: "mitodoke new は型の id_format に従って ID を採番し、採番と ID の重複の確かめは sara の起票と同じく既存の item のグラフを渡して sara-core に任せる。連番の書式の型では既存の item の最大の番号の次を、連番を持たない書式ではグラフに依らずに採番し、採番した ID と指定した ID のどちらでも、ほかのファイルが既に持つ ID なら起票を拒む。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-7487ca4d-c1de-4240-b17c-a48cbb04323a"
  - "ADR-27fcf759-b6a9-4990-b9af-11e48a40f31d"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:11+09:00"
---
# new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](new-writes-item-through-sara-core-init-with-runtime-template.md), [ADR も UUID で採番する](adr-numbered-by-uuid.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

`mitodoke new` は、sara-core の起票で item のファイルを書くと決めている。sara-core は、型の
ID の書式（`id_format`）に従って次の ID を決める関数を持つ。連番（`{seq}`）を持つ書式では、渡した既存の item の
グラフから、その型の書式に合う ID の最大の番号を探して次の番号を出し、グラフを渡さなければ最初の番号を出す。sara の
起票は、既存の item のグラフを渡してこの関数を呼び、決めた ID をグラフのほかのファイルが既に持てば起票を拒む。組み込みの型の書式は `{prefix}-{uuid4}` で、連番を持たない。
設定で加える独自の型は、連番の書式を持てる。

## 決定

`mitodoke new` は、型の ID の書式に従って採番する。

- 採番は sara-core の関数に任せ、sara の起票と同じく、既存の item のグラフを渡す
- 連番の書式（`{prefix}-{seq:03}` など）の型では、既存の item の最大の番号の次を採番する
- 連番を持たない書式（組み込みの型の `{prefix}-{uuid4}`）では、グラフに依らずに採番する。組み込みの型の ID は
  `<型の接頭辞>-<UUIDv4>` になる
- 採番した ID と `--id` で指定した ID のどちらでも、グラフのほかのファイルが既に持つ ID なら、起票を拒む。ほかの型の item が
  持つ ID も同じに扱う

## 根拠

sara でできることを、`mitodoke` でも設定で型を加えて同じようにできるようにする。sara の起票と同じく既存の item の
グラフを渡せば、sara で使える連番の書式の型も、`mitodoke new` で sara と同じ番号を採番して起票できる。同じグラフで重複を確かめれば、
手で書いた ID や指定した ID と重なる item を書かない。

## 棄却した代替案

### UUIDv4 の書式でない型の起票を拒む

sara でできる連番の採番が、`mitodoke` でできなくなる。

### 設定の検証で、独自の型の書式を `{prefix}-{uuid4}` に限る

前の案と同じく、sara でできる連番の採番が、`mitodoke` でできなくなる。
