---
id: "TC-a94158c4-dc6b-4163-be29-db3657ccf745"
type: test_condition
name: "matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す"
description: "matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-53ac6801-326d-4313-90e6-077500b20891"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:24:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:23+09:00"
---
# matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す

## 検証のテーマ

`matrix` の対応表の中身と形を確かめる。設定で外していない資産と有効な test_case は、対応が付かなくても落ちずに、決まった一覧に出る。
その先につながるのは、有効な test_condition と risk だけである。`--json` と text 出力は、同じ対応を同じ並びで出す。
[matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md)
が、載せるもの、たどる辺、`result.info` のキーと並び、text 出力の形を定める。

拾う失敗の向きは、[テスト資産の一覧の重複、除外、種別を読み誤り、test_case との 1:1 と対応表が狂う](../../risks/test-asset-inventory-misread.md)
のうち、`matrix` が対応の付かないものを対応表から落とすか、`deprecated` の文書を載せるか、つながりを誤るか、text 出力と `--json` で
違う対応を出す向きである。対応表から落ちた資産は表に出ないので、対応表を見ても誤りに気づけない。

一覧の行の読み方は
[テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される](inventory-line-read-as-id-kind-and-name.md)
が、出どころの合わせ方と重複は
[テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](inventory-merges-sources-and-fails-on-duplicates.md)
が確かめるので、ここでは扱わない。

## テスト設計

技法は `equivalence_partitioning` にした。test_case がどの一覧に載るかと、その先に何がつながるかは、因子ごとに独立に決まるので、
クラスごとに代表を選べば足りる。因子は前記の要件から取った。どのクラスも `matrix` が受け付けて exit code 0 で終わる入力なので、
すべて有効にした。

- 「資産と test_case の対応」のクラスでは、どの有効な test_case も 3 つの一覧のどれか 1 つにちょうど 1 回載ることを確かめる。
  `deprecated` の test_case は、どの一覧にも出ないことを見る。外した資産が `assets` に出ず、理由とともに `excluded_assets` に出ることも
  見る
- 有効な文書のクラスでは、test_case・test_condition・risk のそれぞれに、`stable` のほかに `draft` の文書も置き、載ることを見る
- 「covers の先」の「先の item が無い」のクラスは、`covers` が壊れた参照の test_case で作り、`test_conditions` が空になることを見る
- 「型の違う item」のクラスは、不正な relation で作る。`covers` の先は risk、`mitigates` の先は requirement にし、どちらも対応表に
  出ないことを見る
- 「辺を書いた側」のクラスでは、下流の文書に書いた辺と、上流の文書に `is_covered_by` か `is_mitigated_by` で書いた辺が、同じ対応になる
  ことを見る。両側に書いた辺が 1 回だけ出ることも見る
- 「資産のテスト」のクラスでは、`tests` がテスト名を一覧に出た順に持ち、空のテスト名も 1 つに数えることを見る
- 「一覧の件数」の 0 件のクラスは、有効な test_case の無いグラフと、あるグラフの両方で展開する。前者では、3 つの一覧が空の配列になり、
  text 出力が `## assets` の 1 行だけになることを見る。後者では、すべての有効な test_case が `test_cases_without_asset` に載ることを見る
- 「ID の重複がある」のクラスは、同じ ID の test_case を 2 つ置き、どちらもファイルのパスの順に載って、同じ `covers` の先を持つことを
  見る。同じ ID の test_condition と risk でも、どちらもファイルのパスの順に載ることを見る。「グラフ」のほかの違反のクラスでは、違反に関わらない資産の対応が変わらないことを見る

因子にしない次の 3 つは、クラスの代表を組み合わせたグラフで確かめる。

- 並び。一覧に書いた順と資産識別子の順、文書のファイル名の順と ID の順が食い違うグラフで、どの配列も決まった順に並ぶことを見る
- `file` の基点。`--config` で別のディレクトリの設定ファイルを指して実行し、`file` が設定ファイルのあるディレクトリからの相対パスに
  なることを見る
- 出力の全文。3 つの節のどれにも、test_case から risk までつながる行があるグラフで、`--json` の `result` と text 出力の全文を比べる。`items` が空で `status` が `success` であること、
  text 出力の行の字下げと欄、日本語の外す理由が書かれたまま出ること、`No findings.` が出ないことも、この比較で見る
