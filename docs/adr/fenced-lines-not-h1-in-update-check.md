---
id: "ADR-3e50bc72-cfe5-4b61-9e1c-bc3640321e4f"
type: adr
name: "更新漏れの比較で除く H1 の行は、コードフェンスの外の行に限る"
description: "generated の更新漏れの比較で固定で除く H1 の行は、コードフェンスの外の行に限り、コードフェンスの中の # で始まる行は本文の変更に数える。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
references:
  - "ADR-fe666db8-5b9b-48f1-adbc-c886343829f7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:59+09:00"
---
# 更新漏れの比較で除く H1 の行は、コードフェンスの外の行に限る

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 除く H1 の行をコードフェンスの外の行に限り、フェンスの定義は Markdown に従う → [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
> - 前の ADR は置き換えない → 後継なし（撤回した。[更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md) が前の ADR を置き換えた）

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](generated-update-excluded-lines-fixed-and-configured.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

generated の更新漏れの比較では、frontmatter の外の行のうち、`# ` で始まる H1 の行と空白だけの差を固定で
除く。[更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](generated-update-excluded-lines-fixed-and-configured.md) が決めた規則で、H1 の行を除く根拠は、H1 の行が item の `name` を写した行で、本文の中身で
ないことである。

コードフェンスの中に `# ` で始まる行（シェルのコメントやコードの例）があるとき、その行も H1 の行として
除くかは決めていなかった。写した契約テストは、フェンスの中の `# ` の行だけを変えた item を挙げ、閉じた
フェンスの後ろの H1 だけを変えた item は挙げないことを期待している。

## 決定

比較から除く H1 の行は、コードフェンスの外の行に限る。コードフェンスの中の行は、`# ` で始まっていても
H1 の行とみなさず、比較から除かない。フェンスの定義は Markdown に従う。

[更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](generated-update-excluded-lines-fixed-and-configured.md) は置き換えない。その決定の「`# ` で始まる H1 の行」を Markdown の見出しと読めば、この決定でも
文面が変わらないためである。

## 根拠

除くのは `name` を写した見出しである。フェンスの中のシェルのコメントやコードの例は、本文の中身である。

## 棄却した代替案

### 字面どおり、フェンスの中でも `# ` で始まる行はすべて除く

コードの例のコメントを直しても `generated` の更新を求めず、更新漏れを見逃す。写した契約テストの期待も
読み替えることになる。

### 既存の ADR を丸ごと書き直して置き換える

既存の決定の「`# ` で始まる H1 の行」は、Markdown の見出しと読めばこの決定でも文面が変わらない。決定を
変えないので、置き換える理由が無い。
