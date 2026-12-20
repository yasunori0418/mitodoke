---
id: "ADR-efea958d-e3dc-4aa8-9d68-1fa0048f3b97"
type: adr
name: "入力や環境の誤りの原因ごとに outturn の共通コードを割り当てる"
description: "exit code 2 で終わる入力や環境の誤りに、原因ごとに E_INPUT・E_NOTFOUND・E_IO・E_PERMISSION・E_PRECONDITION・E_INTERNAL のどれを置くかを決め、E_INPUT はツールに渡した入力が規則に反することの意味で使う。"
section: json-output
status: deprecated
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
  - id: "issue-215-plan"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215#issuecomment-7691943209"
    title: "#215 の計画 cli-common-modules の決定（2026-12-14）"
justifies:
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
references:
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
  - "ADR-52347fae-c297-43a7-86e2-ff6a2c8b52e2"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T18:19:58+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:14+09:00"
---
# 入力や環境の誤りの原因ごとに outturn の共通コードを割り当てる

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - exit code 2 の誤りに、原因ごとに 6 つの共通コードを置く → `new` の引数の誤りを引数を読む段の誤りに限り、`init` の書く先の親のディレクトリが無いことと、拒んだ初期化を加えた決定に変えて [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
> - `E_INPUT` は「ツールに渡した入力が規則に反する」の意味で使う → [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md)

- ステータス: deprecated
- 日付: 2026-12-14
- 関連: [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), [results[] は 1 つの要素にし、exit 2 の誤りはトップレベルの errors[] に置いて results[] を空にする](envelope-results-emptied-on-input-errors.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

入力や環境の誤り（exit code 2）には outturn の共通コードを使い、`--json` では誤りをトップレベルの `errors[]` に
置くと決めている。どの原因にどの共通コードを置くかは決まっていなかった。outturn の仕様は `E_INPUT` を JSON の
入力の誤りとして書いている。

## 決定

exit code 2 で終わる誤りに、原因ごとに次の共通コードを置く。

| 原因 | 共通コード |
|---|---|
| 引数の誤り、不正な設定、組み込みの定義を変える設定、読めない内容のモデル、読み飛ばし（`check` のほかのサブコマンド）、読めない item か対の JSON | `E_INPUT` |
| 読むべき設定ファイルやモデルのファイルが無いこと、基準のリビジョンを解決できないこと、merge-base が無いこと | `E_NOTFOUND` |
| ファイルの読み書きの失敗、設定のコマンドか git の失敗 | `E_IO` |
| 権限が足りないこと | `E_PERMISSION` |
| 拒んだ起票と記録 | `E_PRECONDITION` |
| モデルの install の失敗、想定外の誤り | `E_INTERNAL` |

`E_INPUT` は、outturn の仕様の文より広く「ツールに渡した入力が規則に反する」の意味で使う。

## 根拠

原因ごとにコードを分ければ、結果を読む側がメッセージの文字列を読まずに原因の種類を区別できる。引数の誤りや
ファイルが無いことはどのツールでも同じ意味なので、共通コードで表せる。

拒んだ起票と記録に `E_PRECONDITION` を使うことは、`check` の違反に `E_PRECONDITION` を使わない決定と食い
違わない。拒んだ起票と記録は契約の違反でなく、実行の前提が成り立たないことである。

## 棄却した代替案

### `E_INTERNAL` のほかはすべて `E_INPUT` にする

原因の区別がメッセージの文字列にしか残らない。

### ツール別のコードを新しく作る

要件が入力や環境の誤りに共通コードを使うと決めており、引数の誤りやファイルが無いことはどのツールでも同じ意味で
ある。
