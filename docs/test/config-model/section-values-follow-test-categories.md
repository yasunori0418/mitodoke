---
id: "TC-f1d6277c-72ad-4437-827e-da218f1312d1"
type: test_condition
name: "生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される"
description: "生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される"
technique: decision_table
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
  - "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:09:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:05:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:39:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:24:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:48:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:21+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:57+09:00"
---

# 生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される

## 検証のテーマ

生成したモデルが risk の `section` に許す値が設定の区分の一覧と一致し、一覧に無い `section` の値を持つ risk が
誤りとして報告されることを確かめる。区分の一覧そのものが形を破る設定は、不正な設定として拒まれることも
確かめる。
[テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../../requirements/test-categories-from-config.md)
が、risk の `section` の値を区分の一覧から導くこと、区分の一覧の形、一覧に無い `section` を持つ risk を
読み飛ばしとして扱うことを定める。

拾う失敗の向きは次の 2 つで、どちらも区分の一覧から risk の `section` に許す値を導く 1 つの処理の入口と出口に
当たるので、1 本で確かめる。

- [設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md):
  risk の `section` の値を区分の一覧と違えて生成する
- [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md): 空の一覧、同じ値を
  2 回持つ一覧、ディレクトリの名前 1 つとして使えない値を持つ一覧のような、区分の一覧の誤りを受け付ける

## テスト設計

技法はデシジョンテーブルにした。区分の一覧が形を満たすか、risk の `section` が一覧にあるか、どのサブコマンドで
読むかの組で、拒むか、読み込むか、読み飛ばしとして報告するかが分かれる。結果が `check` とほかのサブコマンドで
分かれるので、同値分割にしない。

条件と結果は [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../../requirements/test-categories-from-config.md)
から取った。不正な設定を拒むときの終わり方は
[設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md) から取った。

- 1 つ目の条件が N の規則 1 では、区分の一覧の破り方（空・重複・パスの区切り・`.`・`..`）ごとに test_case を
  選ぶ
- 3 つ目の条件は規則 3・4 を分けるためのもので、N は `check` のほかの、ドキュメントグラフを読む
  サブコマンドを指す。規則 1 には、`model` を含む、設定ファイルを読むサブコマンド（`init` を除く）が入る
- 生成したモデルが `section` に許す値が区分の一覧と一致することは、一覧にある値を読み込む規則 2 と、一覧に
  無い値を読み飛ばす規則 3・4 の境で確かめる
