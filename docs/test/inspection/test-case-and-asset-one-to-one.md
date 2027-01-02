---
id: "TC-4f89961d-6b72-4b95-b1bc-f9a97ca840f6"
type: test_condition
name: "外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る"
description: "外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-53ac6801-326d-4313-90e6-077500b20891"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:24:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:20+09:00"
---

# 外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る

## 検証のテーマ

設定で外した資産を除くすべてのテスト資産が、`resource` で自身を指す test_case をちょうど 1 本持つことを
確かめる。あわせて、その対応が `matrix` の対応表に載ることを確かめる。対応表は
[matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md)
が定める。

拾う失敗の向きは、[テスト資産の一覧の重複、除外、種別を読み誤り、test_case との 1:1 と対応表が狂う](../../risks/test-asset-inventory-misread.md) のうち、重複や除外の読み誤りが test_case との 1:1 と `matrix` の対応表に
及ぶ向きである。[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md) への辺が指す、`check` の構造の契約の test_case とテスト資産の 1:1 も
この向きに含まれる。

確かめるのは 1:1 の両側で、test_case の無い資産、資産の無い `resource`、同じ資産を指す 2 本の test_case、
一覧に無い資産を外す設定、test_case を持つ資産を外す設定の 5 通りである。外す設定の 2 通りは、
[テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../../requirements/test-asset-inventory-sources.md)
が、構造の契約の「test_case とテスト資産の 1:1」の項目の違反として `check` が失敗にすると定める。同じ要件は、どの判定も
有効な test_case だけを数えることと、出どころを 1 つも設定していないときは 0 件の一覧として扱うことも定める。

## テスト設計

技法は `equivalence_partitioning` にした。違反になるかは資産と test_case の対応の形だけで決まるので、形ごとに代表を 1 つ選べば
足りる。因子は前記の要件の「test_case とテスト資産の 1:1」の節から取った。違反になる形を無効のクラス、違反にならない形を有効の
クラスに置いた。無効のクラスは、`check` が既定の強さで exit code 1 で終わり、1:1 の契約の指摘が出ることを確かめる。

- 片方だけが 0 件の 2 つのクラスは、対応を 1 件も突き合わせない実装が違反なしにする誤りを拾う。資産が 0 件のクラスは、出どころを
  1 つも設定していない設定と、行の無い一覧のファイルを読む設定の両方で展開する
- `deprecated` の test_case のクラスは、`deprecated` の test_case を数える誤りを、test_case の側・資産の側・除外の側のそれぞれで拾う
- 一覧に無い資産を `resource` が指すクラスは、一覧の `tests/x.rs` に対して `./tests/x.rs` のように、パスとしては同じで文字列が違う
  `resource` でも展開する。資産識別子をパスとして解釈する誤りを拾う
- 1 つの資産が 2 つ以上の違反に当たるときにすべての指摘が出ることは、一覧に無い資産を外し、その資産を有効な test_case が指す
  fixture で確かめる

違反をどの対象の item にするかは
[check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ](check-items-target-document-to-fix-in-contract-order.md)
が確かめる。`matrix` の対応表に載ることは、外していない資産を有効な test_case がちょうど 1 本指すクラスで展開する。ほかの形の
載せ方と、並びと、text 出力は
[matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す](matrix-lists-active-links-and-unmatched-assets-and-cases.md)
が確かめる。
