---
id: "REQ-f319e7d0-8a0b-4c3f-92fc-b855e7e90652"
type: requirement
name: "組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする"
description: "組み込みの relation を上流の 8 つと peer の 3 つとし、relation ごとの張り元と張り先の型を定め、保証する連鎖を requirement → risk → test_condition → test_case として design を任意の中継点にする。"
section: model-config
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-23T11:38:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:33+09:00"
---
# 組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする

## 仕様

`docs/model.yaml` で `primary` が true の組み込みの relation は、上流の relation 8 つと peer の relation 3 つとする。`primary` が false の relation は、この 11 個それぞれの `inverse` として `docs/model.yaml` が定める逆向きの relation である。relation ごとの張り元の型と
張り先の型は、次の表のとおりとする。

| relation | 向き | 張り元の型 | 張り先の型 |
|---|---|---|---|
| `refines` | 上流 | `use_case` | `solution` |
| `derives_from` | 上流 | `requirement` | `use_case` |
| `derives_from` | 上流 | `quality`・`test_plan` | `solution` |
| `satisfies` | 上流 | `design` | `requirement`・`test_plan` |
| `satisfies` | 上流 | `infrastructure` | `quality`・`design` |
| `threatens` | 上流 | `risk` | `requirement`・`design` |
| `mitigates` | 上流 | `test_condition` | `risk` |
| `covers` | 上流 | `test_case` | `test_condition` |
| `follows` | 上流 | `test_case` | `test_plan` |
| `justifies` | 上流 | `adr` | `requirement`・`design`・`infrastructure`・`quality`・`test_plan` |
| `depends_on` | peer | `requirement`・`design`・`quality`・`test_plan`・`infrastructure` | 張り元と同じ型 |
| `supersedes` | peer | `adr` | `adr` |
| `references` | peer | `adr` | `adr` |

保証する連鎖は `requirement` → `risk` → `test_condition` → `test_case` とする。`design` はこの連鎖の任意の
中継点にする。

- `requirement` に `design` を必須にしない
- `risk` を持たない `design` は正常とする
- 未カバーの指標に `design` を数えない

## 出典

relation と、その張り元と張り先の型は `docs/model.yaml` が定める。保証する連鎖の決定は次の ADR が持つ。

- [保証する連鎖は requirement → risk → test_condition → test_case とし、design は任意の中継点にする](../adr/guaranteed-chain-design-optional.md)
