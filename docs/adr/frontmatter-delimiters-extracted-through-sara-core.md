---
id: "ADR-f507f98d-5111-44ee-9b56-ac0da7557df4"
type: adr
name: "frontmatter の区切りの切り出しを sara-core に委ね、frontmatter の層は sara-core を呼ぶモジュールの関数を呼ぶ"
description: "frontmatter の --- の区切りの切り出しを sara-core の extract_frontmatter に委ね、frontmatter の層は sara-core を呼ぶモジュールが包む関数を呼んで、返った文字列をそのまま YAML として読む。"
section: product-scope
status: stable
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
  - id: "issue-236"
    resource: "https://github.com/yasunori0418/mitodoke/issues/236"
    title: "frontmatter の区切りの切り出しを sara-core の extract_frontmatter に置き換える"
  - id: "issue-215-plan"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215#issuecomment-7691943209"
    title: "#215 の計画 cli-common-modules の決定（2026-12-14）"
justifies:
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
  - "ADR-a98e9f22-f145-482e-8838-0ee5e2218482"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:36+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:47+09:00"
---
# frontmatter の区切りの切り出しを sara-core に委ね、frontmatter の層は sara-core を呼ぶモジュールの関数を呼ぶ

- ステータス: stable
- 日付: 2026-12-14
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](frontmatter-layer-reads-working-tree-items-and-base-side-documents.md), [sara-core を呼ぶモジュールが包む関数と外へ渡す型](../design/sara-core-module-surface.md), GitHub Issue #215, GitHub Issue #236
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

frontmatter の層は、文書の先頭の `---` の区切りを自分で切り出していた。sara-core の `extract_frontmatter` が
crate の外から呼べなかったためである。sara-core 0.12.7 では `parser` がこの関数を再公開し、crate の外から呼べる。

`extract_frontmatter` は区切りの間の行を改行でつないで返すので、末尾の改行が無く、CRLF が LF になる。このため、
最後のキーの値がブロックスカラーのときだけ、自前の切り出しと読む値が変わる。sara-core が item を読むときも、
同じ文字列を読む。

sara-core を直接使うのは sara-core を呼ぶモジュールだけで、sara-core の型はそのモジュールの外へ出さないと決めている。

## 決定

frontmatter の `---` の区切りの切り出しを、sara-core の `extract_frontmatter` に委ねる。sara-core を呼ぶ
モジュールがこの関数と `has_frontmatter` を包む関数を持ち、frontmatter の層はその関数を呼ぶ。frontmatter の層が
sara-core を呼ぶモジュールから使うのは、この関数だけにする。

sara-core が返した文字列は、そのまま YAML として読む。最後のキーの値がブロックスカラーのときに読む値が変わる
ことは受け入れる。

包む関数は sara-core の誤りを、開きの区切りの誤り、閉じの区切りが無いこと、それ以外の誤り（メッセージを持つ）の
3 つに写す。

## 根拠

切り出しを委ねれば、切り出しの規則を sara-core と mitodoke の 2 か所に持たずに済み、frontmatter の層が読む
文字列が sara-core の読む文字列と同じになる。

frontmatter の層が切り出しを呼べば、「切り出す」と「YAML として読む」の 2 段を、frontmatter を読む呼び出し元が
それぞれ並べずに済む。frontmatter が無い文書の扱いが、呼び出し元ごとに分かれない。

写せない誤りをメッセージを持つ別の区別にすれば、sara-core が新しい誤りを返すようになっても、誤った理由を
利用者に示さない。

## 棄却した代替案

### 置き換えずに自前の切り出しを続ける

読む値は変わらないが、切り出しの規則を 2 か所に持ち続ける。

### 判定だけを sara-core に委ね、YAML の部分は自前で切り出す

自前の切り出しが残り、規則を 1 か所にする目的を果たさない。

### 読み込みを 1 つにまとめるモジュールが切り出し、YAML の部分を frontmatter の層へ渡す

「切り出す」と「YAML として読む」の 2 段を、frontmatter を読むすべての呼び出し元が自分で並べることになり、
frontmatter が無い文書の扱いが呼び出し元ごとに分かれうる。

### 切り出しから YAML の読み取りまでを sara-core を呼ぶモジュールへ移す

決めてある層の分け方を変えることになり、変える理由が切り出しの置き換えのほかに無い。

### 誤りを 2 つだけにし、sara-core のほかの誤りを「閉じの区切りが無い」に写す

sara-core のバージョンが上がって別の誤りが返るようになったときに、誤った理由を利用者に示す。
