---
id: "ADR-2aed8bca-27bf-4eb6-8858-330c36cc43bf"
type: adr
name: "verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す"
description: "verify は、by が今回書く値と一致する verified の要素があれば、その最後の 1 つの at の値だけを書き換え、無ければ末尾に要素を足す。ほかの要素と generated を含むほかのキーは変えず、行の書き換えで扱えない形の verified は拒む。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
supersedes:
  - "ADR-67f9ad73-ac1e-4e30-bc6f-57d396142ed5"
references:
  - "ADR-207b5e06-79c2-405f-a88e-6cac7392f926"
  - "ADR-5475649a-5578-4ccf-82ac-e878d5c37b57"
  - "ADR-e4acde59-4291-468b-970e-7ff38f93032f"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:43:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:36+09:00"
---
# verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す

- ステータス: stable
- 日付: 2026-12-31
- 関連: [generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md), [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md), [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](verify-stops-when-judgement-timestamps-unreadable.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。記録を書く直前に対象のファイルの中身が変わっていたときの扱いは、計画の実行中の裁定（2027-01-01）で確定。verify は verified の末尾に要素を足すだけにする ADR を書き直した

## 背景

人の確認は、item の `verified` のリストに、`by` と `at` の要素で書く。同じ人が同じ item を確認し直すたびに要素を足すと、
同じ `by` の要素が並び続ける。再確認待ちの基準時刻も、人の確認があるかの判定も、最も新しい時刻だけを使う。

`verified` は人が手で書くこともあり、YAML ではインラインの形でも書ける。どの形なら書き足せるかも決める必要があった。

## 決定

`by` が今回書く `human:<id>` と完全に一致する要素を探し、次のように書く。

- 一致する要素があれば、その `at` の行の値だけを書き換える。要素の位置と、その要素のほかのキーは変えない
- 一致する要素が 2 つ以上あれば、最後の 1 つだけを書き換え、ほかは消さずに残す
- 一致する要素が無ければ、末尾に要素を足す。`verified` が無いとき、null のとき、空のリストのときは、ブロックの形のリストを書く
- 別の人の要素、`human:` でない `by` の要素、`generated`、ほかのキーは変えない

次の形の `verified` は、item を表示する前に exit code 2 で拒む。対象のどれか 1 本でも当たれば、対話を始めない。

- 要素のあるインラインの形
- リストでない値
- ブロックのリストの中にインラインで書いた要素（`- {by: …, at: …}`）

リストでない値は、対象でない有効な item にあっても終わる
（[verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](verify-stops-when-judgement-timestamps-unreadable.md)）。

記録を書く直前に、対象のファイルの中身が、拒む条件を確かめたときと変わっていたら、そのファイルには書かずに失敗とし、
exit code 2 で終わる。対話では、ほかの失敗と同じく、そこまでの記録をコミットする。

`generated` を変えない点は
[generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md)
の決定による。

## 根拠

- 判定は最も新しい時刻だけを使うので、古い `at` を書き換えても結果は変わらない。過去の確認の時刻は git の履歴に残る
- 書き換える行を `at` の 1 行に限れば、記録の差分がその確認だけになり、ほかの人の記録を壊さない
- `generated.at` を動かすと、記録した item の下流が再確認待ちになる
- 拒む条件を確かめたあとに変わったファイルへそのまま書くと、確認の記録と別の変更が同じコミットに入り、確かめていない中身を
  確認済みにする

## 棄却した代替案

### 常に末尾に要素を足す

検討の記録に、同じ人の要素を書き換えるという利用者の指示のほかの理由は無い。

### 一致する要素を 1 つにまとめ、古いものを消す

`verify` が要素を消すことになり、記録を壊す向きの risk が増える。

### 拒む形を読み直し、ブロックの形に書き直す

既存の要素の書き方が変わる。

### 書く直前にファイルが変わっていたら、変わったあとの中身に記録を足して続ける

確認の記録と別の変更が同じコミットに入り、確かめていない中身を確認済みにする。
