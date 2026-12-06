---
id: "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
type: requirement
name: "サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする"
description: "mitodoke の CLI は、初期化・起票・報告・生成・確認の記録・出力・検査を、機能ごとに分けた 10 個のサブコマンドで提供する。"
specification: |
  The mitodoke CLI SHALL provide the following subcommands, each for one function: init (generate
  the initial configuration file and directories), new (create an item), gap (report missing
  connections and list the test conditions that a person finally judges), fresh (report items
  awaiting re-confirmation, missing generated updates (items whose body changed in the difference
  from the base revision while `generated.at` did not change), items without a required human
  verification, and expired or overlong `stale_after` values), index (generate index.md), matrix
  (generate the table relating test assets to test cases, test conditions, and risks), model
  (generate model.yaml from the configuration), verify (record human verification; when no item is
  given, walk a branch chosen interactively), export (output the item list as JSON), and check
  (inspect). Every subcommand SHALL provide a --json option. index and model SHALL provide a
  --check option that verifies the generated result does not differ from the committed file. The
  --check option of index and model SHALL end with exit code 1 when there is a difference. When
  the committed file to compare does not exist, the --check option SHALL count it as a difference,
  SHALL represent the file as a failed item, SHALL list an `add` change of the file in
  `changes[]`, and SHALL end with exit code 1. check
  SHALL run the structural contracts, the missing-connection inspection, and the review-obligation
  inspection together, and SHALL decide for each finding whether to fail or to report according to
  the configured strength.
  The missing `generated` update SHALL compare the commit at the merge base of the base revision
  and `HEAD` with the working tree. When the base revision cannot be resolved or there is no
  merge base, mitodoke SHALL end with exit code 2.
  In the missing `generated` update, the body SHALL be the lines outside the frontmatter together
  with `specification` and `specification_<language>` in the frontmatter, and a change of `name`,
  `description`, `status`, a relation or an OKF key SHALL NOT count as a change of the body.
  For a test_condition, the body SHALL also include its paired JSON of test design, and a change
  of the content of the paired JSON, adding it or removing it SHALL count as a change of the body
  even when the Markdown did not change. The paired JSON SHALL be compared ignoring the order of
  keys and whitespace but not the order of arrays. When a paired JSON compared with the base (of a
  test_condition that is not deprecated and has an old path in the base: one in the git diff, one
  of a renamed test_condition, or one in the working tree but not in the base) cannot be read as JSON, check SHALL report it as a violation of the structural contracts (exit code 1) and fresh SHALL end with exit code 2. A paired JSON that git does not track SHALL also count when it exists
  in the working tree, and the paired JSON of a renamed test_condition SHALL be compared with the
  paired JSON of the old path. In comparing the lines outside the frontmatter, the H1 line
  starting with `# ` and whitespace-only differences SHALL always be disregarded, and the other
  disregarded lines SHALL be the lines that start with one of the line prefixes listed in the
  configuration. The list SHALL be empty by default. In a
  run given no base revision, mitodoke SHALL NOT perform the inspection of missing `generated`
  updates, and check and fresh SHALL record in the result that the inspection was not performed.
  The headings of the default text output and the diagnostic messages
  SHALL be in English. The `name` and the `description` of an item SHALL be output in the
  language in which they are written. The CLI SHALL NOT provide a mechanism to switch the
  language.
specification_ja: |
  mitodoke の CLI は、機能ごとに分けた次のサブコマンドを持たなければならない。init（初期の設定ファイルと
  ディレクトリの生成）、new（item の起票）、gap（つながりの欠けの報告と、人が最終的に判断するテスト条件の
  一覧）、fresh（再確認待ち・generated の更新漏れ（基準のリビジョンとの差分で本文が変わったのに
  `generated.at` が変わっていない item）・人の確認が要るのに無い item・stale_after の期限切れと間隔の超過の
  報告）、index（index.md の生成）、matrix（テスト資産とテストケース・テスト条件・リスクの対応表の生成）、
  model（設定からの model.yaml の生成）、verify（人の確認の記録。item を指定しないときは、対話で選んだ枝を
  たどる）、export（item の一覧の JSON の出力）、check（検査）。
  すべてのサブコマンドは --json を持たなければならない。
  index と model は、生成した結果とコミットされたファイルに差分が無いことを確かめる --check を持たなければ
  ならない。`index` と `model` の `--check` は、差分があれば exit code 1 で終わらなければならない。
  比べる相手のコミットしたファイルが無いときは、`--check` はそれを差分として数え、そのファイルを
  failed の item にし、`changes[]` にそのファイルの `add` の変更を並べて、exit code 1 で終わらなければ
  ならない。
  check は、構造の契約・つながりの欠け・見直しの義務の検査をまとめて実行し、指摘ごとに失敗にするか報告に
  するかを設定の強さで決めなければならない。
  generated の更新漏れは、基準のリビジョンと `HEAD` の merge-base のコミットと、作業ツリーを比べ
  なければならない。基準のリビジョンを解決できないときと、merge-base が無いときは、mitodoke は
  exit code 2 で終わらなければならない。
  generated の更新漏れの本文は、frontmatter の外の行に、frontmatter の `specification` と
  `specification_<言語>` を加えたものでなければならず、`name`・`description`・`status`・relation・
  OKF のキーの変更は、本文の変更に数えてはならない。
  test_condition では、対の JSON も本文に含めなければならず、対の JSON の中身の変化と、対の JSON の追加と
  削除は、Markdown が変わっていなくても本文の変更に数えなければならない。対の JSON はキーの順と空白の差を
  数えずに配列の順の差を数えて比べなければならない。base と比べる対の JSON（base に旧パスがあり
  deprecated でない test_condition の対の JSON のうち、git の差分に出たもの、改名した test_condition の
  もの、base に無く作業ツリーにあるもの）を JSON として読めないときは、check は構造の契約の違反として
  報告しなければならず（exit code 1）、fresh は exit code 2 で終わらなければならない。git が追跡していない対の JSON も、作業ツリーにあれば数えなければならず、
  改名した test_condition の対の JSON は旧パスの対の JSON と比べなければならない。frontmatter の外の行の
  比較では、`# ` で始まる H1 の行と空白だけの差を常に除かなければならず、そのほかに除く行は、設定に
  書いた行の先頭の文字列の一覧のどれかで始まる行でなければならない。一覧の既定は空でなければならない。
  基準のリビジョンを渡さない実行では、mitodoke は
  generated の更新漏れの検査をしてはならず、check と fresh は、検査しなかったことを結果に記録しなければ
  ならない。
  既定の text 出力の見出しと、診断の文は、英語でなければならない。item の `name` と `description` は、
  書かれた言語のまま出さなければならない。CLI は、言語を切り替える仕組みを持ってはならない。
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:54:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T12:54:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:46:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:26:58+09:00"
---
# サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする

## 仕様

`mitodoke` の CLI は、機能ごとに分けた次の 10 個のサブコマンドを持つ。

| サブコマンド | 機能 |
|---|---|
| `mitodoke init` | 初期の設定ファイルとディレクトリの生成 |
| `mitodoke new` | item の起票 |
| `mitodoke gap` | つながりの欠けの報告と、人が最終的に判断するテスト条件の一覧 |
| `mitodoke fresh` | 再確認待ち・`generated` の更新漏れ（基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない item）・人の確認が要るのに無い item・`stale_after` の期限切れと間隔の超過の報告 |
| `mitodoke index` | index.md の生成 |
| `mitodoke matrix` | テスト資産とテストケース・テスト条件・リスクの対応表の生成 |
| `mitodoke model` | 設定からの model.yaml の生成 |
| `mitodoke verify` | 人の確認の記録。item を指定しないときは、対話で選んだ枝をたどる |
| `mitodoke export` | item の一覧の JSON の出力 |
| `mitodoke check` | 検査 |

- すべてのサブコマンドは `--json` を持つ。出力の形は [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](json-outturn-envelope.md) が定める
- `index` と `model` は、生成した結果とコミットされたファイルに差分が無いことを確かめる `--check` を持つ。差分があれば exit code 1 で終わる。比べる相手のコミットしたファイルが無いときも差分とし、そのファイルを `failed` の item にして `changes[]` に `add` の変更を並べ、exit code 1 で終わる
- `check` は、構造の契約・つながりの欠け・見直しの義務の検査をまとめて実行し、指摘ごとに失敗にするか報告にするかを設定の強さで決める
- 既定の text 出力の見出しと、診断の文は、英語にする。item の `name` と `description` は、書かれた言語のまま出す。言語を切り替える仕組みは持たない

generated の更新漏れは、基準のリビジョンと `HEAD` の merge-base のコミットと、作業ツリーを比べる。基準の
リビジョンを解決できないときと、merge-base が無いときは、exit code 2 で終わる。
generated の更新漏れの本文は、frontmatter の外の行とする。frontmatter のキーの変更は、`name`・`description`・
`status`・relation・OKF のキーを含め、本文の変更に数えない。`test_condition` では、対の JSON も本文に含める。対の JSON の中身の変化と、対の JSON
の追加と削除は、Markdown が変わっていなくても本文の変更に数える。対の JSON はキーの順と空白の差を数えずに
配列の順の差を数えて比べる。base と比べる対の JSON（base に旧パスがあり `deprecated` でない `test_condition` の対の JSON のうち、git の差分に出たもの、
改名した `test_condition` のもの、base に無く作業ツリーにあるもの）を JSON として読めないときは、`check` は構造の契約の
違反として報告し（exit code 1）、`fresh` は exit code 2 で終わる。git が
追跡していない対の JSON も、
作業ツリーにあれば数える。改名した `test_condition` の対の JSON は旧パスの対の JSON と比べる。基準の
リビジョンを渡さない実行では、generated の更新漏れの検査をしない。`check` と
`fresh` は、検査しなかったことを結果に記録する。frontmatter の外の行の比較では、`# ` で始まる H1 の行と、
空白だけの差を常に除く。そのほかに除く行は、設定に書いた行の先頭の文字列の一覧のどれかで始まる行と
する。一覧の既定は空にする。

## 出典

根拠の決定は次の ADR が持つ。

- [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分ける](../adr/subcommands-split-with-init.md)
- [text 出力の見出しと診断の文を英語に固定する](../adr/text-output-and-diagnostics-in-english.md)
- [generated の更新漏れの検査は、merge-base との差分で、frontmatter の specification とテスト設計の対の JSON も本文に数える](../adr/generated-update-check-body-includes-specification-and-paired-json.md)
- [generated の更新漏れの検査は、merge-base との差分で、frontmatter の外の行とテスト設計の対の JSON を本文に数える](../adr/generated-update-check-body-is-non-frontmatter-lines-and-paired-json.md)
- [更新漏れの比較で固定で除く行は H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/generated-update-excluded-lines-fixed-and-configured.md)
- [基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える](../adr/unresolvable-base-revision-exits-as-input-error.md)
- [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](../adr/missing-committed-file-counted-as-check-diff.md)
