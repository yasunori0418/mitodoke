---
id: "CASE-ab8d2d4b-365d-4a9b-aa8a-53349ae4fa68"
type: test_case
name: "fresh の受け入れテスト"
description: "fresh が再確認待ちの item を基準時刻より新しい上流とともに、人の確認の無い item・期限切れ・間隔の超過を節の順に失敗の item にして exit code 1 で終わり、読み飛ばしか sara check の項目の違反があるグラフと、有効な item の時刻を読めないグラフでは結果を出さずに exit code 2 で終わり、引数と出力が共通の規則に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/fresh.rs"
status: stable
covers:
  - "TC-7267e6ae-2bf7-4e1c-9770-22ba23badff9"
  - "TC-8a727dee-ed45-46ea-bfae-00a3c4ba053f"
  - "TC-bbf10254-e1e6-4d64-b825-455f4a0a9d3b"
  - "TC-469e4dd0-2954-4af2-879e-56ee46043fca"
  - "TC-7a0bce70-66f1-4ff9-91eb-387b9b64d830"
  - "TC-aa4caf81-230f-48c4-ade1-bedb462d9512"
  - "TC-c3ccb7a5-4a2f-4a4c-a459-2da9556bf30b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
  - "TC-2c713fe0-aad6-4fde-b74d-2afb7beffd30"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-d6c541e3-cdb3-407b-8010-0f2e25a5a963"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T17:11:14+09:00"
---

# fresh の受け入れテスト

## 確かめること

`tests/fresh.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`fresh` を確かめる。次の test_condition の、`fresh` で
展開する規則を確かめる。

- [再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる](stale-judged-against-reference-time.md)
- [再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る](stale-follows-direct-edges-of-propagating-relations.md)
- [再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる](stale-item-lists-newer-upstreams.md) の、単体の `fresh` の `failed` の item
- [fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
- [人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](human-verification-counted-by-actor-and-time.md)
- [fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする](expiry-and-interval-overrun-reported.md)
- [fresh はすべての節で、有効な item と両端が有効な辺だけを数える](fresh-counts-only-active-items.md) の、`generated` の更新漏れを除く節
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしと `sara check` の項目の違反で `fresh` が止まること
- [gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ](../foundation/report-items-ordered-by-id.md) の、1 つの節に 2 件以上の該当があるものと、2 つ以上の節に該当があるもの
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md) の、文書の item
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](../foundation/finding-code-and-status-follow-strength.md) の、失敗の指摘を持つ組と、成り立った組

fixture は、どの item の `generated.at` も同じ時刻で、見直しの義務に当たる item が無いグラフである。solution と use_case は、
`generated.at` と同じ時刻の人の確認を持つ。上流を向く独自の relation を 2 つ持ち、片方だけを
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
| 足した high の risk・solution・use_case が持つ `verified` が、無い、`generated.at` より前の `human:` だけ、`human:` 以外だけ、その 2 つの両方、のグラフ | risk は `unverified_high_risk`、solution と use_case は `unverified_validation` の item になる |
| 同じ item が、`generated.at` と同じ時刻か、それより後の `human:` の要素を持つグラフ | 該当にならない。より新しい `human:` 以外の要素が並んでいても同じになる |
| 同じ 6 通りの `verified` を持つ、medium と low の risk、requirement、`deprecated` の high の risk と use_case | どれも該当にならない |
| `stale_after` が 2000 年か 2099 年で、間隔を設定していない型の item | 2000 年のものだけが `expired_item` になる |
| 間隔を設定した型の item で、`stale_after` が、過ぎた時刻で間隔の終わりより先、過ぎた時刻で間隔の内、2099 年で間隔の終わりより先、2099 年で間隔の内、無い、の 5 通り | 順に、`expired_item` と `stale_after_beyond_interval` の両方、`expired_item` だけ、`stale_after_beyond_interval` だけ、該当なし、該当なしになる |
| 間隔が 5 日で、`verified` が、無い、`generated.at` より前の `human:` だけ、`human:` より新しい `human:` 以外の要素を持つ、最も新しい `human:` が 3 つの中央にある、の item | 起点が、数える要素の最も新しい時刻か、無ければ `generated.at` になる。`stale_after` は、起点を取り違えると超過の有無が逆になる日に置く。間隔の終わりと同じ時刻は超過にならない |
| 4 つの節のそれぞれに当たる item を `draft`・`stable`・`deprecated` にしたグラフ | `draft` と `stable` では該当になり、`deprecated` ではならない |
| 更新漏れを除く 5 つの節に 2 つずつの item が当たるグラフ | item は節の順、同じ節の中は ID の順に並ぶ。どれも `failed` で、`error` が `E_MITODOKE_<契約名>` のコードと契約ごとの文を持ち、`label` は `name`、`info.file` は相対パスになる。`upstreams` は `stale_item` だけが持つ |
| 同じグラフ、該当の無いグラフ、読めない時刻を持つグラフ、`--help` を、`C`・日本語・ドイツ語の言語の設定で実行する | 出力が一致し、`name` を除いた部分が ASCII の文字だけになる |
| 有効な item（`stable`・`draft`）が読めない値を 1 つ持つグラフ（`generated` が無いか null、`generated.at` が無いか時刻でない、`verified` がリストでない、`verified[].at` か `stale_after` が時刻でない） | ほかに再確認待ちの item があっても結果を出さず、exit code 2 で終わる。誤りは `E_INPUT` で、文が ID・ファイルの絶対パス・キーを名指し、`detail.path` がそのパスになる |
| 読めない値を 3 つの item が計 4 つ持つグラフ | 4 つの誤りが ID の順に、同じ item の中はキーの順に出る |
| `deprecated` の item が読めない値を持つグラフと、有効な item の `verified` と `stale_after` が null のグラフ | 止まらず、exit code 0 で終わる |
| 壊れた参照、接続漏れ、空の `stale_after` のそれぞれを持つグラフ（既定の強さと、報告に下げた設定） | どちらの設定でも exit code 2 で、誤りの `detail` が契約名とファイルの絶対パスを持つ |
| 読み飛ばすファイル 2 つと、接続漏れと、読めない時刻を持つグラフ | exit code 2 で、読み飛ばした 2 つのファイルだけが誤りになる |
| `--config` が無いファイルを指す、不正な設定を指す | exit code 2 で、`E_NOTFOUND` と `E_INPUT` の誤りが設定ファイルのパスを名指す。読めた設定ファイルだけを `info.configFile` に記録する |
| 作業ディレクトリにも不正な設定がある実行で、`--config` が上のディレクトリの設定を指す | 指した設定で検査し、`info.file` はその設定のあるディレクトリからの相対パスになる。`--config` を省くと作業ディレクトリの設定の誤りで終わる |
| 作業ディレクトリに設定が無い（上のディレクトリにある、どこにも無い） | exit code 2 で、`E_NOTFOUND` の誤りが作業ディレクトリの設定ファイルのパスを名指す |
| item が 0 件のグラフ | exit code 0 で該当が無い |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数、値の無い `--config` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |

## 範囲

この test_case が確かめるのは、`generated` の更新漏れを除く 5 つの節と、`fresh` が結果を出さずに終わる条件だけである。次のものは範囲の外とする。

- `generated` の更新漏れの節と、6 つの節のすべてに該当があるときの並び
- 指摘の強さの設定。単体の `fresh` は強さの設定を読まない
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 再確認待ちの上流を、`check` の報告の item に添えること

時刻を読めない理由ごとの文と、基準時刻の細部と、現在時刻と同じ時刻の `stale_after` は
[鮮度の契約のモジュールの単体のテスト](freshness-contract-module-unit-tests.md) が持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
