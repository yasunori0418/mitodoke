---
id: "ADR-0afee61a-fe8c-4f56-8da5-1156875e9d78"
type: adr
name: "verified の at には、人が記録すると決めた時点の時刻を書く"
description: "verify が verified の at に書く時刻は、対話では「記録する」を選んだ時点の時刻、item を渡した実行では記録の時点の時刻とする。どちらも、エディタを開くときは開く前に取る。"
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
  - "ADR-ebb5a01a-8a40-4661-b253-7862b8b00afd"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:45:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:22+09:00"
---
# verified の at には、人が記録すると決めた時点の時刻を書く

- ステータス: stable
- 日付: 2026-12-31
- 関連: [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。`-e` を渡したときに時刻を取る時点は、計画の実行中の裁定（2027-01-01）で確定

## 背景

要件 [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
は、人の確認に現在時刻を書くとだけ定める。時刻の形は
[時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md)
が決めている。対話は何本もの item を順に表示し、コメントのエディタも開くので、始めてから終わるまでに時間がかかる。
どの時点を現在時刻とするかで、書く値が変わる。

## 決定

`verified[].at` に書く時刻は、次の時点のものにする。

- `mitodoke verify -i`: その item に「記録する」を選んだ時点。エディタを開く前に取っておき、エディタが終わってから書く
- `mitodoke verify <item>`: 記録の時点。`-e` を渡したときは、対話と同じく、エディタを開く前に取っておき、エディタが終わってから書く

## 根拠

- `at` は、再確認待ちの判定で上流の `generated.at` と比べる時刻である。人が確かめたと決めた時点なら、比べた結果が、その確認より前の変更か後の変更かを表す
- エディタを開く前に取れば、コメントを書いている間に変わった上流を、確かめたことにしない。`verify <item> -e` も対話と同じ規則になる

## 棄却した代替案

### 実行を始めた時刻を、すべての記録に書く

対話の途中で変わった上流より古い時刻が入りうる。

### `verify <item> -e` では、エディタが終わって書く時点の時刻を書く

編集の間に変わった上流より新しい時刻が入りうる。
