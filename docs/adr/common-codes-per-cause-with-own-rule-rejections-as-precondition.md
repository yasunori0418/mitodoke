---
id: "ADR-5179a0ee-8c54-45b8-b8eb-75aec3274697"
type: adr
name: "入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする"
description: "exit code 2 で終わる入力や環境の誤りに、原因ごとに E_INPUT・E_NOTFOUND・E_IO・E_PERMISSION・E_PRECONDITION・E_INTERNAL のどれを置くかを決め、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION に、new では引数を読む段で分かる誤りだけを引数の誤りとして E_INPUT にし、E_INPUT はツールに渡した入力が規則に反することの意味で使う。"
section: json-output
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
supersedes:
  - "ADR-efea958d-e3dc-4aa8-9d68-1fa0048f3b97"
  - "ADR-908855be-dbd3-48d2-8829-b5f9455094ee"
references:
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
  - "ADR-ad38c186-5707-41a2-a2d6-3605ae591b1e"
  - "ADR-f92ea990-92bb-45c1-9b2a-f71aebfbd9ac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:16+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:03+09:00"
---
# 入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md), [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。入力や環境の誤りの原因ごとに outturn の共通コードを割り当てる ADR と、new が自分の規則で拒む起票はすべて E_PRECONDITION にし、E_INPUT は引数を読む段の誤りに限る ADR を書き直した

## 背景

入力や環境の誤り（exit code 2）には outturn の共通コードを使い、`--json` では誤りをトップレベルの `errors[]` に
置くと決めている。どの原因にどの共通コードを置くかを決める必要がある。outturn の仕様は `E_INPUT` を JSON の
入力の誤りとして書いている。

`mitodoke new` は、区切りの後のオプションや slug のように引数で受けた値を、自分の規則で拒む。これが引数の誤りと
拒んだ起票のどちらに当たるかも決める必要がある。

## 決定

exit code 2 で終わる誤りに、原因ごとに次の共通コードを置く。

| 原因 | 共通コード |
|---|---|
| 引数の誤り（`new` では引数を読む段で分かる誤り）、不正な設定、組み込みの定義を変える設定、読めない内容のモデル、読み飛ばし（`check` のほかのサブコマンド）、読めない item か対の JSON | `E_INPUT` |
| 読むべき設定ファイルやモデルのファイルが無いこと、`init` の書く先の親のディレクトリが無いこと、基準のリビジョンを解決できないこと、merge-base が無いこと | `E_NOTFOUND` |
| ファイルの読み書きの失敗、設定のコマンドか git の失敗 | `E_IO` |
| 権限が足りないこと | `E_PERMISSION` |
| 自分の規則で拒んだ起票・記録・初期化（`new` が引数で受けた値を拒むものを含む） | `E_PRECONDITION` |
| モデルの install の失敗、想定外の誤り | `E_INTERNAL` |

`E_INPUT` は、outturn の仕様の文より広く「ツールに渡した入力が規則に反する」の意味で使う。

誤りの型ごとの写しは [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md) が、`new` が拒む理由と引数を読む段の誤りの細目は
[new は検査を通した起票を、実行時に差し替えた雛形と sara-core の起票で書く](../design/new-item-written-through-sara-core-init-with-runtime-template.md) が持つ。

## 根拠

原因ごとにコードを分ければ、結果を読む側がメッセージの文字列を読まずに原因の種類を区別できる。引数の誤りや
ファイルが無いことはどのツールでも同じ意味なので、共通コードで表せる。

拒んだ起票・記録・初期化に `E_PRECONDITION` を使うことは、`check` の違反に `E_PRECONDITION` を使わない決定と
食い違わない。これらは契約の違反でなく、実行の前提が成り立たないことである。初期化を拒むときに満たされて
いないのも、「まだファイルが無い」という実行の前提である。

`new` では、要件が「起票を拒む」と書く場合が、どれも拒んだ起票のコードになる。引数を読む段で分かるかで線を引けば、
拒む理由ごとにどちらのコードにするかを決めずに済む。

## 棄却した代替案

### `E_INTERNAL` のほかはすべて `E_INPUT` にする

原因の区別がメッセージの文字列にしか残らない。

### ツール別のコードを新しく作る

要件が入力や環境の誤りに共通コードを使うと決めており、引数の誤りやファイルが無いことはどのツールでも同じ意味で
ある。

### `--` の後のオプションの誤りと使えない slug を `E_INPUT` にする

要件が「起票を拒む」と書く slug の誤りが拒んだ起票のコードにならず、どこで線を引くかを場合ごとに決めることに
なる。
