---
id: "TC-b4b40a2a-0405-4aa4-8cb1-0ccbcf479670"
type: test_condition
name: "時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified[].at を違反にする"
description: "時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified[].at を違反にする"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-e02521f8-3dba-4ecc-b7d2-c87e485ed271"
  - "RISK-ebcb52c9-5184-4b17-b952-d92b097a5c54"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T18:45:02+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:19+09:00"
---

# 時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified[].at を違反にする

## 検証のテーマ

時刻の読み取りが、UTC オフセット付きの ISO 8601 を小数の秒と `Z` も含めて受け付け、現在時刻より先の
`generated.at` と `verified[].at` を違反にすることを確かめる。
[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../../requirements/okf-key-inspection.md) がこの規則を
定め、[時刻の読み書きと比較を共通のモジュールに置く](../../design/timestamp-reading-writing-and-comparison.md) の
「受け付ける書式」が読み取りを 1 か所に置く。

次の 2 つの risk の向きを拾う。どちらも、時刻を読む共通のモジュールの受け付けの規則という 1 つの不変条件に当たる。

- [時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](../../risks/timestamp-misread-or-compared-as-string.md)
  の、小数の秒と `Z` を違反にするか、未来の時刻を通す向き
- [check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](../../risks/structural-violation-passes-check.md)
  の、OKF のキーの未来の時刻を見逃す向き

## テスト設計

技法は `equivalence_partitioning` にした。受け付けるかは「時刻の書式」と「現在時刻との前後」のそれぞれの同値
クラスで決まり、それを「時刻を持つキー」の 3 つで確かめれば足りるからである。因子は前記の要件の文面から取った。

要件は、受け付ける形を `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形に限る。そのため「時刻の
書式」に、この形の外にある秒の無い形、区切りの無い基本形式、空白の区切り、小文字の `t` と `z`、コロンの無い
UTC オフセット（`+0900`）、前後の空白を、無効なクラスとして入れた。

「時刻を持つキー」には `stale_after` も含めた。要件は書式の受け付けを OKF のキーの時刻のすべてに定めるが、
現在時刻より先を違反にするのは `generated.at` と `verified[].at` だけである。そのため「現在時刻との前後」の
クラスは対象のキーを名前に含め、`stale_after` は「時刻の書式」の因子とだけ組み合わせる。

現在時刻と同じ時刻は違反にしないと、[時刻の読み書きと比較を共通のモジュールに置く](../../design/timestamp-reading-writing-and-comparison.md) の「受け付ける書式」が決めている。
そのため「現在時刻との前後」に、同じ時刻の有効のクラスを入れた。この境界は、[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従い、時刻を扱うモジュールの単体のテストで現在時刻を引数で渡し、同じ時刻を違反にせず、それより後の時刻を違反に
することを確かめる。
