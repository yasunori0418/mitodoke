---
id: "ADR-9cd22b1b-3445-4146-81ca-cc1985f4150c"
type: adr
name: "走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする"
description: "グラフを読むサブコマンドは、走査の根がまだ無いときを読み飛ばしにせず item の無い読み込みにし、new は最初の item を書き、index は置き場所のディレクトリを作って item の無い index.md を書く。"
section: inspection
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
supersedes:
  - "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:28:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:52+09:00"
---
# 走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする

- ステータス: stable
- 日付: 2026-12-19
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

sara-core の読み込みは、存在しない走査の根を読み飛ばしとして返す。読み飛ばしが 1 つでもあれば、`check` の
ほかのグラフを読むサブコマンドは処理を始めずに exit code 2 で終えると決めている。`init` は設定ファイルだけを作り、
型ごとの置き場所のディレクトリを作らない。そのため、`init` の直後のプロジェクトには、走査の根がまだ無い。

## 決定

グラフを読むサブコマンドは、走査の根がまだ無いときを読み飛ばしにせず、item の無い読み込みにする。

- `new` は、最初の item を書ける
- `index` は、置き場所のディレクトリを作って item の無い `index.md` を書き、exit code 0 で終わる

## 根拠

item が 0 件であること自体は誤りにしないと決めている。走査の根が無いプロジェクトも、item が 0 件のプロジェクトと
同じに扱える。`init` の直後でも、利用者がディレクトリを手で作らずに起票と一覧の生成を始められる。

## 棄却した代替案

### 読み飛ばしのまま止める

`init` の直後に利用者が手でディレクトリを作らないと何もできない。
