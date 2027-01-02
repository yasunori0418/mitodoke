---
id: "CASE-7f3d2c89-1b57-4029-a412-94a872c23516"
type: test_case
name: "gap の受け入れテスト"
description: "gap がつながりの欠けの 8 節を失敗の item にして exit code 1 で終わり、免除の一覧と到達率を exit code を変えない情報として出し、読み飛ばしか sara check の項目の違反があるグラフと不正な設定では結果を出さずに exit code 2 で終わり、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/gap.rs"
status: stable
covers:
  - "TC-c03bf7ec-0f83-444f-9181-5275fd8d99a7"
  - "TC-661bc6a0-d5be-44ff-b6d0-5c5525a5b7de"
  - "TC-58a5d29b-7032-451c-be0d-97d1f3fba8a0"
  - "TC-ddc73900-e508-4c72-b681-028a4b327e27"
  - "TC-8c6d710f-f1a5-4dd6-a862-754ec6a6fefd"
  - "TC-0a1c64f3-d83e-411c-b818-3e1c87d6a94f"
  - "TC-c04af9e4-8f4f-49b9-bd2c-8262b1ced746"
  - "TC-6895a267-2d1b-40d9-870c-cb33e54f1c96"
  - "TC-f1d6277c-72ad-4437-827e-da218f1312d1"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-d6c541e3-cdb3-407b-8010-0f2e25a5a963"
  - "TC-a16de2d2-88d7-42af-83b9-bdbfcac01594"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-2c713fe0-aad6-4fde-b74d-2afb7beffd30"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
  - "TC-a3456052-3173-473f-9f7d-f731d3e820e1"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T02:19:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:42+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:37+09:00"
---

# gap の受け入れテスト

## 確かめること

`tests/gap.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`gap` を確かめる。次の test_condition の、`gap` で
展開する規則を確かめる。

- [gap はすべての節で有効な item と、両端が有効な辺だけを数える](gap-counts-only-active-items-and-edges.md)
- [gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない](gap-excludes-design-from-uncovered.md)
- [gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う](gap-leaves-out-exempt-items-and-ignores-empty-values.md) の、`gap` の報告と一覧と到達率
- [gap は有効な risk を持たない品質特性を、設定で対象外と宣言したものを除いて enum の順に報告し、不正な宣言を拒む](gap-quality-characteristics-reported-unless-declared-out.md)
- [gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない](gap-reach-ratios-count-reached-chains.md)
- [gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す](gap-text-shows-info-sections-and-reach.md)
- [check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](check-applies-strength-per-inspection.md) の、強さの設定が無い単体の `gap` が該当をすべて失敗にすること
- [グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む](../config-model/graph-commands-read-model-built-from-config-not-committed-model-yaml.md)
- [生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](../config-model/section-values-follow-test-categories.md) の、一覧に無い `section` の値を持つ risk で `gap` が止まること
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](../foundation/finding-code-and-status-follow-strength.md) の、失敗の指摘を持つ組と、成り立った組
- [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](../foundation/implicit-inputs-recorded-in-info.md) の、設定ファイルの絶対パスを記録し、読めなかった設定ファイルを記録しないこと
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md)
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md) の、文書と品質特性の item と、情報の一覧の行
- [gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ](../foundation/report-items-ordered-by-id.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)
- [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md) の、読み飛ばしと `sara check` の項目の違反で `gap` が止まること

fixture は、どの節にも該当が無く、対象外に宣言した 8 つの品質特性と有効な risk 1 本で 9 つの品質特性を満たすグラフである。各テストは、
その写しの item を書き換えるか、item を足して欠けを作る。足す item のファイル名の順は、ID の順と逆にする。

| 入力 | 結果 |
|---|---|
| 欠けの無いグラフ（risk を持たない design を含む） | exit code 0 で item が無く、`dryRun` は真、`changes[]` を出さない。`result.info` は `exempt`・`exempt_quality`・`human_judgement`・`reach` の 4 つのキーを持ち、一覧の行は `id`・`name`・`file`、到達率は `total`・`reached`・`ratio` を持つ |
| 文書の 7 つの節のそれぞれに 1 つだけ欠けのあるグラフ | exit code 1 で、その節の契約名を `kind` に持つ `failed` の item が 1 つだけ出る。`label` は文書の name、`info.file` は相対パス、`error` は `E_MITODOKE_` のコードと契約ごとの指摘の文になり、`E_PRECONDITION` は出ない |
| 辺を張る側の item（risk・test_condition・test_case・infrastructure・requirement）を `deprecated` にしたグラフ | 張り先の item の欠けが出て、到達率の分子にも数えない |
| 7 つの欠けを持つグラフのすべての item を `deprecated` にしたものと、`draft` にしたもの | `deprecated` では文書の item も一覧も出ず、到達率は分母が 0 で比が 1 になる。`draft` では有効な item と同じに、7 つの節が契約の順に出る |
| `deprecated` の親と有効な親を持つ requirement と test_case、独自の relation だけで上流につながる requirement、`follows` の無い test_case | 該当にならない |
| use_case への `derives_from` と test_condition への `covers` を独自の型の item だけが張ったグラフ | どちらも欠けとして出て、到達率の分子に数えない |
| 上流の item に逆の relation で書いた辺と、下流の item に書いた辺 | どちらも同じ辺として数え、到達率の分子に入る |
| risk が design だけを `threatens` するグラフ | requirement が欠けになり、到達率の分子に入らない。design は出ない |
| 免除の欄と `human_judgement` の値が、理由の文・空白だけ・長さ 0・null・値の無いキー・文字列でない値 | 理由の文と空白だけのものは、欠けと分母から外れて一覧に出る。残りは欄を持たないものとして、欠けと分母に入り一覧に出ない |
| `human_judgement` を持つ、covers されない test_condition | 一覧に出て、欠けとしても出る |
| 有効な risk の品質特性を 9 つの値のそれぞれにし、対象外の宣言を空にしたグラフ | 残りの 8 つが 9 つの並びの順に出る。item の `label` は品質特性の値で、`info` を持たない |
| 対象外の宣言が無い、空の列、値の無いキー、2 つの特性の宣言（片方の理由は空白だけ） | 宣言した特性だけが外れる |
| 不正な対象外の宣言（知らない特性、理由が無い、理由が長さ 0、同じ特性の重なり） | exit code 2 で `results[]` が空になり、`E_INPUT` の誤りが設定ファイルのパスとキーを名指す |
| 途中の test_condition か末端の test_case が `deprecated` の連鎖を加え、分母を 3、分子を 1 にしたグラフ | 比が 1/3 と一致し、丸めない |
| `follows` されない test_plan だけを足したグラフ | 到達率が 1 未満でも exit code 0 で終わる |
| item が 0 件のグラフ（走査の根がある、無い） | 9 つの品質特性をすべて対象外に宣言すれば exit code 0、宣言が無ければ 9 つとも出て exit code 1。到達率はどれも分母が 0 で比が 1 |
| 7 つの節に 2 つずつ欠けのあるグラフ | 節は契約の順に、節の中は ID の順に並ぶ |
| 別の設定を置いた作業ディレクトリから、相対パスの `--config` で上のディレクトリの設定を指す。同じ所で `--config` を省く | 指した設定を読み、`info.configFile` に絶対パスを記録する。item と 3 つの一覧の `file` は設定ファイルのディレクトリからの相対パスになる。省けば作業ディレクトリの設定を読む |
| 設定の無いサブディレクトリ（上のディレクトリにある）、どこにも設定が無い、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND` で、診断が設定ファイルのパスを名指し、`info` を出さない |
| 壊れた参照、2 つの接続漏れ、両側に書いた辺を持つグラフ | exit code 2 で、違反 1 つにつき `E_INPUT` の誤りが 1 つ、契約名・ID の順にすべて出る。文と `detail` が契約名とファイルの絶対パスを名指し、text の診断も同じ文を 1 行ずつ出す |
| 壊れた参照だけ、接続漏れだけのグラフ（違反の item が stable、`deprecated`） | どれも exit code 2 で、その違反を出す |
| 重複した ID が 3 組と、空の `stale_after` を持つグラフ | exit code 2 で、検証の前段の違反 4 つが契約名・ID の順にすべて出る |
| キーの無い `stale_after` と、一覧に無い `section` の値の risk を、接続漏れとともに持つグラフ | exit code 2 で、読み飛ばした 2 つのファイルだけが `E_INPUT` の誤りになり、違反は出ない |
| コミットした model.yaml が型を持たず、sara.toml が別のディレクトリを走査する fixture で、exit code が 0・1・2 になる実行 | 独自の型の item を読み、その違反を違反として出す。どの実行も、ファイルを作らず書き換えない |
| 設定の無いディレクトリで `--help` か `-h`（`--json` との組と、`--json` の有無のそれぞれで後ろに引数の誤りがある組を含む） | 使い方だけを標準出力に出して exit code 0 で終わり、エンベロープを出さない |
| 知らないオプション（後ろに `--help` がある組を含む）、余分な引数、値の無い `--config` | exit code 2 で、診断が原因の引数を名指す。`--json` では `E_INPUT` で、`detail.argument` がその引数になる |
| 該当があり 3 つの一覧がどれも空でないグラフの text と、該当が無く `human_judgement` だけが空で test_plan の到達率が 1/3 のグラフの text | item の節（無ければ `No findings.`）、空でない一覧の節、`reach` の 3 行の順に並ぶ。全文で確かめ、一覧と到達率の値が `--json` の `result.info` と一致することも確かめる |
| `LANG`・`LC_ALL`・`LANGUAGE` を `ja_JP.UTF-8` と `de_DE.UTF-8` にした、該当あり・該当なし・違反・`--help` の実行 | 出力・診断・exit code が `C` のときと同じで、item の name を除いた部分が ASCII の文字だけになる |

## 範囲

この test_case が確かめるのは `gap` で確かめられる規則だけである。同じ test_condition の次の規則は範囲の外とする。

- 空の値の免除の欄を `check` が違反にしないこと
- 強さの設定があっても単体の `gap` が失敗にすること、`check` が強さの設定と既定の強さに従うこと、`fresh` が該当を失敗にすること
- 報告の強さの指摘のコードと置き場所、強さだけを変えた 2 回の実行の比較
- 強さを報告に下げても、読み飛ばしと `sara check` の項目の違反で止まること
- モデルを読めないこと。独自の定義の誤りは、設定の検証が先に拒む
- 読み飛ばしたファイルを表す item の `key` と `label`
- 一覧に無い `section` の値を `check` が報告することと、`matrix` が止まること
- `fresh` の item の並び
- 環境変数と ref を名指す診断。`gap` はどちらも入力に取らない
- 設定ファイルの選び方、エンベロープの外形、共通の引数と exit code、英語の text 出力を、`check` と `matrix` で展開すること

契約ごとの該当の条件と到達率の数え方の細部は
[つながりの欠けの契約のモジュールの単体のテスト](connection-contract-module-unit-tests.md) が持つ。
不正な対象外の宣言の誤りの文は [設定のモジュールの単体のテスト](../foundation/config-module-unit-tests.md) が持つ。
テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
