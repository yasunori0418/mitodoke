---
id: "TC-24ab4707-d565-4a31-b886-52af07ae491e"
type: test_condition
name: "new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む"
description: "new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む"
technique: decision_table
status: stable
mitigates:
  - "RISK-b66f195c-cf1f-49fc-88d9-a9837c2869ee"
  - "RISK-42312f8a-458e-4bb8-ab5d-d6518485830f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:59:49+09:00"
---

# new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む

## 検証のテーマ

`new` が `generated.by` に書く値の出どころを、引数 `--by`、環境変数 `MITODOKE_GENERATED_BY`、端末からの実行に
限る人の識別子の順に、値が空かどうかではなく指定があるかで選ぶことを確かめる。選んだ出どころの値が空のとき、
人の識別子を作る識別子のコマンドの出力を拒んだとき、どの出どころも無く端末からの実行でもないときは、起票を
拒む。順序と選び方は
[generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md) が定める。

拾う失敗の向きは 2 つの risk にある。1 つは [new が generated.by の出どころの優先順位か、拒む値の判定を誤る](../../risks/new-writes-wrong-provenance.md) のうち、`--by` と環境変数の両方があるときに環境変数の値を
書く向きと、識別子のコマンドの不正な出力か失敗したコマンドの出力から `human:<id>` を作って書く向きである。
空の値が指定された出どころを飛ばして次の出どころの値を書く誤りも、出どころの優先順位の誤りとしてここで拾う。
もう 1 つは [端末からの実行でないのに、人の確認や human: の generated.by を書く](../../risks/human-record-written-without-terminal.md) のうち、どちらも無く端末からの実行でもないのに、設定のコマンドの
出力から `human:<id>` を作って書く向きである。後者の risk が採点した `verify` の向きは、この test_condition の
対象ではない。

端末からの実行かどうかの判定（標準入力と標準出力の両方が端末であること）は
[端末からの実行の判定を共通のモジュールの 1 か所に置く](../../design/terminal-run-detection.md) の共通の判定に任せ、ここでは条件の値として扱う。端末からの実行は疑似端末で作り、判定を外す
環境変数は使わない。

## テスト設計

出どころの指定の有無と、選んだ出どころの値が得られるかで書く値が決まるので、decision_table を選んだ。条件と
動作は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md) から取った。
規則は優先順位のとおりに並べ、上位の出どころを選んだら下位の条件を「-」にする。`--by` と環境変数の
「指定がある」は、空の値の指定を含めて Y とし、「値が空である」は指定があるときだけ Y か N にする。
「識別子のコマンドの出力を受け付ける」の N は、末尾の改行を 1 つ除いたあとの出力が空・複数行・`"` や `\` を
含むときと、コマンドが失敗したときを指す。どの出力を拒むかの class は
[識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる](../freshness/human-id-rejected-on-invalid-command-output.md)
が `verify` で確かめるので、この表の規則からは代表の 1 つを選んで test_case を起こす。空の値を拒むこと自体は
[generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](generated-by-rejects-only-empty-quote-backslash-newline.md)
が確かめる。
