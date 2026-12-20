---
id: "ADR-908855be-dbd3-48d2-8829-b5f9455094ee"
type: adr
name: "new が自分の規則で拒む起票はすべて E_PRECONDITION にし、E_INPUT は引数を読む段の誤りに限る"
description: "mitodoke new が自分の規則で拒む起票は区切りの後のオプションの誤りや使えない slug を含めてすべて E_PRECONDITION にし、E_INPUT は引数を読む段で分かる誤りと読み飛ばしだけにし、識別子のコマンドを起動できないか、失敗に数える終わり方をしたときは E_IO にする。"
section: json-output
status: deprecated
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
references:
  - "ADR-efea958d-e3dc-4aa8-9d68-1fa0048f3b97"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:14+09:00"
---
# new が自分の規則で拒む起票はすべて E_PRECONDITION にし、E_INPUT は引数を読む段の誤りに限る

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `mitodoke new` が自分の規則で拒む場合は、すべて `E_PRECONDITION` にする → [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
> - `E_INPUT` は、引数を読む段で分かる誤りと、item のファイルの読み飛ばしだけにする → [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
> - 識別子のコマンドを起動できないか、失敗に数える終わり方をしたときは `E_IO` にする → [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md)

- ステータス: deprecated
- 日付: 2026-12-19
- 関連: [入力や環境の誤りの原因ごとに outturn の共通コードを割り当てる](common-codes-assigned-per-input-error-cause.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

exit code 2 で終わる誤りには原因ごとに共通コードを置き、「拒んだ起票と記録」を `E_PRECONDITION`、「引数の誤り」を
`E_INPUT`、「設定のコマンドか git の失敗」を `E_IO` にすると決めている。`mitodoke new` は、区切りの後のオプションや slug の
ように引数で受けた値を、自分の規則で拒む。これが「引数の誤り」と「拒んだ起票」のどちらに当たるかは決めていなかった。

## 決定

`mitodoke new` が自分の規則で拒む場合は、すべて `E_PRECONDITION` にする。

- 当たるのは、使えない slug、既にある出力先、合わない置き場所、必須のフィールドと `description` の欠け、空の `generated.by`、
  出どころが無く端末でない実行、識別子のコマンドの不正な出力、`--` の後のオプションの誤り、sara-core の起票が拒む ID（形の誤りと、
  ほかのファイルが既に持つ ID）である
- `E_INPUT` は、引数を読む段で分かる誤り（位置の引数の数、`--` の前の知らないオプション、`--by` の 2 回の指定、UTF-8 でない
  `--by`）と、item のファイルの読み飛ばしだけにする
- 識別子のコマンドを起動できないか、失敗に数える終わり方をしたときは `E_IO` にする

## 根拠

要件が「起票を拒む」と書く場合が、どれも「拒んだ起票」のコードになる。引数を読む段で分かるかで線を引けば、拒む理由ごとに
どちらのコードにするかを決めずに済む。

## 棄却した代替案

### `--` の後のオプションの誤りと使えない slug を `E_INPUT` にする

要件が「起票を拒む」と書く slug の誤りが「拒んだ起票」のコードにならず、どこで線を引くかを場合ごとに決めることに
なる。
