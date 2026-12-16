---
id: "TC-169b038c-39aa-4c11-ac57-4fa57d30a2ea"
type: test_condition
name: "model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない"
description: "model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:35:24+09:00"
---

# model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない

## 検証のテーマ

`--check` の無い `model` が、生成物ごとに、無いファイルを書いて `add` の item にし、生成した内容と違うファイルを書き直して
`modify` の item にし、同じ内容のファイルを書かずに item にもしないことを確かめる。
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
が、生成物を設定ファイルのあるディレクトリの直下に書くと定め、
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md) が `model` を設定からの model.yaml の生成とする。

拾う失敗の向きは [設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md) の、生成物が設定と食い違ったまま残るか、
`changes[]` が加えていない変更を報告する向きである。`--check` の差分の報告は
[model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる](model-check-detects-drift.md)
が確かめるので、ここでは `--check` の無い実行だけを扱う。

## テスト設計

技法は同値分割にした。生成物は model.yaml と sara.toml の 2 つで、どちらもファイルの状態が「無い」「生成した内容と違う」
「同じ」の 3 つに分かれ、ファイルごとに結果が独立して決まる。

因子は 2 つの生成物の状態にした。どのクラスも exit code 0 で終わる有効の入力で、期待はクラスごとに 1 つ（無い → 書いて
`add`、違う → 書き直して `modify`、同じ → 書かず item にしない）に決まる。同じ内容のファイルは、実行の前後でファイルの
更新時刻と内容が変わらないことも確かめる。
