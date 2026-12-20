---
id: "ADR-fe666db8-5b9b-48f1-adbc-c886343829f7"
type: adr
name: "更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める"
description: "generated の更新漏れの比較で、frontmatter の外の行から固定で除くのは H1 の行と空白だけの差の 2 つにし、ほかに除く行は設定に書いた行の先頭の文字列の一覧で決め、一覧の既定は空にする。"
section: verification
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
supersedes:
  - "ADR-ccf336c8-561f-436a-95c5-e42bc4fc3451"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:51:54+09:00"
---
# 更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `# ` で始まる H1 の行を固定で除く → コードフェンスの外の行に限る決定に変えて [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
> - 空白だけの差を固定で除く → [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
> - ほかに除く行は、設定の「行の先頭の文字列」の一覧で決める → [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
> - 一覧の既定は空にする → [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [generated の更新漏れの検査は、frontmatter の specification とテスト設計の対の JSON も本文に数える](generated-update-check-includes-paired-test-design-json.md), [generated の更新漏れの検査は、merge-base との差分で、frontmatter の specification とテスト設計の対の JSON も本文に数える](generated-update-check-body-includes-specification-and-paired-json.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定。generated の更新漏れの検査は、frontmatter の specification とテスト設計の対の JSON も本文に数える ADR のうち、比較から除く行の決定を書き直した

## 背景

generated の更新漏れの検査は、frontmatter の外の行を基準の側と比べ、本文が変わったかを判定する。この
比較では、差に数えない行がある。前の ADR は、`# ` で始まる H1 の行、`- ステータス:` で始まる行、空白だけの
差の 3 つを固定で除いていた。

`- ステータス:` の行は、ADR の本文の冒頭にステータスを書く、という 1 つの文書の書式に合わせた規則である。
要件は、除く行を固定にするか設定から導くかを保留していた。

## 決定

frontmatter の外の行の比較で、固定で除くのは次の 2 つにする。

- `# ` で始まる H1 の行
- 空白だけの差

そのほかに除く行は、設定に「行の先頭の文字列」の一覧として書く。一覧のどれかで始まる行を、比較から除く。
一覧の既定は空にする。

## 根拠

H1 の行は item の `name` を写した行で、どの製品でも本文の中身でない。写しただけの変更では `generated` を
更新しない。空白だけの差は意味を変えない。この 2 つは文書の書式に依らないので、固定で除く。

ほかに `generated` を更新しない行は、適用先の製品の文書の書式で決まる。設定に書けば、1 つの製品の書式を
すべての製品の規則にせずに、製品ごとの書式に合わせられる。既定を空にすれば、書式を前提にしない。

## 棄却した代替案

### 3 つとも固定で除く（前の ADR のまま）

`- ステータス:` という 1 つの製品の文書の書式が、すべての製品の規則になる。

### 除く行をすべて設定から導き、固定を置かない

H1 は item の `name` を写した行で、どの製品でも本文の中身でない。設定に書き忘れると、名前を直しただけで
更新漏れとして挙がる。

### 保留のまま、再確認と人の確認の epic に送る

要件の曖昧さと文書どうしの食い違いを片づける作業の枠を決めたときに、この点も送らずに決めると決めていた。
