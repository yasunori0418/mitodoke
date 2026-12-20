---
id: "ADR-2a2d9fd1-b21d-4a6b-a070-c0fb909224cb"
type: adr
name: "写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える"
description: "写した契約テストを CLI の受け入れテストにして写した fixture と同じ期待で確かめ、要件と食い違う期待はテスト計画に 1 件ずつ挙げて読み替える。報告の節の該当は failed の item で、情報の節と到達率は result.info の下で確かめる。"
section: json-output
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
supersedes:
  - "ADR-10513046-977b-4fb5-b188-2f658efa242e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:37:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:48+09:00"
---
# 写した契約テストを CLI の受け入れテストにし、要件と食い違う期待はテスト計画に件ごとに挙げて読み替える

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる → [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md)
> - 要件と食い違う期待は、テスト計画に 1 件ずつ挙げて読み替える → [要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える](conflicting-expectations-reinterpreted-in-test-plan-without-changing-scripts.md)
> - 開発用の script と契約テストは変えない → [要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える](conflicting-expectations-reinterpreted-in-test-plan-without-changing-scripts.md)
> - 読み替えの一覧の最初は、更新漏れのキーを持たない期待を `generated_update_check_skipped` を持つ期待に読み替える 1 件にする → 件をテスト計画の一覧に任せる決定に変えて [要件と食い違う写した期待は、script と契約テストを変えずに、テスト計画に件ごとに挙げて読み替える](conflicting-expectations-reinterpreted-in-test-plan-without-changing-scripts.md)
> - 揃えるのは JSON のキー、exit code、`id:` と `file:` の 2 行である → 3 つに限らず、引き継ぐ範囲を期待の種類ごとに決める決定に変えて [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md)
> - 報告の節の該当は `failed` の item で表し、情報の節と到達率は `result.info` の下で揃える → [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md)
> - exit code の意味は、すべてのサブコマンドに共通の規則に従う → [exit code の規則をすべてのサブコマンドに共通の規則として要件に置き、使い方の表示を成功として扱う](exit-code-rule-shared-and-usage-display-succeeds.md)
> - text 出力の見出しと行の形式は揃えない → [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md)
> - 偽の sara に差し替える節は外す → [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md)
> - 単体の報告のサブコマンドの exit code 1 と `check` の強さは別に扱い、受け入れテストは前者を確かめる → [受け入れテストは、単体の報告のサブコマンドの exit code 1 を確かめ、check の強さの設定とは別に扱う](acceptance-tests-check-standalone-report-exit-apart-from-check-strength.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [写した契約テストを CLI の受け入れテストにし、要件と食い違う 1 つの期待だけを読み替える](copied-contract-tests-as-acceptance-with-one-reinterpretation.md), [基準のリビジョンが無い実行で更新漏れを検査しなかったことは、result.info のキー 1 つで表す](skipped-update-check-recorded-in-result-info.md), [サブコマンドの --json は outturn のエンベロープにし、standalone まで適合させる](json-output-conforms-to-outturn.md), [サブコマンドを new・gap・fresh・index・matrix・model・verify・export・check に分ける](subcommands-split-by-function.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストを CLI の受け入れテストにし、要件と食い違う 1 つの期待だけを読み替える ADR を書き直した

## 背景

mitodoke のリポジトリには、文書を管理する shell script と、その契約テストを写した。契約テストは、
結果を `ok   - <説明>` か `FAIL - <説明>` の行で出し、失敗の有無を exit code にする。報告の script
（`sara-gap` と `sara-fresh`）は `--json` で JSON を出し、exit code は 0（該当なし）・1（該当あり）・
2（`sara check` の失敗や引数の誤り）の 3 つである。スキルは、起票の script（`sara-new`）が出す
`id:` と `file:` の 2 行を前提にしている。

報告と起票の script の契約テストには、環境変数で偽の sara に差し替え、JSON の形の異常で exit
code 2 になることや、`sara init` の exit code 3 がそのまま返ることを確かめる節がある。sara-core を
組み込む CLI には差し替える sara の CLI が無いので、これらの節はそのままでは使えない。

写した契約テストの期待を今の要件と突き合わせると、要件と食い違う期待は、`--base` が無い実行の更新漏れの
キーの 1 点に限らなかった。同じ slug の 2 回目の起票の exit code、環境変数の名前、`gap` の節の配列の置き場所、
設定ファイルの探し方などである。`gap` の節の該当は `results[]` の item で表し、`result.info` には情報の節と
到達率だけを置くので、節の配列を `result.info` の下で揃えると要件と食い違う。

## 決定

写した契約テストを CLI の受け入れテストにする。CLI のサブコマンドを、写した fixture と同じ期待で
確かめる。

写した期待のうち要件と食い違うものは、テスト計画に 1 件ずつ挙げて読み替える。開発用の script と契約
テストは変えない。一覧の最初は、「`--base` が無い実行では更新漏れのキーを持たない」という期待を、「検査
しなかったことの記録のキー `generated_update_check_skipped` を持つ」という期待に読み替える 1 件にする。

揃えるのは、JSON のキー、exit code、起票で出す `id:` と `file:` の 2 行である。報告の節の該当（exit code
1）は `results[]` の `status` が `failed` の item で表し、情報の節と到達率は outturn のエンベロープの
`result.info` の下で揃える。exit code の意味は、すべてのサブコマンドに共通の exit code の規則に従う。text
出力の見出しと行の形式は揃えない。偽の sara に差し替える節は外す。

単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、`check` が強さの設定に従って失敗か
報告かを決めることは別に扱い、受け入れテストは前者を確かめる。

## 根拠

script と CLI を同じテストで確かめておけば、写した script を CLI に置き換えるときに、同じ入力で
同じ判定になると示せる。

JSON のキーと `id:`・`file:` の 2 行を揃えるのは、スキルの手順を書き換えずに CLI へ移るためである。
`--json` を outturn のエンベロープにしたので、情報の節のキーは `result.info` の下で揃え、報告の節の該当は
1 件ずつを id で指せる item で表す。同じ該当を item と `result.info` の配列の 2 か所に置くと、片方だけが変わる
誤りの余地ができる。

要件と食い違う期待を、テスト計画で 1 件ずつ名指しして読み替えれば、写した期待を受け入れテストに使う原則を
保ったまま、要件が求める挙動を確かめられる。どの期待を読み替えたかが一覧から読め、一覧に無い期待は写した
fixture と同じまま残る。拒否や exit code を確かめる期待は、期待の値か、fixture か、テストの流し方が変わっても、確かめる価値が残る。

開発用の script は、CLI が置き換えるまでの道具である。要件に合わせて直すと、手元の使い勝手が変わり、
script を呼ぶスキルと CI にも及ぶ。

## 棄却した代替案

### 受け入れテストにしない

CLI のテストは Rust で新しく書き、写した契約テストは script を置き換えるときに捨てる案。置き換えた
あとに、script と CLI の判定が一致しているかを確かめる手段が無い。

### text 出力の見出しと行の形式まで揃える

受け入れテストにし、text 出力の見出し（日本語の節の名前）と行の形式まで揃える案。text 出力の
見出しや並びを変えるたびに、テストも直すことになる。

### 開発用の script と契約テストを、要件に合わせて直す

script と契約テストの期待を変える案。script は CLI が置き換えるまでの道具で、直すと手元の使い勝手が変わり、
script を呼ぶスキルと CI にも及ぶ。

### 要件と食い違う期待を引き継がない

食い違う期待を、読み替えずに受け入れテストから外す案。拒否や exit code を確かめる期待そのものは引き継ぐ
価値があり、読み替えで変わるのは、期待の値か、fixture か、テストの流し方だけである。

### 報告の節の該当を item で表し、同じ一覧を result.info の配列にも置く

写した契約テストの節の配列を、そのまま `result.info` の下で確かめられる案。同じ該当が 2 か所に出て、片方だけが
変わる誤りの余地ができる。
