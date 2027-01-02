---
id: "ADR-ce25a7ea-1aa5-436b-891f-ac08fcf097d0"
type: adr
name: "エンベロープの subject.name は固定の文字列 documents にする"
description: "エンベロープの results[] の要素の subject.name を、実行した場所や計算機によらない固定の文字列 documents にする。"
section: json-output
status: stable
sources:
  - id: "issue-74"
    resource: "https://github.com/yasunori0418/mitodoke/issues/74"
    title: "cli-upstream: 3 全体の構造の設計を design と ADR に起こす"
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
supersedes:
  - "ADR-4c874628-3899-42e4-9627-4de82605ed11"
references:
  - "ADR-b13e4beb-303c-4428-9d5c-c0cb165c3039"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:29+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:07+09:00"
---
# エンベロープの subject.name は固定の文字列 documents にする

- ステータス: stable
- 日付: 2026-12-04
- 関連: [エンベロープの subject は固定の documents 1 つにする](envelope-subject-fixed-to-documents.md), [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](envelope-results-emptied-on-input-errors-and-interruption.md), [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), GitHub Issue #74, GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定。エンベロープの subject を固定の documents 1 つにする ADR の subject.name の決定を写した

## 背景

outturn は、`results[]` の要素ごとに `subject.name` を必須にし、1 つのエンベロープの中で一意にすることを
求めている。`subject` は item の `id` の導出に関わらない。mitodoke は、1 回の実行で 1 つのドキュメント
グラフだけを扱う。

[エンベロープの subject は固定の documents 1 つにする](envelope-subject-fixed-to-documents.md) は、
`results[]` の要素を常に 1 つにすることと、`subject.name` を固定の文字列 `documents` にすることの 2 つを
決めていた。前者は exit code 2 のときの扱いを加えて書き直すので、後者をこの ADR に写す。

## 決定

エンベロープの `results[]` の要素の `subject.name` は、固定の文字列 `documents` にする。

## 根拠

`subject.name` を固定にすれば、item を参照するときの組（ツール名、`subject`、`id`）が、実行した場所や
計算機によらず同じになる。

読んだ設定ファイルのパスは、トップレベルの `info` に記録するので、`subject` に置かなくても実行を見分け
られる。

## 棄却した代替案

### `subject.name` に読んだ設定ファイルのパスを置く

1 つのリポジトリに設定が複数あるときに実行を見分けられるが、絶対パスは計算機ごとに違い、相対パスは作業
ディレクトリで変わる。
