---
id: "ADR-b269c827-a992-41b9-9c16-a11f00f1b307"
type: adr
name: "基準の側の内容は 1 回の git の起動でまとめて読み、git を呼ぶ回数を item の数に依らなくする"
description: "generated の更新漏れの検査は、基準の側のファイルの内容を git cat-file --batch の 1 回の起動でまとめて読み、git を呼ぶ回数を item の数に依らなくする。"
section: verification
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
references:
  - "ADR-a664e561-1a1e-4e55-832f-a019e538694c"
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
  - "ADR-7622d793-a5fa-4fdf-bab7-554e90ccae14"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:35+09:00"
---
# 基準の側の内容は 1 回の git の起動でまとめて読み、git を呼ぶ回数を item の数に依らなくする

- ステータス: stable
- 日付: 2026-12-30
- 関連: [性能は fixture に加える item の数を変えた 2 つの実行で外部のコマンドを呼ぶ回数を比べて合否を決め、2 乗の伸びは記録した時間を人が見る](performance-judged-by-command-call-counts-with-added-items.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

generated の更新漏れの検査は、基準の側の文書と対の JSON の内容を、作業ツリーの側と比べる。性能の合否は、git を呼ぶ回数が item の数に
依らないことで決める。基準の側の内容を git からどう読むかは決まっていなかった。

## 決定

- 基準の側のファイルの内容は、`git cat-file --batch` の 1 回の起動でまとめて読む
- 更新漏れの検査が git を呼ぶ回数は、item の数にも、変わった item の数にも依らなくする

呼ぶコマンドと回数は [見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](../design/review-obligation-contracts-shared-by-check-and-fresh.md) が持つ。

## 根拠

プロセスの起動の時間は、文書の数が増えるほど積み重なる。1 回の起動で読めば、大きなグラフでも起動の時間は増えない。回数が変わった item の
数にも依らなければ、合否を回数だけで決められる。

## 棄却した代替案

### item ごとに git を起動して読む

呼ぶ回数が、比べる item の数に比例する。

### git のリポジトリを読む crate を使う

基準の側を読む手段が、実行中に呼ぶ外部のプロセスを git と設定のコマンドに限る決定のほかに 1 つ増え、直接の依存も増える。
