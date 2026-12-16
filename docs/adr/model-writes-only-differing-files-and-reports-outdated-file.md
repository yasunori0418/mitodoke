---
id: "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
type: adr
name: "model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする"
description: "model は、--check の無い実行では生成した内容と違うファイルだけを書いて無かったファイルを add、違ったファイルを modify の item にし、--check では差分のファイルを kind が outdated_file の failed の item にする。"
section: commands
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
references:
  - "ADR-f73b7fe7-3ce1-473d-a32f-95b4fb7d18a0"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:29+09:00"
---
# model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする

- ステータス: stable
- 日付: 2026-12-15
- 関連: [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](missing-committed-file-counted-as-check-diff.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

ファイルを書くサブコマンドは、書いたファイル 1 つを item 1 つにし、`changes[]` に `add` か `modify` を並べると決めている。`index` と `model` の `--check` は、差分のあるファイルと、無いファイルを `failed` の item にする。同じ内容のファイルを書くか、差分の item の `kind` を何にするかは決まっていなかった。

## 決定

`model` の引数は `--check` だけにする。

- `--check` の無い実行は、生成した内容とファイルの内容が違うときだけ書く。無かったファイルは `add`、違っていたファイルは `modify` の item にし、同じ内容のファイルは書かず item にもしない
- `--check` は書かず、違うファイルと無いファイルを `failed` の item にし、`kind` を `outdated_file`（コード `E_MITODOKE_OUTDATED_FILE`）にする。指摘の文は、違うときを `differs from the generated content`、無いときを `does not exist` にする
- `index --check` の差分の item も、同じ `kind` を使う

## 根拠

`changes[]` は加えた変更を表すので、何も変えていないファイルを `modify` と報告しない。`index --check` の差分も同じ意味なので、`kind` を共有すれば利用者が覚える名前が 1 つで済む。

## 棄却した代替案

### 内容が同じでも毎回 2 つのファイルを書く

`changes[]` は加えた変更を表すので、何も変えていないファイルを `modify` と報告することになる。

### `kind` を `model` 専用の名前にする

`index --check` の差分も同じ意味で、利用者が 2 つの名前を覚えることになる。
