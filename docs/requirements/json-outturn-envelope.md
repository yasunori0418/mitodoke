---
id: "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
type: requirement
name: "サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない"
description: "mitodoke のすべてのサブコマンドは --json を選んだときだけ outturn に適合する結果エンベロープを出し、既定の text 出力は変えない。"
section: json-output
status: stable
derives_from:
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:03:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:22:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:27+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:55+09:00"
---
# サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない

## 仕様

mitodoke のすべてのサブコマンドは、`--json` を指定されたときに、outturn の結果エンベロープを stdout に
出す。適合は、schema の検証・リント・id のテストベクタに加えて、§8 の `standalone` まで含める。
`standalone` の満たし方は
[設定ファイルは作業ディレクトリから読み、作業ディレクトリを workingDirectory に、設定ファイルのパスと暗黙の入力を info に記録する](config-discovery-and-record.md)
が定める。

`--json` の出力は、利用者が選んだときだけ出す第 2 の契約である。`--help` が決めた実行は、`--json` があっても
使い方を出し、エンベロープを出さない。`--json` を付けない実行の
text 出力は、この要求によって変わらない。

outturn は exit code の 0 を `success` に、0 以外を `error` に結ぶ。サブコマンドが該当ありで
exit code 1 を返すときは、その該当を `status` が `failed` の item としてエンベロープに表す。

入力や環境の誤りで exit code 2 で終わるときも、`--json` ならエンベロープを出す。誤りはトップレベルの
`errors[]` に outturn の共通コードで置き、`results[]` は空にする。誤りは主体を解決する前に起きるので、
主体の要素に紐づけない。

`mitodoke verify <item> --json` が人の割り込みで中断され、exit code 130 で終わるときも、エンベロープを出す。`-e` のエディタが
割り込みで終わったときと、コミットの git が 130 か SIGINT で終わり、書いたファイルを元の内容に戻したときの、どちらでも同じにする。
トップレベルの `errors[]` に `E_MITODOKE_INTERRUPTED` を 1 つ置き、`results[]` は空にする。エンベロープは、処理の
実行内容と結果を最後に標準出力へ出すもので、その手前にエディタが端末に出すものは、エンベロープの範囲の外とする。
記録を書く直前（`-e` ではエディタを開く直前）までに SIGINT を受けてその場で終わるときは、エンベロープを出さない。

対話の `mitodoke verify -i` は `--json` とは併用できず、引数の誤りとして exit code 2 で終わる。

エンベロープの形は、次のように決める。

- `results[]` の要素は常に 1 つにし、`subject.name` は固定の文字列 `documents` にする。exit code 2 か
  130 で終わるときだけは例外で、`results[]` を空にする
- ファイルを書くサブコマンド（`new`・`init`・`index`・`model`・`verify`・`keep`）は、書いたファイル 1 つを item
  1 つにし、`changes[]` に `add` か `modify` を並べ、`dryRun` を `false` にする
- `keep` の item は、渡された下流の item の文書ではなく、書いた据え置きの記録のファイル 1 つとする
- `index` と `model` の `--check` は、`dryRun` を `true` にし、差分のあるファイルを `failed` の item に
  して、`changes[]` に書くはずだった変更を並べ、差分があれば exit code 1 で終わる
- 読むだけのサブコマンド（`check`・`gap`・`fresh`・`matrix`・`export`）は、`dryRun` を `true` にし、
  `changes[]` を出さない
- `label` はすべての item に付ける。文書を表す item では、文書の `name` にする
- 文書の ID を持たない item（読み飛ばされたファイル、書いたファイル）の `key` と `label` は、設定ファイル
  のあるディレクトリからの相対パスにする

## 出典

根拠の決定は次の ADR が持つ。

- [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](../adr/all-subcommand-json-as-outturn-envelope-up-to-standalone.md)
- [--json は選んだときだけ出す第 2 の契約にし、既定の text 出力は変えない](../adr/json-opt-in-second-contract-keeping-text-default.md)
- [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](../adr/findings-as-failed-items-or-success-item-warnings-by-strength.md)
- [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](../adr/envelope-results-emptied-on-input-errors-and-interruption.md)
- [エンベロープの subject.name は固定の文字列 documents にする](../adr/envelope-subject-name-fixed-to-documents.md)
- [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](../adr/envelope-changes-dry-run-label-and-path-keys.md)
- [keep の結果は、書いた記録のファイル 1 つを item にする](../adr/keep-result-lists-written-record-file-as-item.md)
- [使い方の表示と引数の誤りは先に現れたほうで決め、使い方の表示が決めた実行は --json があっても使い方だけを出す](../adr/help-or-argument-error-decided-by-first-occurrence.md)
- [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](../adr/verify-item-comment-given-by-message-file-or-editor-option.md)
- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
