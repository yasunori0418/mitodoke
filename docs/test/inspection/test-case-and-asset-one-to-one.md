---
id: "TC-4f89961d-6b72-4b95-b1bc-f9a97ca840f6"
type: test_condition
name: "外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る"
description: "外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る"
status: stable
mitigates:
  - "RISK-53ac6801-326d-4313-90e6-077500b20891"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:01:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:27+09:00"
---

# 外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る

## 検証のテーマ

設定で外した資産を除くすべてのテスト資産が、`resource` で自身を指す test_case をちょうど 1 本持つことを
確かめる。あわせて、その対応が `matrix` の対応表に載ることを確かめる。

拾う失敗の向きは、[テスト資産の一覧の重複、除外、種別を読み誤り、test_case との 1:1 と対応表が狂う](../../risks/test-asset-inventory-misread.md) のうち、重複や除外の読み誤りが test_case との 1:1 と `matrix` の対応表に
及ぶ向きである。[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md) への辺が指す、`matrix` の対応表と、`check` の構造の契約の test_case と
テスト資産の 1:1 もこの向きに含まれる。

確かめるのは 1:1 の両側で、test_case の無い資産、資産の無い `resource`、同じ資産を指す 2 本の test_case、
一覧に無い資産を外す設定、test_case を持つ資産を外す設定の 5 通りである。外す設定の 2 通りは、
[テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../../requirements/test-asset-inventory-sources.md)
が、構造の契約の「test_case とテスト資産の 1:1」の項目の違反として `check` が失敗にすると定める。どれも 1 つの
fixture で合否が決まり、因子の表に起こす条件が無いので、テスト設計を持たない。
