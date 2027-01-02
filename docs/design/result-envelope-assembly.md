---
id: "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
type: design
name: "結果エンベロープを outturn のモジュールで組み立てる"
description: "outturn のモジュールが outturn の crate を使って結果エンベロープを組み立て、subject・item と警告・kind とコード・changes と dryRun と label・info への記録を決まった形にし、text 出力もその結果から英語で作る"
section: product-scope
status: stable
satisfies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:03:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:22:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:49:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:19:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:27+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:04+09:00"
---
# 結果エンベロープを outturn のモジュールで組み立てる

## 設計

どのサブコマンドの結果も、outturn のモジュールが outturn のエンベロープとして組み立てる。`--json` の
出力はこのエンベロープで、既定の text 出力もこのエンベロープの結果から作る。サブコマンドのモジュールは、
エンベロープも text 出力も自分で組み立てない。

### outturn の crate の使い方

outturn の Rust の crate を、outturn の側に作って使う。crate は、エンベロープの型と、item の `id` の
導出（`kind` と `key` の組を JCS で正準化して sha256 を取る手順）を持つ。mitodoke の outturn の
モジュールは、この crate を使い、mitodoke のコードと text 出力だけを自分で持つ。mitodoke は crate に
git のコミットで依存し、outturn にタグができたらタグに切り替える。

### subject

エンベロープの `results[]` の要素は、どのサブコマンドでも常に 1 つにし、その `subject.name` は固定の
文字列 `documents` にする。item はすべて、この 1 つの要素に置く。

例外は 2 つある。入力や環境の誤りで exit code 2 で終わる実行と、`verify <item>` のエディタが割り込みで終わるか、コミットが
済まないうちに git が割り込みで終わり、exit code 130 で終わる実行である。`--json` ならエンベロープを出し、`results[]` を空にして、誤りをトップレベルの `errors[]` に置く。コードは、
exit code 2 では outturn の共通コード、130 では `E_MITODOKE_INTERRUPTED` にする。読めなかった設定ファイルの
パスは、トップレベルの `info` に記録しない。

### item と警告の表し方

`check`・`gap`・`fresh` の item は、1 つの文書と 1 つの契約の組（`gap` と `fresh` では文書と節の組）を
単位にし、item の `key` は文書の ID にする。その実行で指摘に働く強さは、その指摘がその実行の exit code を 0 でなくするかで決める。

| 組が持つ指摘 | item の `status` | 指摘を置く場所とコード |
|---|---|---|
| 失敗の指摘を持つ | `failed` | `error` に `E_MITODOKE_<契約名>` |
| 報告の指摘だけを持つ | `success` | `warnings` に `W_MITODOKE_<契約名>` |
| 成り立った | item にしない | なし |

- 文書 1 つに結びにくい `check` の指摘は、ファイルかテスト資産を表す item か、別に決めた文書の item にする。sara-core の指摘と
  ID が重複した文書の対象は [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が、`supersedes` の先・対の JSON・
  test_case とテスト資産の 1:1・テスト資産の重複の違反の対象は [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](structural-contracts-judged-per-item-or-on-whole-graph.md) が持つ
- 単体の `gap` と `fresh` では、該当した組はすべて失敗で、該当した組があれば exit 1 で終える
- `check` は強さの設定に従う。報告の指摘だけなら exit 0 で、`status` は `success` になる
- `gap` の情報の節（`risk_exempt` を持つ要件の一覧、`human_judgement` を持つテスト条件の一覧と、
  `infrastructure_exempt` を持つ `quality` の一覧）と到達率は、item にせず `result.info` に置く
- 基準のリビジョンを渡さない `check` と `fresh` は、generated の更新漏れを検査しなかったことを、item にせず
  `result.info` のキー `generated_update_check_skipped` で記録する。値は真偽値で、検査しなかったときは `true`
  にする。基準のリビジョンを渡した実行では、欠けたグラフで検査しなかったときも、このキーを出さない。text 出力は、同じ結果から、検査
  しなかったことを述べる 1 行を出す
- `check` は、欠けたグラフで働かせなかった契約の名前を、item にせず `result.info` のキー `contracts_not_run` で記録する。
  値は契約名の列で、順は item の並びと同じにする。更新漏れの契約は、基準のリビジョンを渡したときだけ並べる。並べる契約が無い実行では、このキーを出さない
- 再確認待ちの item は、基準時刻より新しい上流を、item の `info` のキー `upstreams` に、`id`・`relation`・`at` を持つ要素の配列で置く。
  失敗の item でも報告の item でも同じ場所に置き、ほかの契約の item はこのキーを出さない
- `matrix` の対応表は、対応の付かないものも含めて item にせず `result.info` に置く。`items` は常に空で、`status` は常に `success` になる

### kind とコードの書き方

item の `kind` は、契約名を小文字のスネークケースで書く。コードは、同じ契約名を大文字にして、
`E_MITODOKE_` か `W_MITODOKE_` の接頭辞を付ける。同じ指摘はどちらの強さでも同じ契約名を持ち、強さの設定で
切り替わるのは接頭辞だけである。sara の検証の種類から契約名への割り当ての表は、sara-core を呼ぶ
モジュールが持ち、outturn のモジュールはその契約名を受け取って `kind` とコードを作る。

### changes・dryRun・label

| サブコマンド | item | `dryRun` | `changes[]` |
|---|---|---|---|
| ファイルを書く `new`・`init`・`index`・`model`・`verify` | 書いたファイル 1 つを item 1 つにする | `false` | `add` か `modify` を並べる |
| `index` と `model` の `--check` | 差分のあるファイルを `failed` の item にし、差分があれば exit 1 で終える。`index` は生成の対象に無いのに残っている `index.md` も `failed` の item にする | `true` | 書くはずだった変更を並べる。残った `index.md` は並べない |
| 読むだけの `check`・`gap`・`fresh`・`matrix`・`export` | `check`・`gap`・`fresh` は「item と警告の表し方」のとおりにする。`matrix` は item を出さない | `true` | 出さない |

`new` の成功の結果は、採番した ID を `result.info` のキー `id` に置く。`--json` の無い成功は、汎用の text 出力でなく、
`id: <ID>` と `file: <パス>` の 2 行をこの順に出す。

`verify <item>` の結果は、記録した item のファイル 1 つを `modify` で並べたもので、ID と人の識別子を `result.info` に置かない。text は汎用の
text 出力にする。対話の `verify -i` は `--json` を持たず、エンベロープも汎用の text 出力も作らない。画面の文は
[verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md) が持つ。

`label` はすべての item に付ける。文書を表す item の `label` は、文書の `name` にする。文書の ID を持たない item（読み飛ばされたファイル、書いたファイル）の `key` と `label` は、
設定ファイルのあるディレクトリからの相対パスにする。例外は 2 つあり、有効な risk を持たない
品質特性を表す item の `key` と `label` は品質特性の値に、テスト資産を表す item の `key` と `label` は資産識別子にする。

### info への記録

- 実行時の作業ディレクトリは、エンベロープの `workingDirectory` に出し、`info` には書かない
- 読んだ設定ファイルの絶対パスは、`--config` で指したときも省いたときも、トップレベルの `info` に記録する。
  読めなかった設定ファイルのパスは記録しない
- 環境変数 `MITODOKE_GENERATED_BY` から取った値と、`new` と `verify` が設定のコマンドの出力から作った人の識別子も、
  トップレベルの `info` に記録する。`MITODOKE_GENERATED_BY` と `--by` の両方があるときは `--by` の値を使い、
  環境変数から値を取らないので、環境変数の値は `info` に記録しない
- トップレベルの `info` に置くこれらのキーは、outturn のフィールドに合わせてキャメルケースにする。`result.info` のキーには
  この規則を当てず、`gap`・`fresh`・`check`・`matrix` のキーはスネークケースにする

### text 出力の言語

既定の text 出力の見出しと、診断の文は、英語に固定する。item の `name` と `description` は、書かれた
言語のまま出す。言語を切り替える仕組みは持たない。

`gap` の text 出力は、`result.info` に置いた情報の一覧と到達率も、item の節のあとに出す。形は
[gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](gap-reports-connections-and-reach.md) が持つ。

`check` の text 出力は、item のあとに `contracts_not_run: <契約名>, <契約名>` と `generated_update_check_skipped: true` を 1 行ずつ、
この順に出す。キーを出さない実行では、その行も出さない。

`fresh` の text 出力は、item の見出しを `kind` のままにし、item のあとに `generated_update_check_skipped: true` の 1 行を、キーを出す実行だけで出す。
再確認待ちの item の行の下には、`check` でも `fresh` でも、上流を 1 行ずつ字下げして出す。形は
[fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする](fresh-checks-premises-then-reports-review-obligations.md) が持つ。

`matrix` の text 出力は、`result.info` に置いた対応表だけを出す。形は
[matrix は、テスト資産ごとに test_case・test_condition・risk を並べ、対応の付かない資産と test_case も出す](../requirements/matrix-lists-test-cases-conditions-and-risks-per-asset.md) が持つ。

## 出典

根拠の決定は次の ADR が持つ。

- [outturn の Rust の crate を outturn の側に作って使う](../adr/outturn-rust-crate-provided-by-outturn.md)
- [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](../adr/envelope-results-emptied-on-input-errors-and-interruption.md)
- [エンベロープの subject.name は固定の文字列 documents にする](../adr/envelope-subject-name-fixed-to-documents.md)
- [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](../adr/update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
- [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](../adr/finding-strength-decided-by-nonzero-exit-code.md)
- [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](../adr/findings-as-failed-items-or-success-item-warnings-by-strength.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
- [matrix の対応表は item にせず result.info に置く](../adr/matrix-table-in-result-info-with-empty-items.md)
- [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](../adr/contract-name-per-sara-validation-kind.md)
- [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](../adr/envelope-changes-dry-run-label-and-path-keys.md)
- [1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする](../adr/one-to-one-violations-placed-on-asset-document-or-config-file.md)
- [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](../adr/index-check-reports-leftover-file-as-outdated-file.md)
- [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](../adr/working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
- [info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る](../adr/implicit-input-info-keys-in-camel-case.md)
- [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](../adr/gap-text-shows-info-sections-after-items.md)
- [matrix の text 出力は、result.info のキーを見出しにし、つながる item をタブの字下げで並べる](../adr/matrix-text-indents-linked-items-under-assets.md)
- [text 出力の見出しと診断の文を英語に固定する](../adr/text-output-and-diagnostics-in-english.md)
- [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](../adr/all-subcommand-json-as-outturn-envelope-up-to-standalone.md)
- [--json は選んだときだけ出す第 2 の契約にし、既定の text 出力は変えない](../adr/json-opt-in-second-contract-keeping-text-default.md)
