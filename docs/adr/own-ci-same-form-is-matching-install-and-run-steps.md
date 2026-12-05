---
id: "ADR-48b54b79-bb7a-4b05-9af9-9b14065279c2"
type: adr
name: "自身の CI と README の例の同じ形は、mitodoke を入れる段とサブコマンドを呼ぶ段のコマンド行の一致とする"
description: "mitodoke 自身の CI と README の workflow の例が同じ形であるとは、mitodoke を入れる段とサブコマンドを呼ぶ段のコマンド行が一致することとし、製品ごとに違う段は比べない。"
section: distribution
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "2026-12-04 の grilling（issue #160 の項目 31）で確定"
justifies:
  - "REQ-af47f52f-4ff5-4298-8746-6b5e8b76ce52"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:45+09:00"
---
# 自身の CI と README の例の同じ形は、mitodoke を入れる段とサブコマンドを呼ぶ段のコマンド行の一致とする

- ステータス: stable
- 日付: 2026-12-04
- 関連: [CI 向けには CLI と workflow の例だけを用意し、action は配らない](ci-integration-by-cli-and-workflow-example.md), GitHub Issue #160
- 起点: 2026-12-04 の grilling（issue #160 の項目 31）で確定

## 背景

mitodoke は CI 連携を、CLI と README の GitHub Actions の workflow の例で提供し、mitodoke 自身の CI を例と同じ
形で動かすと決めている。しかし、この「同じ形」に、機械で比べられる定義が無かった。自身の CI が例と同じ形で
動くことを確かめる test_condition は「機械で突き合わせる」と書いていて、何を突き合わせるかが決まらないと
確かめられない。

## 決定

mitodoke 自身の CI と README の workflow の例が「同じ形」であるとは、mitodoke を入れる段と、mitodoke の
サブコマンドを呼ぶ段のコマンド行が一致することを指す。checkout、キャッシュ、トークンのような、製品ごとに違う
段は比べない。

## 根拠

自身の CI を例と同じ形で動かす理由は、例が古くなりにくくなることにある。例が古くなるのは、mitodoke の入れ方か
サブコマンドの呼び方が変わったときである。この 2 つの段のコマンド行が一致していれば、自身の CI が成功する
限り、例の入れ方と呼び方も動く。

## 棄却した代替案

### README の例と自身の workflow のファイルを丸ごと一致させる

例と自身の workflow のファイル全体を一致させる案。自身の CI に固有の設定（キャッシュのトークン、履歴の取り方、
ほかの job）が例に入り、適用先の製品が写しにくくなるので採らない。

### 「同じ形」を定義せず、人の判断にする

「同じ形」かどうかを、人が読んで判断する案。自身の CI と例を機械で突き合わせると書いた test_condition と
食い違うので採らない。
