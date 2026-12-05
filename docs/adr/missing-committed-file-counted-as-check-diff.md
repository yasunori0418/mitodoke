---
id: "ADR-f73b7fe7-3ce1-473d-a32f-95b4fb7d18a0"
type: adr
name: "index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える"
description: "index と model の --check で、比べる相手のコミットしたファイルが無いときは、差分の 1 つとしてそのファイルを failed の item にし、changes[] に add の変更を並べて exit code 1 で終える。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
references:
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:23+09:00"
---
# index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える

- ステータス: stable
- 日付: 2026-12-04
- 関連: [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

`model --check` は、設定から生成し直した `model.yaml` と `sara.toml` を、コミットしたファイルと比べる。
`index --check` は、生成し直した `index.md` をコミットしたファイルと比べる。要件は「差分があれば exit
code 1 で終わる」と決めているが、比べる相手のコミットしたファイルが無いときを決めていなかった。

`--check` は書き込みをせず、書くはずだった変更を `changes[]` に並べる。exit code 1 の該当は `failed` の
item で表す。

## 決定

`model --check` と `index --check` で、比べる相手のコミットしたファイルが無いときは、差分の 1 つとして
扱い、exit code 1 で終える。

- 無いファイルを `failed` の item にする
- `changes[]` に、そのファイルを加える `add` の変更を並べる
- ファイルが有って中身が違うときの表し方は変えない

## 根拠

無いファイルは、生成し直した結果を「加えるはずだった」変更として、差分と同じ形で表せる。生成して
コミットすれば直るという点でも、中身の違う差分と同じである。差分にすれば、`--check` が生成物の欠けを
見逃さない。

## 棄却した代替案

### 入力の誤り（exit code 2）にする

`init` の直後でまだ `model` を実行していないリポジトリの CI が、「生成してコミットすれば直る」差分でなく、
環境の誤りとして止まる。[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
が `init` と `model` を exit code 2 の規則から外した理由（生成の前に動かなくなる）と、逆の向きになる。

### 無いファイルは比べずに exit code 0 で終える

`--check` が生成物の欠けを見逃す。設定から生成した生成物が設定と食い違うか、`--check` が差分を見逃す
懸念の、最も重い向きである。
