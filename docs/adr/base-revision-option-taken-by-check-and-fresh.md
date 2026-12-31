---
id: "ADR-475c8f37-bcba-453e-a612-856e1c9ecc30"
type: adr
name: "基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする"
description: "check と fresh は、generated の更新漏れの検査の基準のリビジョンを --base で受け、渡されたリビジョンをグラフが欠けていても確かめ、2 回書いた --base を引数の誤りとして拒む。"
section: commands
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-b88d8cd1-746d-4070-b457-84840340594d"
  - "ADR-f27ed60d-f38b-4187-adb7-5d6a651a89a8"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:32+09:00"
---
# 基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする

- ステータス: stable
- 日付: 2026-12-30
- 関連: [基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える](unresolvable-base-revision-exits-as-input-error.md), [未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](argument-errors-exit-as-input-errors.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

generated の更新漏れの検査は、基準のリビジョンを渡した実行だけで働く。要件は「基準のリビジョンを渡した `check` と `fresh`」と
書くだけで、渡し方と、2 回渡したときと、欠けたグラフで検査しない `check` に渡したときの扱いを決めていなかった。

## 決定

- 基準のリビジョンは、オプション `--base <リビジョン>` で渡す。`check` と `fresh` の両方が受ける
- `--base` を 2 回書いた実行は、引数の誤りとして exit code 2 で終える
- 読み飛ばしたファイルか検証の前段の違反があって更新漏れを検査しない `check` でも、渡されたリビジョンの解決と、
  `HEAD` との merge-base を確かめ、解決できないか merge-base が無ければ exit code 2 で終える

## 根拠

更新漏れは見直しの義務の 1 つで、`check` は見直しの義務もまとめて検査する。両方が同じ名前のオプションで受ければ、同じ引数で
同じ検査ができる。2 回書いた `--base` は、どちらを基準にするかが決まらない。

渡されたリビジョンが使えないことは入力の誤りで、グラフの状態に依らない。欠けたグラフでも確かめれば、同じ誤りが、ほかの item の
状態で出たり出なかったりしない。

## 棄却した代替案

### `fresh` だけが受ける

`check` が更新漏れを検査できず、見直しの義務の 1 つが束ねられないまま残る。

### 欠けたグラフでは、渡されたリビジョンを確かめない

ファイルを直してグラフが揃ったあとの実行で、初めてリビジョンの誤りが出る。
