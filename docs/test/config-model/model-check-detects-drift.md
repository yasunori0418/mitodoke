---
id: "TC-eef58254-2a45-47c8-bd7f-7ce5faefa64e"
type: test_condition
name: "model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる"
description: "model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる"
technique: decision_table
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:05:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:39:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:24:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:33+09:00"
---

# model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる

## 検証のテーマ

`model --check` が、コミットした model.yaml と sara.toml のどちらかが設定から生成し直した結果と違えば差分を
報告して exit code 1 で終わり、どちらも同じなら exit code 0 で終わることを確かめる。
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
が差分の確かめを求め、
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
が差分のあるときの exit code 1 と、コミットしたファイルが無いことも差分として数え、`changes[]` に `add` の
変更を並べることを、
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md) が差分のある
ファイルを `failed` の item にすることを定める。

拾う失敗の向きは
[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md)
の、`model --check` がコミットした生成物と生成し直した結果の差分を見逃す向きである。この risk はこの向きで
採点されているので、生成の中身を確かめる test_condition とは分けた。

## テスト設計

技法はデシジョンテーブルにした。結果は 2 つのファイルそれぞれに差分があるかの組で決まり、片方だけに差分が
ある組を見逃す誤りを規則で拾える。

条件は model.yaml と sara.toml のそれぞれの差分の有無と、コミットしたファイルが無いこと、結果は上の 3 つの
文書が定める exit code と `failed` の item と `changes[]` の `add` の変更から取った。差分のあるファイルだけが
`failed` の item になることを、4 つの組のそれぞれの規則で示す。コミットしたファイルが無い組は、片方だけが
無くもう片方が同じ組と違う組をファイルごとに規則で示し、両方が無い組を 1 つの規則で示す。`add` の変更は
無いファイルごとに 1 つ並べ、無いファイルと中身の違うファイルの両方を `failed` の item にする。
