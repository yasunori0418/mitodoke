---
id: "TC-a16de2d2-88d7-42af-83b9-bdbfcac01594"
type: test_condition
name: "エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する"
description: "エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する"
technique: decision_table
status: stable
mitigates:
  - "RISK-5b8d2eda-2f0d-4fd1-838f-4a6a93900e47"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T18:34:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:20:45+09:00"
---

# エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する

## 検証のテーマ

結果エンベロープが、作業ディレクトリを `workingDirectory` に出し、読んだ設定ファイルの絶対パスと、実際に使った
暗黙の入力の値だけを `info` に記録することを確かめる。
[設定ファイルは作業ディレクトリから読み、作業ディレクトリを workingDirectory に、設定ファイルのパスと暗黙の入力を info に記録する](../../requirements/config-discovery-and-record.md)
は、作業ディレクトリを `info` に書かないこと、設定ファイルの絶対パスを `--config` の有無に依らず記録すること、読めなかった設定ファイルのパスを記録しないこと、
actor の環境変数（`new` は `MITODOKE_GENERATED_BY`、`keep` は `MITODOKE_KEEP_BY`）の値と、`new` と `verify` と `keep` が設定のコマンドから作った人の識別子を使ったときだけ
記録すること、`info` の
キーをキャメルケースにすることを定める。記録の仕方は
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md) が持つ。

[設定ファイルを上のディレクトリから拾うか、読んだ設定と暗黙の入力を info に誤って記録する](../../risks/config-discovery-or-info-record-wrong.md)
の向きのうち、設定ファイルの絶対パスや暗黙の入力を `info` に記録しない向き、`--by` が優先されて使わなかった
環境変数の値を記録する向き、作業ディレクトリを `info` に書く向き、読めなかった設定ファイルのパスを `info` に記録する向きを拾う。

## テスト設計

技法は `decision_table` にした。記録する値は「`--config` で指した」「`--by` を渡した」「actor の環境変数（`new` は
`MITODOKE_GENERATED_BY`、`keep` は `MITODOKE_KEEP_BY`）がある」「設定のコマンドの出力から人の識別子を作った」「`verify` で実行した」「設定ファイルを読めずに exit code 2 で終わる」の 6 つの
条件の組で決まり、同じ
環境変数でも `--by` の有無で記録するかが分かれるからである。条件と動作は前記の要件の文面から取った。

「`--config` で指した」の条件は記録の値を変えず、`--config` の有無に依らず絶対パスを記録することを確かめるために
置いた。`--config` で指す規則では相対パスを渡す。絶対パスを渡すと、引数をそのまま記録する誤りが表に出ない。

どの規則でも、`info` のキーがキャメルケースであることを合わせて確かめる。「人の識別子を作った」規則は `new` と
`verify` と `keep` の端末からの実行なので、疑似端末で流す。

要件は、設定のコマンドから人の識別子を作ったときに `info` へ記録する規則が `new` と `verify` と `keep` に当たると
定める。そのため「`verify` で実行した」の条件を置き、人の識別子を作った規則を `new` と `verify` と `keep` のすべてで確かめる。
環境変数と `--by` の規則は `new` と `keep` の入力なので、「`verify` で実行した」を N にし、`new` と `keep` の両方で展開する。
もう一方のサブコマンドの環境変数だけがある実行では、その値を使わず、記録もしないことを確かめる。

「設定ファイルを読めずに exit code 2 で終わる」の条件は、`--json` を付け、読むべき設定ファイルを欠いて exit code 2
で終わる実行を表す。要件は読めなかった設定ファイルのパスを記録しないと定めるので、この規則では、ほかの条件を
問わず、設定ファイルのパスをトップレベルの `info` に記録しないことを確かめる。ほかの規則では、この条件を N に
した。
