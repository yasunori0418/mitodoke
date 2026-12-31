---
id: "ADR-6148aa84-0ec8-4109-80cf-ff48493173c0"
type: adr
name: "更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける"
description: "generated の更新漏れの検査で、base に同じパスが無い item は、同じ ID を持つ base のファイルを旧パスとして比べ、同じ ID が base に無ければ新しく足した item として比べない。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
references:
  - "ADR-7622d793-a5fa-4fdf-bab7-554e90ccae14"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:02+09:00"
---
# 更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける

- ステータス: stable
- 日付: 2026-12-09
- 関連: [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

generated の更新漏れの検査は、基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない
item を挙げる。[generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md) は、新しく足した item と削除した item を対象にせず、改名した item は旧パスの内容と
比べると決めている。ただし、改名した item の旧パスを何で見つけるかは決めていなかった。

写した契約テストは、コミットした改名と、作業ツリーでファイルを動かしただけで git が追跡していない改名の
両方を、新しいパスで挙げることを期待している。

## 決定

base に同じパスが無い item は、同じ ID を持つ base のファイルを旧パスとし、その内容と比べる。同じ ID を持つ
ファイルが base に無い item は、新しく足した item として比べない。

## 根拠

ID は item の同一性そのもので、本文を大きく変えても改名を取りこぼさない。作業ツリーで動かしただけの改名は、
git の差分に改名として出ない。ID で見つければ、この改名も旧パスと比べられる。

## 棄却した代替案

### git の改名の検出（内容の類似度）で見つける

git が追跡していない新しいパスと、類似度の閾値を超えて本文を変えた改名を、削除と新規に数えて見逃す。

### 見つけ方を定めず、実装に任せる

同じ変更でも実装によって挙がる item が変わり、受け入れテストの期待が要件から導けない。
