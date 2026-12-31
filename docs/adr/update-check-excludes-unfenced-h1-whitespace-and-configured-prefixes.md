---
id: "ADR-78303c64-c0db-43c7-aa6a-ed7c4f9a3b3c"
type: adr
name: "更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める"
description: "generated の更新漏れの比較で、frontmatter の外の行から固定で除くのはコードフェンスの外の H1 の行と空白だけの差の 2 つにし、ほかに除く行は設定に書いた行の先頭の文字列の一覧で決め、一覧の既定は空にする。"
section: verification
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
supersedes:
  - "ADR-fe666db8-5b9b-48f1-adbc-c886343829f7"
  - "ADR-3e50bc72-cfe5-4b61-9e1c-bc3640321e4f"
references:
  - "ADR-7622d793-a5fa-4fdf-bab7-554e90ccae14"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:09+09:00"
---
# 更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める

- ステータス: stable
- 日付: 2026-12-20
- 関連: [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md), [mitodoke 自身の文書では、- ステータス: で始まる行を更新漏れの比較から除く](own-docs-exclude-status-line-from-update-check.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める ADR と、更新漏れの比較で除く H1 の行は、コードフェンスの外の行に限る ADR を書き直した

## 背景

generated の更新漏れの検査は、frontmatter の外の行を基準の側と比べ、本文が変わったかを判定する
（[generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)）。
この比較には、変わっても `generated` を更新しない行がある。どの行を差に数えないかを決める必要がある。

文書の冒頭に状態を写す行のように、1 つの製品の文書の書式に合わせた行もある。コードフェンスの中には、シェルの
コメントやコードの例のように、見出しでないのに `# ` で始まる行がある。

## 決定

frontmatter の外の行の比較で、固定で除くのは次の 2 つにする。

- コードフェンスの外の、`# ` で始まる H1 の行
- 空白だけの差

コードフェンスの中の行は、`# ` で始まっていても H1 の行とみなさず、比較から除かない。フェンスの定義は
Markdown に従う。

そのほかに除く行は、設定に「行の先頭の文字列」の一覧として書く。一覧のどれかで始まる行を、比較から除く。
一覧の既定は空にする。

## 根拠

H1 の行は item の `name` を写した行で、どの製品でも本文の中身でない。写しただけの変更では `generated` を
更新しない。空白だけの差は意味を変えない。この 2 つは文書の書式に依らないので、固定で除く。

除くのは `name` を写した見出しである。フェンスの中のシェルのコメントやコードの例は、本文の中身である。

ほかに `generated` を更新しない行は、適用先の製品の文書の書式で決まる。設定に書けば、1 つの製品の書式を
すべての製品の規則にせずに、製品ごとの書式に合わせられる。既定を空にすれば、書式を前提にしない。

## 棄却した代替案

### `- ステータス:` で始まる行も固定で除く

1 つの製品の文書の書式が、すべての製品の規則になる。

### 除く行をすべて設定から導き、固定を置かない

H1 は item の `name` を写した行で、どの製品でも本文の中身でない。設定に書き忘れると、名前を直しただけで
更新漏れとして挙がる。

### 字面どおり、フェンスの中でも `# ` で始まる行はすべて除く

コードの例のコメントを直しても `generated` の更新を求めず、更新漏れを見逃す。
