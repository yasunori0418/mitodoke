---
id: "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
type: requirement
name: "verify は端末での人の入力があるときだけ人の確認を記録する"
description: "mitodoke verify は、端末で人が確認を入力したときだけ human:<id> と現在時刻を記録し、端末からの実行でないときは拒む。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:22:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:17+09:00"
---
# verify は端末での人の入力があるときだけ人の確認を記録する

## 仕様

- `mitodoke verify <item>` は、端末で人が確認を入力したときだけ、actor が `human:<id>` で現在時刻を持つ要素を item の `verified` に書く
- 端末からの実行でないときは、記録を書くことを拒む
- 端末からの実行は、標準入力と標準出力の両方が端末である実行を指す。`mitodoke new` と同じ判定を使う。判定を外す環境変数は持たない
- 時刻は、実行した環境のローカルの UTC オフセットを付けた秒までの形（例 `2026-11-23T13:45:23+09:00`）で書く。`mitodoke new` が `generated.at` に書く形と同じにする
- `verified` への記録は、`verified` のリストの末尾に要素を 1 つ足すだけとし、既存の要素と、ほかのキーは変えない。`generated` も変えない。`verified` を持たない item には、`verified` のリストを加えて要素を書く
- `mitodoke verify <item>` も、記録した item を 1 つのコミットにする。件名の形と、コミットのあとに未コミットの変更を残さないことは、item を指定しない `mitodoke verify` と同じにする。コメントを入力できるかはこの要件では定めず、コメントが無いときはコミットの本文を書かない

コミットの件名の形は
[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](interactive-verification-walk.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](../adr/verify-records-human-verification-only-in-terminal-runs.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [端末からの実行は stdin と stdout の両方が端末であることで判定する](../adr/terminal-run-judged-by-stdin-and-stdout.md)
- [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](../adr/verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [generated.at は本文を意味のある形で変えたときだけ動かす](../adr/generated-at-moves-only-when-body-changes.md)
- [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](../adr/verify-with-item-records-without-dialogue.md)
- [verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する](../adr/verify-item-argument-resolved-by-id-then-path.md)
- [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](../adr/verify-item-comment-given-by-message-file-or-editor-option.md)
- [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](../adr/verify-stops-when-judgement-timestamps-unreadable.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
