---
id: "ADR-b88d8cd1-746d-4070-b457-84840340594d"
type: adr
name: "基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える"
description: "generated の更新漏れの検査で、渡された基準のリビジョンを解決できないときと、HEAD との merge-base が無いときは、入力の誤りとして exit code 2 で終える。"
section: verification
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:35+09:00"
---
# 基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える

- ステータス: stable
- 日付: 2026-12-04
- 関連: [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

generated の更新漏れの検査は、基準のリビジョンを渡した実行だけで動き、基準のリビジョンと HEAD の
merge-base のコミットを、作業ツリーと比べる。基準のリビジョンを渡さない実行では検査せず、検査しなかった
ことを結果に記録する。

渡された基準のリビジョンを解決できないときと、解決できても HEAD との merge-base が無いときの扱いは、
決まっていなかった。どちらのときも、比べる 2 点の片方が決まらない。

## 決定

generated の更新漏れの検査で、次のどちらかに当たるときは、入力の誤りとして exit code 2 で終える。

- 渡された基準のリビジョンを解決できない
- 基準のリビジョンと HEAD の merge-base が無い

検査や報告の結果は出さない。

## 根拠

比べる 2 点が決まらないまま続けると、更新漏れが無かったのか、比べられなかったのかを、結果を読む側が
見分けられない。[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
が決めた「誤った前提で続けると、結果が適用先に合っているかを、結果を読む側が見分けられない」という
理屈は、比べる相手が決まらない場合にも当てはまる。

基準のリビジョンを渡さない実行は、利用者が検査をしないことを選んだ実行で、検査しなかったことの記録で
足りる。渡した基準のリビジョンが使えないのは、利用者が求めた検査をできないことなので、誤りとして止める。

## 棄却した代替案

### merge-base が無いときは、基準のリビジョンの先端と比べる

基準の側だけで起きた変更を、更新漏れとして誤って挙げる。
