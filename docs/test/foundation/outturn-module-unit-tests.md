---
id: "CASE-f9877f39-313d-495a-839d-2cb02df0fc28"
type: test_case
name: "outturn のモジュールの単体のテスト"
description: "outturn のモジュールが、サブコマンドの種類と exit code 2 かどうかからエンベロープの外形を決め、指摘の強さからコードの接頭辞・item の status・置き場所を揃えて決め、汎用の text 出力と診断の文を作ることを単体のテストで確かめる"
resource: "src/outturn.rs"
status: stable
covers:
  - "TC-b7fe16e9-59eb-4a01-b592-1b82b3264f42"
  - "TC-d6c541e3-cdb3-407b-8010-0f2e25a5a963"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T11:04:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:17:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:54:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:42:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:08+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:46+09:00"
---

# outturn のモジュールの単体のテスト

## 確かめること

`src/outturn.rs` の単体のテストは、outturn のモジュールが組み立てる結果エンベロープの外形と、指摘の置き方を確かめる。
[どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く](envelope-shape-by-subcommand-kind.md)
の決定表の 4 つの規則を、サブコマンドの種類ごとに別のテストで確かめる。

| 入力 | 結果 |
|---|---|
| ファイルを書く種類（`Writes`）で、書いたファイルの item を渡す | `results[]` が `subject.name` が `documents` の 1 要素になり、`dryRun` が偽で、`changes[]` に `add` と `modify` が item の id を指して並ぶ |
| `--check` を付けた生成（`WritesChecked`）で、差分のあるファイルを失敗の item で渡す | `dryRun` が真で、`changes[]` に書くはずだった変更が並び、item が `failed` になる |
| `--check` の差分のファイルを、失敗の強さを渡した `ResultItem::outdated_file` で作り、内容の違うファイルと無いファイルを渡す | item の `kind` が `outdated_file` の `failed` になり、コードが `E_MITODOKE_OUTDATED_FILE`、指摘の文が `differs from the generated content` と `does not exist` になり、`changes[]` に `modify` と `add` が並ぶ |
| 生成の対象に無い残ったファイルを、失敗の強さを渡した `ResultItem::leftover_file` で作る | item の `kind` が `outdated_file`、コードが `E_MITODOKE_OUTDATED_FILE` の `failed` になり、指摘の文が `is not a generated file` で、`changes[]` に並ばない |
| 内容の違うファイルと残ったファイルの item を、報告の強さを渡して作る | どちらの item も `kind` が `outdated_file` の `success` になり、同じ指摘の文が `warnings` に `W_MITODOKE_OUTDATED_FILE` のコードで置かれ、exit code が 0 になる |
| 起票した item の ID と書いたファイルを `created_report` に渡す | 結果の `info` が ID を持ち、item が書いたファイルの `file` の `success` になり、text 出力が `id:` と `file:` の 2 行になる |
| `gap` の情報の一覧と到達率を `gap_report` に渡す | 結果の `info` が 3 つの一覧と `reach` を持ち、空の一覧は空の配列になり、比が丸めない浮動小数になる。exit code は 0 のままになる |
| `gap_report` に item がある場合と無い場合 | text 出力が item の節か `No findings.` のあとに、空でない一覧の節と `reach` の行を続け、比の 1 を `1.0` と書く |
| 3 つの一覧に行を持つ対応表を `matrix_report` に渡す | 結果の `info` が 3 つのキーを持ち、test_case・test_condition・risk が入れ子になり、該当の無い列は空の配列になる。`items` は空で、`dryRun` は真、exit code は 0 になる |
| `matrix_report` に行のある対応表と空の対応表を渡す | text 出力が 3 つの節を並べ、対応する文書を字下げした行にする。空の対応表では `## assets` の 1 行だけになり、`No findings.` を出さない |
| 働かせなかった契約の名前の有無と、更新漏れを検査しなかったかを組み合わせた `check` の情報を `check_report` に渡す | 結果の `info` が、検査しなかったときだけ `generated_update_check_skipped` の真を持ち、名前があるときだけ `contracts_not_run` に渡した順の列を持つ。どちらも無ければ `info` を持たない。text 出力が item の節か `No findings.` のあとに同じキーの行を 1 行ずつ続け、報告の指摘だけなら exit code は 0 になる |
| 上流を持つ再確認待ちの item と空の列を、更新漏れを検査しなかった情報とともに `fresh_report` に渡す | 結果の `info` が `generated_update_check_skipped` の真を持つ。text 出力が item の行の下に上流を字下げした行で並べ、最後に同じキーの行を続ける。item が無ければ `No findings.` のあとに続ける |
| 更新漏れを検査した情報を `fresh_report` に渡す | 結果が `info` を持たず、text 出力に行を続けない |
| 読むだけの種類（`ReadOnly`）で、変更を持つ item を渡す | `dryRun` が真で、`changes[]` を出さない |
| 入力や環境の誤りで exit code 2 で終わる | `results[]` が空になり、誤りがトップレベルの `errors[]` に共通コードで置かれる |
| 中断の文を `interrupted_report` に渡す | `results[]` が空で、`dryRun` が偽になり、`errors[]` が `E_MITODOKE_INTERRUPTED` の 1 つだけになる。exit code は 130 で、text 出力は空になる |
| exit code 2 で、サブコマンドの種類が決まっている実行と決まる前の実行 | `command` と `dryRun` は、決まっていればそのサブコマンドの値、決まる前は `mitodoke` と真になる |

[指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](finding-code-and-status-follow-strength.md)
の決定表の規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| 失敗の指摘を持つ組 | item が `failed` になり、指摘が `error` に `E_MITODOKE_` のコードで置かれる。報告の指摘も持てば `warnings` に置かれる |
| 報告の指摘だけを持つ組 | item が `success` になり、指摘が `warnings` に `W_MITODOKE_` のコードで置かれる |
| 指摘の無い組 | item にならない |
| 同じ契約名で強さだけを変えた組 | `kind` が同じで、コードの接頭辞だけが変わる |
| 失敗の指摘を持つ読むだけの結果 | エンベロープに `E_PRECONDITION` が出ない |

エンベロープの細部と出力は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| 共通コードの 6 つ | どれも `E_` で始まる outturn の共通コードの文字列になる |
| 暗黙の入力の一部だけに値がある実行と、どれにも値が無い実行 | トップレベルの `info` が値のあるキーだけをキャメルケースで持ち、どれにも値が無ければ `info` を出さない。設定ファイルを読まなかった exit code 2 の結果は `configFile` を持たない |
| 1 つの item に失敗の指摘が複数ある | 最初が `error` に、残りのメッセージが `error.detail.additional` に並ぶ |
| 同じ `kind` と `key` の item を複数渡す | 最初の位置に 1 つにまとまり、指摘は現れた順に並ぶ。`kind` が違えば別の item のまま残る |
| item を ID の順と違う順で渡す | item は渡された順のまま並ぶ |
| 文書の item | `id` が `kind` と文書の ID から outturn の導出で作られ、`label` が文書の `name`、`info.file` が設定ファイルのあるディレクトリからの相対パスになる |
| 上流を持つ item と持たない item を、失敗と報告のそれぞれの強さで渡す | どちらの強さでも、上流を持つ item の `info` だけが `upstreams` に `id`・`relation`・`at` の列を持つ |
| 失敗の指摘がある結果、報告の指摘だけの結果、exit code 2 の結果 | exit code がそれぞれ 1・0・2 になる |
| 複数の `kind` の item を持つ結果 | text 出力が `kind` の初めて現れた順に `## <kind>` の見出しを置き、指摘 1 つをタブで区切った 1 行に書く |
| 書いたファイルの item を持つ結果 | text 出力の item の行が `file` の列までになり、`## changes` の節に `add` と `modify` の行が並ぶ |
| item も changes も無い結果 | text 出力が `No findings.` の 1 行になる |
| exit code 2 の誤りを複数持つ結果 | 診断の文が誤り 1 つにつき `error: <message>` の 1 行になり、text 出力は空になる |

入力はテストのコードの中で組み立て、ファイルは読み書きしない。

## 範囲

この test_case が確かめるのは、outturn のモジュールが組み立てるエンベロープと出力の文字列までである。サブコマンドが
どの種類で呼ぶか、エンベロープを標準出力と標準エラーのどちらに出すかは、サブコマンドを作る epic の受け入れテストが
持つ。エンベロープが outturn の仕様に適合するかは、この test_case では確かめない。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
