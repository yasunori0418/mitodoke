---
id: "QA-927c1c38-06b7-4980-baf1-d354a9470203"
type: quality
name: "sara は必要なときに上げ、組み込む版と配る版を同じタグに揃える"
description: "sara のタグを上げる時機と、上げるときに組み込む版と配る版を同じタグに揃えて確かめる手順を定める。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-21T16:30:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:13:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:50:49+09:00"
---
# sara は必要なときに上げ、組み込む版と配る版を同じタグに揃える

## 仕様

sara のタグは、mitodoke に要る機能や修正が新しいタグに入ったときにだけ上げる。新しいタグが出た
ことだけを理由には上げない。

上げるときは、組み込む sara-core（Cargo.lock）と配る sara の CLI（flake の input）を、1 つの
pull request で同じタグへ揃える。その pull request では、受け入れテストと、mitodoke 自身の文書に
対する `mitodoke check` を成功させる。

mitodoke に要る修正が upstream の sara に無いときは、fork から upstream へ pull request を出し、
取り込まれたタグで上げる。

## 出典

根拠の決定は次の ADR が持つ。

- [sara は必要なときに上げ、Cargo.lock と flake の input を同じタグに揃える](../adr/sara-upgraded-when-needed.md)
