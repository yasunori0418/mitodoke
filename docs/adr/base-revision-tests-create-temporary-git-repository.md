---
id: "ADR-078f3faa-79b6-4a27-8c95-1bcdf8883259"
type: adr
name: "基準のリビジョンを使う受け入れテストは、一時ディレクトリに git リポジトリを作り、自分のリポジトリと利用者の設定に依らない"
description: "基準のリビジョンを使う受け入れテストは、fixture を写した一時ディレクトリに git init し、自分のリポジトリの .git、HOME、利用者の git の設定に依らない。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "DSG-e6af0d04-58c4-4c32-83d9-7b0d02fb0dab"
references:
  - "ADR-8188dbd5-87b5-414a-abfb-bfcaa5540ddf"
  - "ADR-ef3a373c-61b0-47c3-ac31-380c1a7e4ee7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:34+09:00"
---
# 基準のリビジョンを使う受け入れテストは、一時ディレクトリに git リポジトリを作り、自分のリポジトリと利用者の設定に依らない

- ステータス: stable
- 日付: 2026-12-30
- 関連: [受け入れテストは fixture だけに依り、実物のモデルを重ねない](acceptance-tests-depend-on-fixtures-only.md), [受け入れテストを統合テストとして置き、ビルドの check で流す](acceptance-tests-as-integration-tests-run-by-build-check.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

基準のリビジョンを使う検査は、git リポジトリの中でしか確かめられない。受け入れテストは fixture だけに依り、ビルドの check の中でも流れる。
ビルドの check に渡るのはビルドに要るファイルだけで、自分のリポジトリの `.git` は無い。

## 決定

- 基準のリビジョンを使う受け入れテストは、fixture を写した一時ディレクトリで `git init` し、テストの中でコミットを作る
- テストは、自分のリポジトリの `.git`、`HOME`、利用者の git の設定に依らない
- ビルドの check には、テストの実行に使う入力として git を加える

## 根拠

一時ディレクトリに作れば、手元でもビルドの check でも同じテストが流れ、飛ばすテストが要らない。コミット、改名、分岐の形も、テストごとに
決められる。利用者の設定に依ると、署名や既定のブランチの名前の違いで、同じテストの結果が変わる。

## 棄却した代替案

### 自分のリポジトリの履歴を使う

ソースを展開したディレクトリが git リポジトリであることを前提にするので、ビルドの check ではそのテストを飛ばすことになる。
