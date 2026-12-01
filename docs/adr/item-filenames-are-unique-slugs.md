---
id: "ADR-bed2c596-4466-404e-8519-a1176797dfab"
type: adr
name: "item のファイル名を同じディレクトリで一意な slug だけにする"
description: "item のファイル名は `<slug>.md` だけにし、日付と UUID を含めない。slug は同じディレクトリで一意にし、起票は既存の出力先を拒み、並列の作業での衝突はマージで検出する。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した"
justifies:
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
supersedes:
  - "ADR-12bab183-d9d7-4210-a45b-c4e6568f297b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:40:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:11:21+09:00"
---
# item のファイル名を同じディレクトリで一意な slug だけにする

- ステータス: stable
- 日付: 2026-11-30
- 関連: [フル ID は frontmatter だけに書き、item にはリンクで触れる](full-ids-in-frontmatter-only.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した

## 背景

item のファイル名に日付とフル UUID が入っていると、URL・ファイル一覧・`index.md` のリンクの先頭が
日付と乱数で埋まり、初めて読む人は item を名前で探せない。

ID は frontmatter の `id:` が持ち、グラフの検証はファイル名を見ない。ファイル名に ID を書かなくても、
グラフの検証の結果は変わらない。

## 決定

item のファイル名は `<slug>.md` にし、日付と UUID を含めない。

- slug は同じディレクトリの中で一意にする。起票は、出力先が既に存在すれば拒否する
- `index` は生成物の `index.md` と同じ名前になるので、slug に使えない
- 並列の作業が同じディレクトリに同じ slug を起こすと、起票では検出できない。この場合はマージの
  add/add 衝突で検出し、片方を改名する。ここは防がずに受け入れる

## 根拠

ファイル名が slug だけなら、URL・一覧・リンクの文字列から内容の見当がつく。ファイル名から ID を
読む用途は、frontmatter の `id:` を grep すれば代わりが利く。

slug の重複は UUID と違って起こりうる。ただし、起きても起票の拒否かマージの衝突で表に出る。
既存の item が気付かないうちに上書きされることはない。

## 棄却した代替案

### ファイル名にフル ID を残す

slug の重複は構造的に起きないが、長く読みにくいファイル名がそのまま残り、背景の問題が解けない。
ファイル名から ID を読む用途は、frontmatter の `id:` を grep すれば代わりが利く。

### `generated.at` 順の index.md

日付を外したあとの時系列の並びとして検討した。`generated.at` は本文を最後に変えた時刻で、
作成日ではない。`index.md` の並びは slug 順のままにし、時系列は ADR 本文の「日付」の行と
コミットの履歴で追う。
