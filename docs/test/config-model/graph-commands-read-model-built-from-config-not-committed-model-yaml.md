---
id: "TC-6895a267-2d1b-40d9-870c-cb33e54f1c96"
type: test_condition
name: "グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む"
description: "グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む"
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:50+09:00"
---

# グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む

## 検証のテーマ

ドキュメントグラフを読むサブコマンドが、コミットした model.yaml と sara.toml を読まず、組み込みの定義と設定から
組み立てたモデルで item を読むことを確かめる。
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)
が、ドキュメントグラフを読むサブコマンドはコミットした生成物を読まず、組み込みの定義と設定から組み立てたモデルを使うと
定める。読み込みは [ドキュメントグラフの読み込みを 1 つの結果にまとめる](../../design/unified-graph-loading.md) の 1 か所にある。

fixture の設定には、独自の型とその置き場所を持たせ、その型の item を置く。コミットした model.yaml はどの型も持たない形に
し、sara.toml は走査の範囲を別のディレクトリにする。コミットした生成物を読めば、item はどれも読み飛ばしになるか
読まれない。サブコマンドが exit code 2 で止まらずに独自の型の item を読んだ結果を出すことと、コミットした model.yaml と
sara.toml を書き換えないことを確かめる。ドキュメントグラフを読むサブコマンドのそれぞれで、同じ形の fixture を使う。

拾う失敗の向きは、[設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md) のうち、
ドキュメントグラフを読むサブコマンドがコミットした model.yaml を読み、設定と食い違うモデルで item を読む向きである。

設定と食い違う生成物を置いた 1 つの fixture で合否が決まるので、因子の表に起こさず、テスト設計を持たない。
