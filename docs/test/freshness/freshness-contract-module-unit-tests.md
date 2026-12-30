---
id: "CASE-e5c0cd52-d2b9-458a-adaf-d1d033bd435f"
type: test_case
name: "鮮度の契約のモジュールの単体のテスト"
description: "鮮度の契約のモジュールが、有効な item の時刻を読んで読めない値のすべてを理由とともに返し、generated.at と verified から基準時刻を決め、基準時刻より新しい上流を ID と relation の順に並べることを単体のテストで確かめる"
resource: "src/contract/freshness.rs"
status: stable
covers:
  - "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
  - "TC-bbf10254-e1e6-4d64-b825-455f4a0a9d3b"
  - "TC-469e4dd0-2954-4af2-879e-56ee46043fca"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T16:49:24+09:00"
---

# 鮮度の契約のモジュールの単体のテスト

## 確かめること

`src/contract/freshness.rs` の単体のテストは、item の時刻の読み取りと、基準時刻と、基準時刻より新しい上流の選び方を確かめる。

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

入力はテストのコードの中で組み立て、モデルの install もファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、item と辺の列から基準時刻より新しい上流を選ぶところまでである。次のものは範囲の外とし、
[fresh の受け入れテスト](fresh-acceptance-tests.md) が持つ。

- ドキュメントグラフから、たどる relation の辺を読むこと
- 違反を結果の item にすること、誤りを exit code 2 の誤りにすること

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
