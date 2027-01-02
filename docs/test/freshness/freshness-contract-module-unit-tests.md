---
id: "CASE-e5c0cd52-d2b9-458a-adaf-d1d033bd435f"
type: test_case
name: "鮮度の契約のモジュールの単体のテスト"
description: "鮮度の契約のモジュールが、有効な item の時刻を読んで読めない値のすべてを理由とともに返し、generated.at と verified から基準時刻を決め、基準時刻より新しい上流を ID と relation の順に並べ、人の確認の無い item と期限切れと間隔の超過を契約と ID の順に返し、確認済みの item を選ぶことを単体のテストで確かめる"
resource: "src/contract/freshness.rs"
status: stable
covers:
  - "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
  - "TC-bbf10254-e1e6-4d64-b825-455f4a0a9d3b"
  - "TC-469e4dd0-2954-4af2-879e-56ee46043fca"
  - "TC-7a0bce70-66f1-4ff9-91eb-387b9b64d830"
  - "TC-aa4caf81-230f-48c4-ade1-bedb462d9512"
  - "TC-c3ccb7a5-4a2f-4a4c-a459-2da9556bf30b"
  - "TC-923217bc-dbc8-402c-b575-3450375e29a2"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T11:04:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:04+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:44+09:00"
---

# 鮮度の契約のモジュールの単体のテスト

## 確かめること

`src/contract/freshness.rs` の単体のテストは、item の時刻の読み取りと、基準時刻と、基準時刻より新しい上流の選び方と、item 1 つで判定できる 4 つの契約と、確認済みの item の選び方を確かめる。

[fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
の、読めない値の形と item の `status` の規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| `generated.at`・`verified`・`stale_after` をすべて持つ item | 3 つとも時刻として読める。`by` が無いか文字列でない `verified` の要素は、`by` が空の要素になる |
| `verified` と `stale_after` が無い、null、`verified` が空のリスト | どれも値が無いものとして読める |
| `generated` の 7 通りの読めない形（無い、null、mapping でない、`at` が無い、`at` が null、文字列でない、存在しない日時） | 形ごとに決まった文の誤りが 1 つになる |
| 1 つの item が持つ、`generated`・`verified` の要素・`stale_after` の読めない値 | すべての値が、`generated`・`verified` の要素の番号の順・`stale_after` の順に誤りになる |
| frontmatter を読めなかった文書 | 誤りが 1 つになり、文が ID と絶対パスを名指す |
| 読めない値を持つ有効な item と `deprecated` の item を、ID の順と違う順で渡す | 有効な item の誤りだけが ID の順に並ぶ。読めない値を持つのが `deprecated` の item だけなら誤りにならない |

[再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる](stale-judged-against-reference-time.md)
の基準時刻は、`verified` が無い、`generated.at` より前だけ、同じ時刻、以降の 3 つの中央が最も新しい、前と以降が 1 つずつ、の 5 つの列で、
`generated.at` と以降の `verified` のうち最も新しい時刻になることを確かめる。

[再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる](stale-item-lists-newer-upstreams.md)
の並びと値は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| ID と relation の名前の順と違う順で渡した辺と、基準時刻と同じ時刻の上流 | item は ID の順、上流は ID・relation の順に並び、時刻は書かれたままになる。同じ時刻の上流は添えない |
| 辺の片方の端の item が `draft`、`deprecated`、`stale_after` を読めない、frontmatter を読めない | `draft` のときだけ比べる |

[人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](human-verification-counted-by-actor-and-time.md)、
[fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする](expiry-and-interval-overrun-reported.md)、
[fresh はすべての節で、有効な item と両端が有効な辺だけを数える](fresh-counts-only-active-items.md)
の、item 1 つで決まる規則は、次の入力で確かめる。現在時刻はテストのコードの中の値で渡す。

| 入力 | 結果 |
|---|---|
| `generated.at` より前・同じ時刻・後の `human:` の要素、後の `human:` 以外の要素（空、大文字の `Human:`、途中に `human:` を持つものを含む）、最も新しい要素が中央にある 3 つの `human:` の要素 | 人の確認の時刻は、同じ時刻か後の `human:` の要素のうち最も新しいものになる。無ければ値が無い |
| `level` が high・medium・low・無しの risk、solution、use_case、`level` を持つ requirement と、数える要素の有無 | high の risk、solution、use_case だけが、数える要素の無いときに違反になる |
| `stale_after` が現在時刻と同じ時刻と、その 1 秒前の item | 1 秒前だけが期限切れになる |
| `stale_after` が、起点に間隔の日数を足した時刻と同じ時刻と、その 1 秒後の item。起点が人の確認のものと `generated.at` のもの | 1 秒後だけが間隔の超過になる。間隔を設定していない型は、2099 年でも超過にならない |
| 起点に日数を足した時刻を表せない間隔 | 間隔の超過にならない |
| ID の順と違う順で渡した、4 つの契約に反する item と、`draft`・`deprecated` の item と、時刻を読めない item | 違反は契約の順、同じ契約の中は ID の順に並び、契約ごとの文を持つ。`draft` は数え、`deprecated` と時刻を読めない item は数えない |

[verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない](verify-offers-unconfirmed-items-and-marks-confirmed.md)
の確認済みの判定は、再確認待ちの item の列を渡して、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| `generated.at` と同じ時刻の人の確認を持つ item と、後の人の確認を持つ `draft` の item | 確認済みになる |
| 人の確認が `generated.at` より前の item、`human:` でない確認だけの item、`verified` の無い item | 確認済みにならない |
| 人の確認を持つ、再確認待ちの item、`deprecated` の item、`stale_after` を読めない item | 確認済みにならない |

入力はテストのコードの中で組み立て、モデルの install もファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、item と辺の列から基準時刻より新しい上流を選ぶところと、item と設定と現在時刻から違反の列を作るところまでである。次のものは範囲の外とし、
[fresh の受け入れテスト](fresh-acceptance-tests.md) が持つ。

- ドキュメントグラフから、たどる relation の辺を読むこと。確認済みの判定に使う辺は [verify の受け入れテスト](verify-acceptance-tests.md) が持つ
- 違反を結果の item にすること、誤りを exit code 2 の誤りにすること

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
