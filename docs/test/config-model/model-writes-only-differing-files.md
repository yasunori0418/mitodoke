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
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:35:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:36+09:00"
---

# model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない

## 検証のテーマ

`--check` の無い `model` が、生成物ごとに、無いファイルを書いて `add` の item にし、生成した内容と違うファイルを書き直して
`modify` の item にし、同じ内容のファイルを書かずに item にもしないことを確かめる。
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
が、生成物を設定ファイルのあるディレクトリの直下に書くと定め、
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md) が `model` を設定からの model.yaml の生成とする。
違うファイルだけを書き、同じ内容のファイルを item にしないことは
[組み込みの定義と設定からモデルを組み立て、model と init がファイルを書く](../../design/model-assembly-and-generated-files.md)
が定める。

拾う失敗の向きは [設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md) の、生成物が設定と食い違ったまま残るか、
`changes[]` が加えていない変更を報告する向きである。`--check` の差分の報告は
[model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる](model-check-detects-drift.md)
が確かめるので、ここでは `--check` の無い実行だけを扱う。

## テスト設計

技法は同値分割にした。生成物は model.yaml と sara.toml の 2 つで、どちらもファイルの状態が「無い」「生成した内容と違う」
「同じ」「読めない」「読めるが書けない」の 5 つに分かれる。どちらも読めて書けるときは、ファイルごとに結果が独立して決まる。

因子は 2 つの生成物の状態と、設定ファイルの場所にした。「読めない」と「読めるが書けない」のほかは exit code 0 で終わる有効の入力で、生成物の状態の
期待はクラスごとに 1 つ（無い → 書いて
`add`、違う → 書き直して `modify`、同じ → 書かず item にしない）に決まる。同じ内容のファイルは、実行の前後でファイルの
更新時刻と内容が変わらないことも確かめる。

「読めない」は、同じ名前のディレクトリがあるときなどである。2 つのファイルを両方調べてから書くので、片方が読めないときは
exit code 2 で終わり、もう片方も書かないことを確かめる。もう片方は「無い」か「生成した内容と違う」にし、読めないファイルを
model.yaml にした組と sara.toml にした組の両方で展開する。

「読めるが書けない」は、生成した内容と違う読み取り専用のファイルなどである。先に書くファイルを「無い」か「生成した内容と違う」に、
あとに書くファイルを「読めるが書けない」にし、先に書いたファイルが生成した内容のまま残って exit code 2 で終わることを確かめる。
先に書くファイルのほうが書けない組も加え、もう片方も書かずに exit code 2 で終わることを確かめる。
この終わり方は [1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../../requirements/single-cli-subcommand-contracts.md)
が定める。

設定ファイルを `--config` で別のディレクトリに指したときは、生成物が
そのディレクトリの直下にでき、作業ディレクトリにはできないことを確かめる。
