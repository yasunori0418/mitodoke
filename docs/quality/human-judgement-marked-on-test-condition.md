---
id: "QA-05493ea1-6af7-43b6-97bc-051bbb6fd8d1"
type: quality
name: "人が最終的に判断する test_condition は、human_judgement に理由を書いて一覧にする"
description: "test_condition は機械で確かめるのを既定にし、人が最終的に判断するものだけが human_judgement に理由の 1 文を持ち、それを情報として一覧にする。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T22:08:01+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:09:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:49:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:23:28+09:00"
---
# 人が最終的に判断する test_condition は、human_judgement に理由を書いて一覧にする

## 仕様

AI エージェントによる開発の速度を保つため、`test_condition` は機械で確かめるのを既定にする。人が最終的に合否を判断する `test_condition` は、
理由の 1 文を値にした `human_judgement` を持ち、`human_judgement` を書くのはそれらだけにする。理由の無い `human_judgement` は書かない。書き方は `requirement` の
`risk_exempt` と同じにする。

`human_judgement` を持つ有効な `test_condition` は、人が最終的に判断するものの一覧として機械的に出す。一覧は人の
判断が要る範囲を示す情報で、未カバーではない。人が行うテストの `test_case` は、手順書かテストチャーターの
ファイルを `resource` で指す。

## 出典

根拠の決定は次の ADR が持つ。

- [test_condition に、人が最終的に判断する理由の human_judgement を持たせる](../adr/test-condition-human-judgement.md)
