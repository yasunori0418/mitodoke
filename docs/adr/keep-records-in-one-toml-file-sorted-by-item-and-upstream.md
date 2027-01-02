---
id: "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
type: adr
name: "据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く"
description: "据え置きの記録は設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに TOML で置き、下流と上流の組ごとの表を ID の順に平らに並べ、git で管理し、置き場所を変える設定のキーは持たない。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
references:
  - "ADR-fc12224d-5990-4cac-bf2a-97b7d80f422b"
  - "ADR-37ca0d47-53ed-4b0f-b8c5-c4d73d0e0113"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:18:08+09:00"
---
# 据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md), [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

据え置きの記録は、下流と上流の組ごとに 1 件を残す
（[据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md)）。記録は複数のブランチで増え、
差分のレビューでも読まれる。どこに、どの形式で、どの単位に分けて置くかを決める必要がある。

## 決定

- 記録は、設定ファイルのあるディレクトリの `.mitodoke/keep.toml` の 1 つに、TOML で置く。git で管理する。置き場所を変える設定のキーは設けない
- 記録 1 件を、表の配列 `records` の表 1 つにして、平らに並べる。表のキーは `item`（下流の item の ID）、`upstream`（上流の item の ID）、`generated_at`（上流の `generated.at`）、`by`（記録した者）、`at`（記録した時刻）、`reason`（理由の文）とする
- 下流と上流の組 1 つに、記録は 1 つだけにする。同じ上流を 2 つの relation で指すときも 1 つにする
- 表は下流の ID の順に、同じ下流の中は上流の ID の順に並べる。順は ID の文字のコードポイントの順とし、表のあいだに空行を入れない
- `generated_at` と `at` は、TOML の日時の型でなく文字列で持つ

## 根拠

1 つのファイルにまとめても、下流の ID の順に並べれば、別の item への記録は離れた行に入る。マージの衝突は、隣り合う item の
ときに限られる。

記録 1 件が表 1 つにまとまっていれば、差分の 1 件だけを読んでも、どの下流のどの上流への判断かが分かる。

記録には上流の `generated.at` を書かれたままの値で残す
（[据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md)）。日時の型にすると、
道具が書式を書き換えうる。

## 棄却した代替案

### 下流の item ごとに 1 つのファイルを置く

ファイルが候補の数だけ増えて散る。

### 1 つのファイルを YAML で持つ

TOML は記録 1 件が `[[records]]` の表 1 つにまとまり、インデントの深さで意味が変わらないので、差分の 1 件を単独で読める。YAML は
引用符の無い値を数値・真偽値・null と読むことがある。TOML は文字列に引用符が要るので、ID や時刻の読み違いが起きにくい。

### 下流ごとの表の中に、上流の表の配列を入れる

入れ子の表の配列は、どの下流に属するかが行の位置で決まる。差分の 1 件だけを読んでも、どの下流への記録かが分からない。

### Markdown で持つ

基準のリビジョンとの比較は、設定ファイルのあるディレクトリの下のすべての Markdown を読むので、記録のファイルまで拾う。

### 置き場所を設定で変えられるようにする

使う場面がまだ無く、設定のキーと検証が増える。
