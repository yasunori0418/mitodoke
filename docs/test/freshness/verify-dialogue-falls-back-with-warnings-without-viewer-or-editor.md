---
id: "TC-eedb233d-11b6-4f21-9d21-ff6984a1bd46"
type: test_condition
name: "verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む"
description: "verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む"
technique: decision_table
status: stable
mitigates:
  - "RISK-59e34329-93d8-4f98-bc15-b90fa3c3633c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T06:23:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:55+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:18:11+09:00"
---
# verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む

## 検証のテーマ

[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md)
のとおり、`verify` の対話が、設定に `viewer_command` が無ければ item のファイルの中身をそのまま標準出力に出し、
`editor_command` が無ければエディタを開かずに空のコメントで記録し、無いキーごとに警告 1 行を対話の前に 1 回だけ標準エラーに
出すことを確かめる。
[verify は端末での人の入力があるときだけ人の確認を記録する](../../requirements/human-verification-recording.md)
のとおり、`<item>` を渡した実行が、`-e` を付けなければ警告を出さず、`-e` を付けて `editor_command` が無ければ何も書かずに
exit code 2 で拒むことも確かめる。

拾う失敗の向きは、
[verify が確認の問いを表示せずに記録するか、枝を上流から順にたどらない](../../risks/verify-skips-review-questions-or-walk-order.md)
の 6 つめの、ビューアとエディタの設定が無いときの動作と警告を誤る向きである。

## テスト設計

技法はデシジョンテーブルにする。動作と警告が、実行の経路、2 つのキーの有無、`-e` の有無の組で決まるからである。`-e` は
対話と併用できないので、対話の規則では N にする。`<item>` を渡した実行はビューアを使わないので、`viewer_command` の有無を
問わない。

警告は、`warning:` で始まる英語の 1 行であることと、最初の表示より前に出ることを確かめる。対話の規則では 2 本以上の item を
表示し、警告が item ごとに繰り返されないことを確かめる。エディタの警告は、1 件も記録しない対話でも展開する。どの規則でも
環境変数 `EDITOR` と `PAGER` に、起動を記録するコマンドを設定し、起動しないことを確かめる。

キーがある規則では、設定のコマンドが `args` に続けてファイルの絶対パスを受け取ること、作業ディレクトリが `mitodoke` を
実行したディレクトリであること、標準入力と標準出力と標準エラーが端末であることを確かめる。
