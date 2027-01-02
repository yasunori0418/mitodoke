---
id: "ADR-e4acde59-4291-468b-970e-7ff38f93032f"
type: adr
name: "verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える"
description: "verify は、対話でも item を渡した実行でも、グラフに generated.at・verified[].at・stale_after のどれかを時刻として読めない有効な item か、generated が無いか verified がリストでない有効な item があれば、item を表示する前に exit code 2 で終え、当たる item をすべて errors[] に並べる。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-20c65e6c-1cd5-47d5-a955-2a977d9b95ee"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:45:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:35+09:00"
---
# verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える

- ステータス: stable
- 日付: 2026-12-31
- 関連: [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。`stale_after` を読めない item と、`generated` が無い item と、`verified` がリストでない item でも止める点は、計画の実行中の裁定（2027-01-01）で確定

## 背景

`verify` は、確認済みの item かを `generated.at` と `verified[].at` から判定する。再確認待ちの判定では、上流の item の
時刻も使う。`fresh` は、有効な item の判定に使う時刻を読めなければ、処理を始めずに終わる
（[fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](fresh-stops-when-judgement-timestamps-unreadable.md)）。
`verify` が同じ item に当たったときの扱いは決まっていなかった。

## 決定

次のどれかに当たる有効な item がグラフにあれば、`verify` は `fresh` と同じく、item を表示する前に、何も書かずに
exit code 2 で終わる。

- `generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めない
- `generated` が無い
- `verified` がリストでない

扱いは次のとおりとする。

- 当たる item を、最初の 1 本だけでなく、すべて `errors[]` に並べる
- `mitodoke verify -i` と `mitodoke verify <item>` で同じ扱いにする。`verify <item>` でも、`<item>` のほかの item が当たれば終わる
- `deprecated` の item が当たっても止めない

## 根拠

- 時刻を読めないか、時刻を持つキーが無いか形が違うまま続けると、確認済みの item かを誤って判定する
- 止める範囲を `fresh` と同じにすれば、時刻を読めないために `fresh` が止まるグラフで `verify` だけが動くことが無い。`stale_after` は確認済みかの
  判定に使わないが、`fresh` と範囲を分けないために含める。
  止まる規則が `fresh` と 1 つで済み、既存の時刻の読み取りをそのまま使える
- 当たる item をすべて並べれば、人は 1 回の実行で直す所を知れる

## 棄却した代替案

### 読めない item を判定から外して続ける

確認済みかを誤る。

### `generated` が無い item、`verified` がリストでない item、`stale_after` を読めない item では止めない

`generated` が無い item と `verified` がリストでない item を確認済みとみなすかを、別に決める必要がある。`stale_after` では、
それを読まない経路が要る。
