---
id: "CASE-74d3be73-8fa8-49c5-9cf9-584100ac4a1f"
type: test_case
name: "サブコマンドに共通の引数の読み取りの受け入れテスト"
description: "呼び分けの処理が、使い方の表示と引数の誤りを先に現れたほうで決め、引数の誤りを原因を名指す診断か --json のエンベロープで exit code 2 で終え、使い方と診断に色を付けないことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/cli.rs"
status: stable
covers:
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T11:58:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:17:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:53:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:37+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:36+09:00"
---

# サブコマンドに共通の引数の読み取りの受け入れテスト

## 確かめること

`tests/cli.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しを作業ディレクトリにして実行し、サブコマンドに
共通の引数の読み取りを確かめる。サブコマンドを 1 つも登録していないので、確かめるのは共通のオプションと引数の誤りの
扱いだけである。次の 3 つの test_condition の規則のうち、サブコマンドに依らない部分を確かめる。

- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](subcommand-common-interface.md)
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](input-error-diagnostic-names-its-cause.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](envelope-shape-by-subcommand-kind.md)

| 入力 | 結果 |
|---|---|
| `--help`、`-h`、`--help --nope` | 使い方を標準出力に出して exit code 0 で終わり、標準エラーは空になる |
| `--json --help` | `--help` だけのときと同じ使い方を出し、エンベロープを出さない |
| 未知のオプション（`--nope`）、余分な引数（`extra`）、値の無いオプション（`--config`）、`--nope --help` | exit code 2 で終わり、標準エラーの診断の 1 行目が原因のトークンを名指す |
| `--version`、`__usage_spec__` | 未知の引数として exit code 2 で終わる |
| 引数を付けない実行、値を付けた `--config` だけの実行 | 使い方を標準エラーに出して exit code 2 で終わる |
| `--json` だけの実行 | エンベロープの `errors[0]` が `E_INPUT` で、`message` が `a subcommand is required` になり、`detail` を持たない |
| `--json --nope`、`--nope --json`、`--json extra`、`--json --config` | 標準出力がエンベロープで、`results` が空、`command` が `mitodoke`、`dryRun` が真、`errors[0].code` が `E_INPUT`、`errors[0].detail.argument` が原因のトークン、`errors[0].message` が text の診断の 1 行目から `error: ` を除いた文になり、標準エラーは空になる |
| 疑似端末で実行した `--help`、パイプで実行した `--nope` | 出力に ANSI のエスケープが無い |

疑似端末の補助は、補助で実行した子プロセスの標準入力と標準出力が端末になることを確かめる。バイナリを実行する補助と
同じ標準入出力の構成（標準入力は空、標準出力と標準エラーはパイプ）で起動した子プロセスでは、どちらも端末でない
ことを確かめる。

疑似端末で動いている途中の mitodoke へ入力とシグナルを送る補助は、入力を待っている `verify -i` に送って確かめる。端末に送った Ctrl-C のキーと、
プロセスに送った SIGINT の、どちらでも exit code 130 で終わることと、標準エラーが、選んだつなぎ先（同じ疑似端末かパイプ）にだけ出ることを確かめる。
この補助の端末は、送った入力を出力に写さない。

## 範囲

サブコマンドごとの受け入れテストは、そのサブコマンドを作るときに起こす。足りない引数の誤り、サブコマンドの種類に
合う `dryRun` と `changes[]`、引数のほかの原因を名指す診断は、そのときに確かめる。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
