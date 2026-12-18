---
id: "QA-927c1c38-06b7-4980-baf1-d354a9470203"
type: quality
name: "sara は配る CLI の版が上がるときに組み込む版も上げ、同じタグに揃える"
description: "sara のタグを上げる時機と、上げるときに組み込む版と配る版を同じタグに揃えて確かめる手順を定める。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-18T20:53:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:13:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:50:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:27:00+09:00"
---
# sara は配る CLI の版が上がるときに組み込む版も上げ、同じタグに揃える

## 仕様

flake の input の更新で配る sara の CLI の版が上がるときは、同じ pull request で、組み込む sara-core
（Cargo.lock）を同じタグへ上げる。配る CLI だけ、または組み込む sara-core だけを上げない。

その pull request では、受け入れテストと、mitodoke 自身の文書に対する `mitodoke check` を成功させる。
同じ pull request で揃えられないときは、sara の CLI が上がる input の更新を見送る。

mitodoke に要る修正が upstream の sara に無いときは、fork から upstream へ pull request を出し、
取り込まれたタグで上げる。

## 出典

根拠の決定は次の ADR が持つ。

- [sara は配る CLI の版が上がるときに組み込む版も上げ、Cargo.lock と flake の input を同じタグに揃える](../adr/sara-core-upgraded-when-shipped-cli-is-upgraded.md)
