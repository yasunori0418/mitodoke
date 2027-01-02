---
id: "TC-53f4ffa6-7145-4e1d-ab39-a6773c68f606"
type: test_condition
name: "時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす"
description: "時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-e02521f8-3dba-4ecc-b7d2-c87e485ed271"
  - "RISK-9ed4873c-9822-4f24-bcee-279cc363b2cf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:24:24+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:56:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:05+09:00"
---

# 時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす

## 検証のテーマ

時刻が文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じと
みなすことを確かめる。
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
は `generated.at` と `verified[].at` を時刻として読んで比べることを、
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
は `generated.at` の表記だけを書き換えて同じ時刻を指すときに変わっていないとみなすことを定める。比べ方は
[時刻の読み書きと比較を共通のモジュールに置く](../../design/timestamp-reading-writing-and-comparison.md) の「比べ方」
が 1 か所に置く。

次の 2 つの risk の向きを拾う。どちらも「時刻を時刻として比べる」という比べ方の 1 つの不変条件に当たる。

- [時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](../../risks/timestamp-misread-or-compared-as-string.md)
  の、文字列として比べてオフセットの違う時刻の順序を誤る向き。この risk の採点はこの向きによる
- [generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る](../../risks/generated-update-omission-misjudged.md)
  の、表記だけを書き換えた同じ時刻を変わったとみなす向き

## テスト設計

技法は `equivalence_partitioning` にした。比べた結果は「比べる 2 つの時刻の表記」の同値クラスで決まり、それを
「比べる検査」の 3 つの比較のそれぞれで確かめれば足りるからである。因子は前記の 2 つの要件の文面から取った。
「比べる検査」には、再確認待ちの判定と generated の更新漏れの判定に加えて、item の基準時刻を決める比較
（`generated.at` と、それ以降の `verified[].at` のうち最も新しいものを選ぶ）を置いた。基準時刻の算出だけを文字列で
比べる誤りは、再確認待ちの判定の水準では見分けにくい。基準時刻は外から直接見えないので、この水準は再確認待ちの
判定の結果で観測する。下流の item に UTC オフセットの違う `verified[].at` を 2 つ置いて文字列の順と時刻の順を
逆にし、上流の `generated.at` を 2 つの時刻の間に置く。下流の `generated.at` は、ほかの 3 つの時刻のどれよりも前に
置く。時刻として比べれば遅い方の `verified[].at` が基準時刻になって下流は再確認待ちにならず、文字列として比べると
早い方を選んで再確認待ちになる。

「違う UTC オフセットで、文字列の順と時刻の順が逆になる」水準が、
[時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](../../risks/timestamp-misread-or-compared-as-string.md)
の誤りを拾う唯一の水準である。同じオフセットの時刻どうしでは、文字列として比べても正しく働くので誤りが表に出ない。
[generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る](../../risks/generated-update-omission-misjudged.md)
の誤りは、「違う表記で、同じ時刻を指す」水準を generated の更新漏れの判定と組み合わせて拾う。
