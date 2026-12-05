---
id: "TC-b14f919e-d329-4bf4-b179-3c3f5fb90e85"
type: test_condition
name: "mitodoke 自身の CI は、README の workflow の例と同じ手順で mitodoke を入れて動かす"
description: "mitodoke 自身の CI は、README の workflow の例と同じ手順で mitodoke を入れて動かす"
status: stable
mitigates:
  - "RISK-2dac132a-a227-45b8-94f7-21c3492c0f8d"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:00:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:12+09:00"
---

# mitodoke 自身の CI は、README の workflow の例と同じ手順で mitodoke を入れて動かす

## 検証のテーマ

mitodoke 自身の CI が、README の workflow の例と同じ手順で mitodoke を入れて動かすことを確かめる。
[CI 連携は CLI と workflow の例で提供する](../../requirements/ci-integration-form.md)
の「mitodoke 自身の CI は、例と同じ形で動かす」に当たる。README の例の手順と、`.github/workflows` の該当の
job の手順を機械で突き合わせる。突き合わせるのは、mitodoke を入れる段と、mitodoke のサブコマンドを呼ぶ段の
コマンド行である。checkout、キャッシュ、トークンのような、製品ごとに違う段は比べない。

[README の workflow の例が動かなくなるか、mitodoke 自身の CI と食い違う](../../risks/ci-example-diverges-from-own-ci.md)
のうち、自身の CI が例と違う形で動く向きを拾う。自身の CI が例と同じ手順で動いて毎回成功すれば、例が動かなく
なる向きも、自身の CI の失敗として表に出る。
