---
id: "TC-661bc6a0-d5be-44ff-b6d0-5c5525a5b7de"
type: test_condition
name: "gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない"
description: "gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない"
status: stable
mitigates:
  - "RISK-915697df-42e9-4d4e-baa3-72153ff25268"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:21+09:00"
---

# gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない

## 検証のテーマ

`gap` が design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しないことを確かめる。
[組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする](../../requirements/builtin-relations-and-guaranteed-chain.md) は、保証する連鎖を requirement → risk → test_condition → test_case とし、design を未カバーの
指標に数えないことを定める。

拾う失敗の向きは、[gap が deprecated の item や片方の端が deprecated の辺を数え、欠けを見逃すか余分に報告する](../../risks/gap-miscounts-valid-items-and-edges.md) のうち、design を連鎖の必須の中継点として数え、risk を持たない design を
余分に報告する向きである。

risk を持たない design を置いた fixture で、design が報告に出ないことを確かめれば合否が決まるので、テスト
設計を持たない。
