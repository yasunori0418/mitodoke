---
id: "TC-758d6dc5-d9ea-4bad-8147-6a2870b50b37"
type: test_condition
name: "new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない"
description: "new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
  - "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:01+09:00"
---

# new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない

## 検証のテーマ

`new` が、英小文字・数字・ハイフンだけからなり、ハイフンで始まらない、空でない slug で、出力先がまだ無い起票だけを受け付け、item を
`<置き場所>/<slug>.md` に書くことを確かめる。slug `index` と、既にある出力先は拒み、既にあるファイルを
上書きしない。成功した起票のあとに、書いた item のファイルと作った置き場所のディレクトリのほかに、ファイルも
ディレクトリも残らないことも確かめる。規則は [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../../requirements/new-slug-filename.md) が定める。

拾う失敗の向きは、[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](../../risks/new-accepts-wrong-location-or-missing-description.md) のうち、既にある出力先を上書きする向き、使えない slug で起票する向き、slug `index` で
起票する向きと、[new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る](../../risks/new-writes-wrong-item-or-output-lines.md) のうち、置き場所と slug から決まる名前でないファイルを書く向き、余分なファイルを残す
向きである。

## テスト設計

slug と出力先のそれぞれが、受け付けるか拒むかの 2 つに分かれ、各クラスから代表値を 1 つ選べば足りるので、
equivalence_partitioning を選んだ。slug のクラスは要件の文字種、先頭のハイフン、`index` の予約から取った。末尾の
ハイフンと、`index` で始まるほかの値は、要件が受け付けると定めるので有効のクラスにした。先頭のハイフンは、要件が
拒むと定めるので無効のクラスにした。成功した起票のあとの
ファイル名と残るファイルは、有効のクラスの起票の結果として確かめるので、因子にしていない。
