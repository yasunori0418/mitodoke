---
id: "ADR-52347fae-c297-43a7-86e2-ff6a2c8b52e2"
type: adr
name: "results[] は 1 つの要素にし、exit 2 の誤りはトップレベルの errors[] に置いて results[] を空にする"
description: "エンベロープの results[] の要素は 1 つにし、--json の実行が exit code 2 で終わるときは、誤りをトップレベルの errors[] に outturn の共通コードで置いて results[] を空にする。"
section: json-output
status: deprecated
sources:
  - id: "issue-74"
    resource: "https://github.com/yasunori0418/mitodoke/issues/74"
    title: "cli-upstream: 3 全体の構造の設計を design と ADR に起こす"
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
supersedes:
  - "ADR-4c874628-3899-42e4-9627-4de82605ed11"
references:
  - "ADR-b13e4beb-303c-4428-9d5c-c0cb165c3039"
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
  - "ADR-ce25a7ea-1aa5-436b-891f-ac08fcf097d0"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:28+09:00"
---
# results[] は 1 つの要素にし、exit 2 の誤りはトップレベルの errors[] に置いて results[] を空にする

> **廃止（2026-12-31）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `results[]` の要素を 1 つにする → [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md)
> - exit code 2 の誤りをトップレベルの `errors[]` に共通コードで置き、`results[]` を空にする → 人の割り込みで終わるときも `results[]` を空にする決定に広げて [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md)
> - 読めなかった設定ファイルのパスを、トップレベルの `info` に記録しない → [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [エンベロープの subject は固定の documents 1 つにする](envelope-subject-fixed-to-documents.md), [エンベロープの subject.name は固定の文字列 documents にする](envelope-subject-name-fixed-to-documents.md), [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), GitHub Issue #74, GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定。エンベロープの subject を固定の documents 1 つにする ADR を書き直した

## 背景

mitodoke は、1 回の実行で 1 つのドキュメントグラフだけを扱う。
[エンベロープの subject は固定の documents 1 つにする](envelope-subject-fixed-to-documents.md) は、
エンベロープの `results[]` の要素を常に 1 つにすると決めた。

入力や環境の誤り（exit code 2）には、outturn が定める共通コードを使うと決めてある。しかし、exit code 2 の
ときに `--json` でエンベロープを出すかは決まっていなかった。outturn の仕様は次の 3 つを定めている。

- stdout には単一のエンベロープだけを出さなければならない（1 節。MUST）
- 主体の列挙や解決の前に起きた全体の誤りは、トップレベルの `errors[]` に置く。解決した主体に紐づく誤りを
  そこに置いてはならない（2 節）
- `results[]` の要素は 0 個以上である（2 節）

読んだ設定ファイルの絶対パスは、トップレベルの `info` に記録すると決めてある。

## 決定

エンベロープの `results[]` の要素は 1 つにする。

`--json` の実行が exit code 2 で終わるときも、エンベロープを出す。誤りはトップレベルの `errors[]` に、
outturn の共通コードで置く。このとき `results[]` は、要素を 1 つにする規則の例外として空にする。読めなかった
設定ファイルのパスは、トップレベルの `info` に記録しない。

## 根拠

1 回の実行で扱うグラフは 1 つなので、exit code 2 でない実行では `results[]` を分ける理由が無い。

exit code 2 の誤りは、主体を解決する前の誤りである。outturn の 2 節に従ってトップレベルの `errors[]` に
置けば、1 節の MUST を守ったまま共通コードを置く場所ができる。主体を解決していないので、`results[]` は
空になる。

トップレベルの `info` に記録するのは、読んだ設定ファイルのパスである。読めなかったファイルのパスは当たらない。

## 棄却した代替案

### exit code 2 ではエンベロープを出さない

outturn の 1 節の MUST に反する。共通コードを置く場所も無くなる。

### exit code 2 でも `results[]` を 1 つにして、誤りを主体の `errors[]` に置く

主体を解決する前の誤りを主体に紐づけることになり、outturn の 2 節の MUST NOT に当たる。
