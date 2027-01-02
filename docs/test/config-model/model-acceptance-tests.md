---
id: "CASE-b24d306f-0765-463b-a5bb-1a6f5b940256"
type: test_case
name: "model の受け入れテスト"
description: "model が違うファイルだけを書き、--check で差分のあるファイルを failed の item にして exit code 1 で終わり、不正な設定と無い設定ファイルを exit code 2 で拒み、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる"
resource: "tests/model.rs"
status: stable
covers:
  - "TC-eef58254-2a45-47c8-bd7f-7ce5faefa64e"
  - "TC-169b038c-39aa-4c11-ac57-4fa57d30a2ea"
  - "TC-26254408-d5e8-4f61-bf19-6407cc47cc1c"
  - "TC-e5c3a717-eea9-4ac9-8841-391f266dad1d"
  - "TC-e783a222-5755-4f32-aac6-288c2af4c352"
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-efbbcaa3-fb21-41ac-94a3-b8f8127cd058"
  - "TC-029535e9-7355-4191-8257-c97ad07bff5b"
  - "TC-6e804e8e-bd0f-4bfc-b526-23573005050e"
  - "TC-60c61199-5d73-4bc4-9387-87521c61a288"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T22:21:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:54:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:29:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:57+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:40+09:00"
---

# model の受け入れテスト

## 確かめること

`tests/model.rs` の受け入れテストは、ビルドしたバイナリを fixture の写しで実行し、`model` を確かめる。次の test_condition の、
`model` で展開する規則を確かめる。

- [model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる](model-check-detects-drift.md)
- [model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない](model-writes-only-differing-files.md)
- [設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む](config-keys-and-values-validated.md) と [生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる](builtin-definitions-unchanged-by-config.md) の、exit code 2 でファイルを書かないこと
- [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](../foundation/config-read-from-working-directory.md)
- [どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](../foundation/envelope-shape-by-subcommand-kind.md)
- [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](../foundation/input-error-diagnostic-names-its-cause.md)
- [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../foundation/item-key-and-label.md)
- [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](../foundation/subcommand-common-interface.md)
- [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](../foundation/text-output-in-english.md)

| 入力 | 結果 |
|---|---|
| 生成物の無い設定で `model` を 2 回 | 1 回目は 2 つのファイルを `add` で書いて exit code 0、`dryRun` は偽。2 回目は item が無い。どちらも `results` は `subject.name` が `documents` の 1 要素になる |
| model.yaml と sara.toml の片方だけを書き換えた後の `model` | 書き換えたファイルだけを `modify` で生成した内容に書き直し、もう片方は item にせず、内容も更新時刻も変えない |
| model.yaml と sara.toml の片方が読めず（同じ名前のディレクトリ）、もう片方が無いか違うときの `model` | 読めないのがどちらでも、もう片方を書かずに exit code 2 で終わり、診断が読めないファイルを名指す。`--json` では `results` が空、`errors[0].code` が `E_IO`、`info.configFile` を記録する |
| 先に書く model.yaml が無いか違い、あとに書く sara.toml が読み取り専用で違うときの `model` | model.yaml を生成した内容で残し、sara.toml は変えずに exit code 2 で終わり、診断が sara.toml を名指す。`--json` では `results` が空、`errors[0].code` が `E_PERMISSION`、`info.configFile` を記録する |
| 先に書く model.yaml が読み取り専用で違い、あとに書く sara.toml が無いか違うときの `model` | どちらも書かずに exit code 2 で終わり、診断が model.yaml を名指す。`--json` の結果は上の行と同じ |
| 2 つのファイルの「同じ・違う・無い」の 9 通りの組で `model --check --json` | 違うファイルと無いファイルだけが `outdated_file`（`E_MITODOKE_OUTDATED_FILE`）の `failed` の item になり、無いファイルは `add`、違うファイルは `modify` の変更が並び、差分があれば exit code 1、無ければ 0。ファイルは変わらない。`dryRun` は真 |
| `model --check` の text | `## outdated_file` の見出しと、ファイルごとの指摘の文と `## changes` |
| 知らないキー・空の区分の一覧・組み込みの型の属性・sara-core が拒む独自の定義・YAML として読めないファイル | exit code 2 でファイルを書かず、診断が設定ファイルのパスと原因を名指す。`--json` では `results` が空、`errors[0].code` が `E_INPUT`、`info.configFile` を記録する。sara-core が拒んだ誤りの文は `custom: ` を含む |
| 作業ディレクトリに設定が無い（上のディレクトリにある）、`--config` が無いファイルを指す | exit code 2、`E_NOTFOUND`、`info` を出さない |
| 設定ファイルを読む権限が無い | exit code 2 でファイルを書かず、診断が設定ファイルを名指す。`--json` では `results` が空、`errors[0].code` が `E_PERMISSION` で、`info` を出さない |
| 作業ディレクトリに別の設定があり、`--config` で上のディレクトリの設定を指す | 指した設定を読んで設定ファイルのディレクトリに書き、作業ディレクトリには書かない。item の `key` と `label` は `model.yaml`・`sara.toml` |
| `--help`・`-h`・`--check --help`・`--json model --help`・`--help --nope`、設定の無いディレクトリでの `--help` | 使い方を出して exit code 0。ファイルを書かない |
| `--nope --help`・余分な引数・サブコマンドの前の `--check` | exit code 2。`--json` では `E_INPUT` |
| `LANG`・`LC_ALL`・`LANGUAGE` を `ja_JP.UTF-8` と `de_DE.UTF-8` にした実行 | text 出力・診断・使い方・exit code が `C` のときと同じで、出力は ASCII の文字だけになる |

## 範囲

生成物の中身は [モデルの生成のモジュールの単体のテスト](generate-module-unit-tests.md) が持つ。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
