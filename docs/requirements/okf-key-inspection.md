---
id: "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
type: requirement
name: "OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する"
description: "OKF のキーをどの型の item でも受け付け、その形と値が OKF v0.2 の定義に従っているかを構造の契約として検査する。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T18:21:14+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:42:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:47:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:25+09:00"
---
# OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する

## 仕様

OKF のキー（`generated`・`verified`・`sources`・`stale_after`）は、型によって受け付けを分けず、
どの型の item でも受け付ける。受け付けたキーは、形と値が OKF v0.2 の定義に従っているかを
構造の契約として検査する。

時刻は、UTC オフセット付きの ISO 8601 を受け付ける。小数の秒と `Z` も受け付ける。受け付ける形は、
`YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形に限る。現在時刻より先の
`generated.at` と `verified[].at` は、違反にする。

## 出典

根拠の決定は次の ADR が持つ。

- [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](../adr/okf-keys-accepted-on-all-types.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る](../adr/timestamp-accepted-form-limited-to-extended-format-with-seconds.md)

OKF v0.2 の仕様は [GoogleCloudPlatform/open-knowledge-format の SPEC.md](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md) にある。検査に使う節は次のとおりである。

- actor: §7
- `generated.at` と `verified`: §5.2
- `status`: §5.4
- `stale_after`: §5.5
- `sources`: §5.1
- 時刻（UTC オフセット付きの ISO 8601）: §5
