---
id: "TC-24ab4707-d565-4a31-b886-52af07ae491e"
type: test_condition
name: "new は generated.by に引数、環境変数、端末からの実行に限る人の識別子の順で最初に得られた値を書き、どれも得られなければ起票を拒む"
description: "new は generated.by に引数、環境変数、端末からの実行に限る人の識別子の順で最初に得られた値を書き、どれも得られなければ起票を拒む"
technique: decision_table
status: stable
mitigates:
  - "RISK-b66f195c-cf1f-49fc-88d9-a9837c2869ee"
  - "RISK-42312f8a-458e-4bb8-ab5d-d6518485830f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:39+09:00"
---

# new は generated.by に引数、環境変数、端末からの実行に限る人の識別子の順で最初に得られた値を書き、どれも得られなければ起票を拒む

## 検証のテーマ

`new` が `generated.by` に書く値を、引数 `--by`、環境変数 `MITODOKE_GENERATED_BY`、端末からの実行に限る
人の識別子の順で、最初に得られたものから取ることを確かめる。どれも得られないときは起票を拒む。順序は
[generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md) が定める。

拾う失敗の向きは 2 つある。1 つは [new が generated.by の出どころの優先順位か、拒む値の判定を誤る](../../risks/new-writes-wrong-provenance.md) のうち、`--by` と環境変数の両方があるときに環境変数の値を
書く向きである。もう 1 つは [端末からの実行でないのに、人の確認や human: の generated.by を書く](../../risks/human-record-written-without-terminal.md) のうち、どちらも無く端末からの実行でもないのに、設定のコマンドの
出力から `human:<id>` を作って書く向きである。後者の risk が採点した `verify` の向きは、この test_condition の
対象ではない。

端末からの実行かどうかの判定（標準入力と標準出力の両方が端末であること）は
[端末からの実行の判定を共通のモジュールの 1 か所に置く](../../design/terminal-run-detection.md) の共通の判定に任せ、ここでは条件の値として扱う。端末からの実行は疑似端末で作り、判定を外す
環境変数は使わない。

## テスト設計

3 つの出どころの有無で書く値が決まるので、decision_table を選んだ。条件と動作は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md) から取った。
規則は優先順位のとおりに並べ、上位の出どころがあれば下位の条件を「-」にする。`--by` と環境変数の条件は、
Y を空でない値が指定されていること、N を指定が無いこととする。空の値を拒むこと自体は
[generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](generated-by-rejects-only-empty-quote-backslash-newline.md)
が確かめる。引数 `--by` か環境変数に空の値が指定されたとき、無いものとして次の出どころ（環境変数、端末からの
実行に限る人の識別子）へ移るのか、入力の誤りとして起票を拒むのかは、要件が決めていない。空の値を含む
組み合わせからは、この表で test_case を起こさない。
