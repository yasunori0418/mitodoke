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
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:42:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:47:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:18+09:00"
---
# OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する

## 仕様

OKF のキー（`generated`・`verified`・`sources`・`stale_after`）は、型によって受け付けを分けず、
どの型の item でも受け付ける。受け付けたキーは、形と値が OKF v0.2 の定義に従っているかを
構造の契約として検査する。

時刻は、UTC オフセット付きの ISO 8601 を受け付ける。小数の秒と `Z` も受け付ける。受け付ける形は、
`YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形に限る。現在時刻より先の
`generated.at` と `verified[].at` は、違反にする。

`sources` の要素は `resource` を持つ。`resource` のキーの欠けと、文字列でない値は違反にし、空の文字列は違反にしない。任意の
キーは、`last_modified` と `usage_window` の時刻の書式だけを見る。`generated` と、`verified` と `sources` の要素の中にある、
OKF の定義に無いキーは違反にしない。

値が null のキーは、宣言のあるキー（OKF のキーを含む）に限り、キーが無いのと同じに扱う。任意のキーなら
違反にせず、必須のキーならキーの欠けに数える。
`solution` の `stale_after` のキーの欠け・null・文字列でない値は、読み飛ばしになるので、次の表に入らない。

### 誤りを数える項目

OKF のキーの誤りは、構造の契約の「frontmatter の形」「OKF のキーの形と値」「OKF に重ねる制約」の 3 つの項目のうち、次の表の
1 つにだけ数える。「OKF に重ねる制約」の中身は [OKF の定義に重ねて 5 つの制約を持つ](constraints-on-top-of-okf.md) と
[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](generated-by-format.md) が定める。

| キー | 誤り | 数える項目 |
|---|---|---|
| `generated` | キーの欠け | OKF に重ねる制約 |
| `generated` | mapping でない値 | frontmatter の形 |
| `generated` の `by` と `at`、`verified` の要素の `by` と `at` | キーの欠け | OKF に重ねる制約 |
| `generated` の `by` と `at`、`verified` の要素の `by` と `at` | 文字列でない値 | frontmatter の形 |
| `generated.by` | 空の文字列と、二重引用符・バックスラッシュ・改行を含む値 | OKF に重ねる制約 |
| `generated.at` と `verified` の要素の `at` | 受け付けない書式（空の文字列を含む）、存在しない日時、現在時刻より先の時刻 | OKF のキーの形と値 |
| `verified` | リストでない値 | OKF に重ねる制約 |
| `verified` | mapping でない要素 | frontmatter の形 |
| `verified` の要素の `by` | 空の文字列 | OKF のキーの形と値 |
| `stale_after` | 文字列でない値、受け付けない書式、存在しない日時 | OKF のキーの形と値 |
| `sources` | リストでない値、mapping でない要素、`resource` の誤り、時刻の書式の誤り | OKF のキーの形と値 |

`solution` の空の文字列の `stale_after` は、構造の契約の「`sara check`」の項目だけに数える。ほかの型の空の文字列の
`stale_after` は、受け付けない書式である。

## 出典

根拠の決定は次の ADR が持つ。

- [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](../adr/okf-keys-accepted-on-all-types.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る](../adr/timestamp-accepted-form-limited-to-extended-format-with-seconds.md)
- [1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる](../adr/violations-counted-per-contract-except-okf-key-shapes.md)
- [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](../adr/null-values-absent-only-for-declared-frontmatter-keys.md)
- [sources の要素は、resource があることと時刻の書式だけを確かめる](../adr/sources-checked-for-resource-and-timestamp-format-only.md)
- [verified の要素の空の by を、OKF のキーの値の違反にする](../adr/empty-verified-actor-violates-okf-key-value.md)
- [generated・verified・sources の中の、OKF の定義に無いキーを違反にしない](../adr/undefined-keys-inside-okf-keys-not-inspected.md)

OKF v0.2 の仕様は [GoogleCloudPlatform/open-knowledge-format の SPEC.md](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md) にある。検査に使う節は次のとおりである。

- actor: §7
- `generated.at` と `verified`: §5.2
- `status`: §5.4
- `stale_after`: §5.5
- `sources`: §5.1
- 時刻（UTC オフセット付きの ISO 8601）: §5
