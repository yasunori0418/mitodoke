---
id: "TC-3b7a2bd6-93f1-4641-b489-62f96d5c378a"
type: test_condition
name: "人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる"
description: "人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる"
technique: decision_table
status: stable
mitigates:
  - "RISK-42312f8a-458e-4bb8-ab5d-d6518485830f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:59:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:54+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:37+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:29+09:00"
---

# 人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる

## 検証のテーマ

`verify` の人の確認の記録と、`new` が設定のコマンドから作る `human:` の `generated.by` が、標準入力と標準出力の
両方が端末である実行でだけ書かれることを確かめる。
[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
と [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md)
は、端末からの実行を両方が端末である実行とし、`new` と `verify` に同じ判定を使わせ、判定を外す環境変数を
持たないことを定める。判定は
[端末からの実行の判定を共通のモジュールの 1 か所に置く](../../design/terminal-run-detection.md) の 1 か所にある。

[端末からの実行でないのに、人の確認や human: の generated.by を書く](../../risks/human-record-written-without-terminal.md)
の 2 つの向きを拾う。`verify` が端末でない実行で `human:` を書く向きと、`new` が端末でない実行で設定のコマンドから
`human:` を作る向きである。2 つのサブコマンドが同じ判定を使うので 1 本にした。

判定を外す環境変数を持たないことも確かめる対象に含める。[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従い、網羅はしない。写した契約テストが端末の判定を外すのに使う `SARA_VERIFY_TTY=1` と、同じ役の名前の
`MITODOKE_VERIFY_TTY=1` を付けて端末でない実行をしても、`verify` と `new` が拒むことを確かめる。判定の入力が
標準入力と標準出力の端末の判定だけであることは、判定のモジュールの単体のテストで確かめる。

`new` の側は、`--by` も環境変数 `MITODOKE_GENERATED_BY` も無い実行に限る。両方があるときの優先順位は
[new が generated.by の出どころの優先順位か、拒む値の判定を誤る](../../risks/new-writes-wrong-provenance.md)
の側で確かめる。

## テスト設計

技法は `decision_table` にした。判定の入力は「標準入力が端末である」と「標準出力が端末である」の 2 つの条件で、
組ごとに `verify` と `new` の動作が決まるからである。条件と動作は前記の 2 つの要件と設計の表から取った。

片方だけが端末である 2 つの規則が、標準入力か標準出力の片方だけで判定する誤りを拾う。端末の側は疑似端末で流す。
