---
id: "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
type: design
name: "時刻の読み書きと比較を共通のモジュールに置く"
description: "generated.at と verified[].at の時刻を受け付ける書式、書く書式、時刻としての比べ方を共通のモジュールの 1 か所に置き、検査と new と verify と fresh が同じものを使う"
section: product-scope
status: stable
satisfies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-24T23:37:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:19:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:34+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:11+09:00"
---
# 時刻の読み書きと比較を共通のモジュールに置く

## 設計

`generated.at` と `verified[].at` の時刻の読み書きと比較は、小さな共通のモジュールの 1 か所に置く。
OKF のキーの検査、`new` と `verify` の書き込み、`fresh` と `check` の鮮度の比較は、どれもこのモジュールを
使い、時刻を自分で読み書きしない。

### 受け付ける書式

- UTC オフセット付きの ISO 8601 を受け付ける。小数の秒と `Z` も受け付ける。受け付ける形は
  `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形に限る
- 現在時刻より厳密に後の `generated.at` と `verified[].at` は、OKF のキーの値の違反にする。現在時刻と同じ時刻は
  違反にしない

### 書く書式

`new` が書く `generated.at` と、`verify` が書く `verified[].at` は、実行した環境のローカルの UTC
オフセットを付けた、秒までの形にする（例 `2026-11-23T13:45:23+09:00`）。ローカルのオフセットがゼロのときも `Z` を
使わず `+00:00` と書き、オフセットは常に符号と時と分の数値で書く。2 つのサブコマンドは、この
モジュールの同じ書き方を使うので、書く形が食い違わない。`new` の `generated.at` は、実行の開始の時刻（エンベロープの
`startedAt` と同じ時刻とオフセット）を書く。`verify` の `verified[].at` は、記録の時点で時計を読んだ時刻を書く。エディタを開くときは、
開く前に読む。

### 比べ方

- 時刻は、文字列ではなく時刻として読んで比べる。オフセットの違う時刻を並べても、順序を誤らない
- `generated.at` の表記だけを書き換えて同じ時刻を指しているときは、変わっていないとみなす

## 出典

根拠の決定は次の ADR が持つ。

- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [UTC オフセットがゼロのときも、時刻を +00:00 の数値のオフセットで書く](../adr/zero-utc-offset-written-as-plus-zero.md)
- [現在時刻と同じ時刻は違反にせず、現在時刻より厳密に後の時刻だけを違反にする](../adr/timestamp-equal-to-now-not-a-violation.md)
- [受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る](../adr/timestamp-accepted-form-limited-to-extended-format-with-seconds.md)
