---
id: "ADR-beea4989-2605-4f06-82a0-14ada2f46b9e"
type: adr
name: "test_case はテスト資産の識別子を resource に持つ"
description: "test_case は対応するテスト資産の識別子を OKF の resource キーに 1 つ持ち、値はテスト資産の列挙が出す識別子と同じ文字列にする。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。test_case の target を resource に改名する ADR を書き直した"
justifies:
  - "QA-6bf957d9-17d9-4660-92b7-ebd6eeb71a8c"
supersedes:
  - "ADR-e9de8d3d-fcb8-456d-a3af-2338f8080f4f"
references:
  - "ADR-bab72f31-7cb1-47a3-bb2d-7876757d86fb"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:45:17+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:14:40+09:00"
---
# test_case はテスト資産の識別子を resource に持つ

- ステータス: stable
- 日付: 2026-11-30
- 関連: [test_case の target を resource に改名する](test-case-resource-field.md), [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](test-assets-listed-by-configured-sources.md), [OKF v0.2 と互換の frontmatter キーを item に足す](okf-compatible-frontmatter.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。test_case の target を resource に改名する ADR を書き直した

## 背景

test_case とテスト資産の 1:1 を確かめるには、test_case がどのテスト資産を説明しているかを
frontmatter に持たせ、テスト資産の列挙と突き合わせる必要がある。テスト資産には、ファイルで表せる
ものと、ファイルで表せないものがある。

OKF には、item が説明する対象を指す `resource` キーがある。[OKF v0.2 と互換の frontmatter キーを item に足す](okf-compatible-frontmatter.md) と
決めたので、この情報を OKF の読み手にも読める名前で持ちたい。

## 決定

- test_case は、対応するテスト資産の識別子を `resource` に 1 つ持つ。test_case 以外の型には `resource` を持たせない
- `resource` の値は、テスト資産の列挙が出す資産識別子と同じ文字列にする。1:1 の判定は文字列の一致で行う
- ファイルで表せるテスト資産の識別子は、リポジトリ根からの相対パスにする（ディレクトリは末尾にスラッシュ）。
  ファイルで表せない資産の識別子の形は、列挙のコマンドを書く適用先の製品が決める
- OKF の `resource` は URI を想定するが、この値は URI ではない。根はリポジトリ根で、index.md のバンドル根とは異なる

## 根拠

OKF と同じ名前にすれば、グラフの検証のツールを持たない読み手も、その item がどの資産を説明しているかを
読み取れる。

値をテスト資産の列挙と同じ文字列にすれば、変換せずに 1:1 を比べられる。
[テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](test-assets-listed-by-configured-sources.md) が、
資産識別子を test_case の `resource` と同じ表記にすると決めており、これと対になる。

文書の置き場所を根にすると、ファイルの値がすべて `../` で始まり、比べる前に変換が要る。ファイルで
表せない資産は URI で表せず、URI にすると値の規則が 2 つに割れる。

## 棄却した代替案

### 旧キーを残し、`resource` を併記する

同じ値を 2 つのキーに書くことになり、片方だけを直す食い違いが起きる。

### 値を OKF の URI に寄せる

テスト資産の列挙と比べる前に変換が要る。ファイルで表せない資産は URI で表せない。
