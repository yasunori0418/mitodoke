---
id: "CASE-ab8d2d4b-365d-4a9b-aa8a-53349ae4fa68"
type: test_case
name: "fresh の受け入れテスト"
description: "fresh が再確認待ちの item を基準時刻より新しい上流とともに失敗の item にして exit code 1 で終わり、読み飛ばしか sara check の項目の違反があるグラフと、有効な item の時刻を読めないグラフでは結果を出さずに exit code 2 で終わり、引数と出力が共通の規則に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/fresh.rs"
status: stable
covers:
  - "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
  - "TC-8a727dee-ed45-46ea-bfae-00a3c4ba053f"
  - "TC-bbf10254-e1e6-4d64-b825-455f4a0a9d3b"
  - "TC-469e4dd0-2954-4af2-879e-56ee46043fca"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T16:54:53+09:00"
---

# fresh の受け入れテスト

## 確かめること

`tests/fresh.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`fresh` を確かめる。次の test_condition の、`fresh` で
展開する規則を確かめる。

- [再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる](stale-judged-against-reference-time.md)
- [再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る](stale-follows-direct-edges-of-propagating-relations.md)
- [再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる](stale-item-lists-newer-upstreams.md) の、単体の `fresh` の `failed` の item
- [fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしと `sara check` の項目の違反で `fresh` が止まること

fixture は、どの item の `generated.at` も同じ時刻で、再確認待ちが無いグラフである。上流を向く独自の relation を 2 つ持ち、片方だけを
`propagating_relations` で宣言している。各テストは、その写しの item を書き換えるか、item を足して入力を作る。足す item のファイル名の順は、
ID の順と逆にする。exit code が 0・1・2 になる実行のそれぞれで、ファイルを作らず書き換えないことを確かめる。

| 入力 | 結果 |
|---|---|
| 新しい上流の無いグラフ | exit code 0 で item が無く、`dryRun` は真、`changes[]` を出さない。`result.info` は `generated_update_check_skipped` の真だけを持つ |
| risk だけを新しくしたグラフ | exit code 1 で、test_condition が `stale_item` の `failed` の item 1 つになる。`error` は `E_MITODOKE_STALE_ITEM` のコードと指摘の文、`info` は `file` と、`id`・`relation`・`at` を持つ `upstreams` になる |
| fixture の item を 1 つずつ新しくしたグラフ（9 通り） | 組み込みの 7 つの relation と、宣言した独自の relation で直接指す item だけが、その relation の名前とともに出る。下流の下流は出ない |
| `justifies`・`depends_on`・`supersedes`・`references` と、宣言していない独自の relation の先だけが新しいグラフ | 該当にならない |
| 上流の item に逆の relation で書いた辺 | 下流の item が、下流から見た relation の名前で出る |
| 下流が `generated.at` 以降の `verified` を持たない（無い、前のものだけ）組で、上流が新しい・古い・同じ時刻・別のオフセットで書いた同じ時刻 | 上流が新しいときだけ出る |
| 下流が `generated.at` 以降の `verified` を持つ組（最も新しい要素が 3 つの中央にあるもの、`generated.at` と同じ時刻のもの） | 上流が最も新しい時刻より後のときだけ出る。先頭と末尾の要素より後で最も新しい要素より前の上流と、同じ時刻の上流では出ない。`by` が `human:` で始まるものと始まらないもので同じになる |
| 上流か下流の片方を `deprecated` か `draft` にしたグラフ | `deprecated` では該当にならず、`draft` では有効な item と同じに出る |
| 3 つの item が、新しい上流・基準時刻と同じ時刻の上流・古い上流を複数持ち、同じ上流を 2 つの relation で指すグラフ | item は ID の順、上流は ID の順、同じ上流の中は relation の名前の順に並ぶ。新しくない上流を添えない。`at` は小数の秒と UTC オフセットを含めて書かれたままになる |
| 同じグラフと、該当の無いグラフの text 出力 | item の行の下に上流の行が字下げして並び、最後に `generated_update_check_skipped: true` の行が出る。該当が無ければ `No findings.` のあとに続く。全文で確かめる |
| 有効な item（`stable`・`draft`）が読めない値を 1 つ持つグラフ（`generated` が無いか null、`generated.at` が無いか時刻でない、`verified` がリストでない、`verified[].at` か `stale_after` が時刻でない） | ほかに再確認待ちの item があっても結果を出さず、exit code 2 で終わる。誤りは `E_INPUT` で、文が ID・ファイルの絶対パス・キーを名指し、`detail.path` がそのパスになる |
| 読めない値を 3 つの item が計 4 つ持つグラフ | 4 つの誤りが ID の順に、同じ item の中はキーの順に出る |
| `deprecated` の item が読めない値を持つグラフと、有効な item の `verified` と `stale_after` が null のグラフ | 止まらず、exit code 0 で終わる |
| 壊れた参照、接続漏れ、空の `stale_after` のそれぞれを持つグラフ（既定の強さと、報告に下げた設定） | どちらの設定でも exit code 2 で、誤りの `detail` が契約名とファイルの絶対パスを持つ |
| 読み飛ばすファイル 2 つと、接続漏れと、読めない時刻を持つグラフ | exit code 2 で、読み飛ばした 2 つのファイルだけが誤りになる |
| `--config` が無いファイルを指す、不正な設定を指す | exit code 2 で、`E_NOTFOUND` と `E_INPUT` の誤りが設定ファイルのパスを名指す。読めた設定ファイルだけを `info.configFile` に記録する |
| item が 0 件のグラフ | exit code 0 で該当が無い |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数、値の無い `--config` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |

## 範囲

この test_case が確かめるのは、再確認待ちの節と、`fresh` が結果を出さずに終わる条件だけである。次のものは範囲の外とする。

- 有効な item の数え方を、再確認待ちのほかの節で展開すること
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 再確認待ちの上流を、`check` の報告の item に添えること

時刻を読めない理由ごとの文と、基準時刻の細部は
[鮮度の契約のモジュールの単体のテスト](freshness-contract-module-unit-tests.md) が持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
