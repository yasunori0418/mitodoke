---
id: "UBQ-47ef0d7a-7fdf-4101-8911-9cf1ca4afd7f"
type: ubiquitous_term
name: "silence"
description: "脅威が起きたときに、それに気付けるかどうかという性質。"
name_ja: "沈黙性"
avoid:
  - "気付かれにくさ"
section: inspection
status: stable
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:40:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:19:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:16:01+09:00"
---
# silence

## Definition

The property of a threat of whether anyone can notice it when it happens. Silence is not
scored on the built-in scoring axes `likelihood` and `impact`. A product that scores it
adds a scoring axis for it; a product that does not writes it in the body of each risk as
prose, so the information is kept.

## Avoid

- 気付かれにくさ: names only one end of the property, as an everyday phrase. Write 沈黙性.

## 定義

脅威が起きたときに、それに気付けるかどうかという性質。組み込みの採点の軸 `likelihood` と `impact`
では採点しない。採点する製品はそのための採点の軸を追加し、追加しない製品は各リスクの本文に散文で
書く。こうすると情報は失われない。

## 避ける表現

- 気付かれにくさ: 性質の片方の端だけを指す日常的な言い回し。沈黙性と書く。
