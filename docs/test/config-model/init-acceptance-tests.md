---
id: "CASE-33b9d2cb-0e1c-433f-bbb3-e7e2c25fbdd2"
type: test_case
name: "init の受け入れテスト"
description: "init が設定ファイルだけを作り、すでにあるファイル・ディレクトリ・シンボリックリンクを変えずに拒み、--config のパスに書き、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/init.rs"
status: stable
covers:
  - "TC-df297039-f33f-42fd-a6f6-c64162997101"
  - "TC-996f2265-7f54-4a55-9835-d869677d8511"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-17T21:37:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:53:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:28:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:34+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:33+09:00"
---

# init の受け入れテスト

## 確かめること

`tests/init.rs` の受け入れテストは、ビルドしたバイナリを空の一時ディレクトリで実行し、`init` を確かめる。次の test_condition の、
`init` で展開する規則を確かめる。

- [init が作るのは初期の mitodoke.yaml だけである](init-creates-nothing-but-config-file.md)
- [init は書く先に何かがすでにあるとき、その内容を変えずに拒む](init-refuses-existing-config.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md)
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)

| 入力 | 結果 |
|---|---|
| 空のディレクトリで `init --json` | 増えるのは `mitodoke.yaml` だけで、exit code 0。`results` は `subject.name` が `documents` の 1 要素で、`add` の `file` の item 1 つを持つ。`dryRun` は偽で、`info` を出さない |
| 空のディレクトリで `init` の text | `## changes` に `add` の行 |
| `init` の後の `model` と `model --check` | どちらも exit code 0 で、sara.toml の走査の範囲が `docs` |
| 書く先（作業ディレクトリの `mitodoke.yaml` と、`--config` で指したパス）にファイル・中身のあるディレクトリ・指す先のあるシンボリックリンク・指す先の無いシンボリックリンクのどれかがある | exit code 2 で、診断が書く先のパスを名指す。書く先の種類と内容、リンクの指す先とその内容は変わらず、ファイルもディレクトリも増えない。`--json` では `results` が空、`errors[0].code` が `E_PRECONDITION`、`dryRun` は偽で、`info` を出さない |
| `--config conf/product.yaml` | 増えるのは指したパスのファイルだけで、作業ディレクトリに `mitodoke.yaml` はできない。item の `key` と `label` は `product.yaml` で、`info` を出さない。同じ `--config` の `model` が読める |
| `--config` が無いディレクトリの下を指す | exit code 2、`E_NOTFOUND` で、診断が指したパスを名指す。何も作らず、`info` を出さない |
| `--help`・`-h`・`--json init --help`・`--help --nope`・`--json init --help --nope` | エンベロープを出さずに使い方を出して exit code 0。`--config` の説明は、読む場合にも書く場合にも当てはまる文になる。ファイルを書かない |
| 余分な引数・`--check`・`--nope --help` | exit code 2 で、診断が原因の引数を名指す。`--json` では `errors[0].code` が `E_INPUT`。ファイルを書かない |
| `LANG`・`LC_ALL`・`LANGUAGE` を `ja_JP.UTF-8` と `de_DE.UTF-8` にした実行 | text 出力・診断・使い方・exit code・書いた設定ファイルが `C` のときと同じで、text 出力と使い方と引数の誤りの診断は ASCII の文字だけになる |

## 範囲

雛形の値と、雛形が書き換えずに読めることは `src/init.rs` の単体のテストが確かめる。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
