---
id: "TC-d1bd90d7-997c-4016-8854-cb5acd0cd9ea"
type: test_condition
name: "new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く"
description: "new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-e02521f8-3dba-4ecc-b7d2-c87e485ed271"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:59:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:24+09:00"
---

# new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く

## 検証のテーマ

`new` が書く `generated.at` と `verify` が書く `verified[].at` が、実行した環境のローカルの UTC オフセットを付けた
秒までの同じ形になることを確かめる。
[generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md)
と [verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
がこの形を定め、[時刻の読み書きと比較を共通のモジュールに置く](../../design/timestamp-reading-writing-and-comparison.md)
の「書く書式」が書き方を 1 か所に置く。

[時刻を文字列として比べるか、受け付ける書式を取りこぼし、検査と書き込みで時刻の扱いが食い違う](../../risks/timestamp-misread-or-compared-as-string.md)
の向きのうち、`new` と `verify` がこの形と違う形で書く向きを拾う。

## テスト設計

技法は `equivalence_partitioning` にした。書く形は「実行環境のローカルの UTC オフセット」の同値クラスごとに
1 つの値で確かめれば足り、それを「時刻を書くサブコマンド」の 2 つで確かめるからである。因子は前記の 2 つの要件の
文面から取った。

ローカルの UTC オフセットがゼロのときも `Z` を使わず `+00:00` と書くと、[時刻の読み書きと比較を共通のモジュールに置く](../../design/timestamp-reading-writing-and-comparison.md)
の「書く書式」が決めている。そのためゼロのオフセットの水準を入れた。
