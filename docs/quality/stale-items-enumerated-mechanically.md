---
id: "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
type: quality
name: "上流より古い item と generated の更新漏れは機械的に列挙する"
description: "上流より基準時刻が古い下流の item、本文を変えたのに generated を更新していない item、stale_after の期限切れと間隔の超過を機械的に列挙し、結果は報告に留める"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:10:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:54:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:24:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:23+09:00"
---
# 上流より古い item と generated の更新漏れは機械的に列挙する

## 仕様

sara の構造の検査は、型・relation・接続性が正しいかを見るが、上流の本文が変わったあとに下流が
古い前提のまま残っているかは見ない。本 item は `generated`・`verified`・`stale_after` を使って、
読み直しの要る item と、直す可能性のある item を、次の 5 つの観点で機械的に列挙する。

再確認待ちと見直しの候補は、上流の relation を辿って鮮度を比べる。item の基準時刻は、その item の `generated.at` と、
`generated.at` 以降の `verified[].at`（actor を問わない）のうち最も新しい時刻とする。`refines` を宣言している item は、指している item の
`generated.at` が自身の基準時刻より新しいとき、再確認待ちとして挙げる。`derives_from`・`satisfies`・`threatens`・
`mitigates`・`covers`・`follows` を宣言している item は、同じ条件で、見直しの候補として挙げる。比べるのは直接の辺だけとし、
`justifies` と peer の relation は辿らず、`status` が `deprecated` の item は両端のどちらでも除く。この決定と理由は、次の ADR が持つ。

- 再確認待ちで辿る relation: [再確認待ちは、refines の辺だけで判定する](../adr/stale-judged-only-on-refines-edges.md)
- 見直しの候補で辿る relation: [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](../adr/review-candidates-only-listed-for-other-propagating-relations.md)
- 基準時刻: [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](../adr/reference-time-from-generated-at-and-later-verified.md)
- 比べる辺と除く item: [上流の新旧は、有効な item どうしの直接の辺だけで比べる](../adr/upstream-compared-only-on-direct-edges-between-active-items.md)

再確認待ちの item には、人の確認が必ず要る。見直しの候補は挙げるだけで、人の確認を必須にしない。候補を更新せずそのままに
する判断は、人も人以外も、理由を添えた据え置きの記録に残せる。記録があっても、候補は一覧に残す。

`generated` の更新漏れは、base との差分で本文が変わったのに `generated.at` が変わっていない
item を挙げる。比べる 2 点は `git merge-base <base> HEAD` のコミットと作業ツリーで、本文は
frontmatter の外の行から、コードフェンスの外の `# ` で始まる H1 の行を常に除いたものとし、空白だけの差も常に数えない。ほかに除く行は、適用先の製品が
設定に行の先頭の文字列の一覧として書いて決める。一覧の既定は空で、文書の書式を前提にしない。除く行を
この形にした理由は
[更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
が持つ。新しく足した
item と削除した item は比べず、改名した item は旧パスの内容と比べる。この範囲にした理由と、時刻を
比べない理由は [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md) が持つ。
`test_condition` では、同じ slug の対の JSON の変化も本文の変化に数える。JSON はキーの順と空白の差を
数えず、配列の順の差は数える。JSON の追加と削除も、git が追跡していない JSON も数え、改名した
`test_condition` の JSON は旧パスの JSON と比べる。base と比べる対の JSON（base に旧パスがあり `deprecated` で
ない `test_condition` の対の JSON のうち、git の差分に出て、基準の側と作業ツリーの側の中身がバイト列として違うもの、改名した
`test_condition` のもの、base に無く作業ツリーにあるもの）のうち、作業ツリーの側を JSON として読めないときは、検査をまとめて実行する手段は違反として報告して、
その `test_condition` を更新漏れの判定から外し、列挙だけを実行する手段は誤りで終える。基準の側の、比べるのに要るものを
読めないときは、作業ツリーの側を読めるかに依らず、どちらの手段も誤りで終える。

`stale_after` の時刻が現在時刻より前の有効な item（`status` が `deprecated` でないもの。`draft` を含む）は、[期限切れ](../ubiquitous-language/expired.md)として
列挙する。期限切れは上流の変更ではなく時間の経過だけで生じ、解けるのは人が `stale_after` を先の時刻に
書き換えたときだけである。

間隔の超過は、型ごとに決めた日数 N について、`stale_after` が起点から N 日より先にある有効な item を
挙げる。起点は `generated.at` 以降で `by` が `human:` で始まる `verified[].at` のうち最も新しい時刻で、無ければ `generated.at`
とする。期限を延ばすには、人の確認を記録してから `stale_after` を書き換える。確認を記録せずに書き換えると
起点が動かないので、間隔の超過に挙がる。`solution` の間隔は 90 日とし、型と日数の組は CLI の設定
ファイルができるまで `dev/tests/stale-after-intervals.tsv` に書く。`solution` に `stale_after` を必須に
する理由と、間隔と起点をこの形にした理由は
[solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](../adr/solution-requires-stale-after-within-interval.md) が持つ。

どの列挙も、挙がったことは何かが破損したことを意味しない。上流を書き換えれば、下流の読み直しが
済むまで件数が増える。そのため結果は報告に留め、マージの条件にしない。
見直しの候補を直すかの判断は、人以外に任せてよい。ほかの列挙に挙がった item をどう扱うかは、人が判断する。件数を減らすために `verified` を足したり `generated.at` を
動かしたりしない。

列挙の実装と CI での実行は infrastructure の item が持つ。

## 出典

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/quality/stale-items-enumerated-mechanically.md) を写し、製品の形態に依らない文面に
直したもの。layat での運用の経緯は、原本の出典が持つ。

根拠の決定は次の ADR も持つ。

- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
- [mitodoke 自身の文書では、- ステータス: で始まる行を更新漏れの比較から除く](../adr/own-docs-exclude-status-line-from-update-check.md)
