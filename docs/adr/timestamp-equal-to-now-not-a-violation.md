---
id: "ADR-3144f2ac-7b9c-49df-a723-efed587cb148"
type: adr
name: "現在時刻と同じ時刻は違反にせず、現在時刻より厳密に後の時刻だけを違反にする"
description: "generated.at と verified[].at が現在時刻と同じときは違反にせず、現在時刻より厳密に後のときだけ OKF のキーの値の違反にする。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
references:
  - "ADR-ebb5a01a-8a40-4661-b253-7862b8b00afd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:24+09:00"
---
# 現在時刻と同じ時刻は違反にせず、現在時刻より厳密に後の時刻だけを違反にする

- ステータス: stable
- 日付: 2026-12-04
- 関連: [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../requirements/okf-key-inspection.md)
は、現在時刻より先の `generated.at` と `verified[].at` を OKF のキーの値の違反にする。現在時刻と同じ時刻を
違反にするかは決まっていなかった。

## 決定

現在時刻と同じ時刻は違反にしない。現在時刻より厳密に後の時刻だけを違反にする。比べ方は、ほかの時刻の比較と同じく
時刻として読んで比べる。

## 根拠

要件の文面は、境界を含まないときを「より先」、境界を含むときを「以降」と書き分けている。「より先」は同じ時刻を
含まない。写した契約テストの比較も同じ時刻を違反にしない。同じ時刻を違反にすると、item を書いた直後の `check`
が違反を出すことがある。

## 棄却した代替案

### 同じ時刻も違反にする

要件の「より先」と「以降」の書き分けに合わない。item を書いた直後の `check` が違反を出すことがある。
