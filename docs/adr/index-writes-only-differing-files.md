---
id: "ADR-b296ce96-ec43-4144-8769-5ca3eee41058"
type: adr
name: "index は生成した内容と違う index.md だけを書き、書いたファイルだけを結果に並べる"
description: "index は --check が無いとき、生成した内容とファイルの内容が違う index.md だけを書いて結果に並べ、どれも同じなら書かずに No findings. を出す。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
references:
  - "ADR-c1464f38-4961-49e2-bb86-d14a47c8b1df"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:00+09:00"
---
# index は生成した内容と違う index.md だけを書き、書いたファイルだけを結果に並べる

- ステータス: stable
- 日付: 2026-12-19
- 関連: [model は生成した内容と違うファイルだけを書き、--check の差分の item の kind を outdated_file にする](model-writes-only-differing-files-and-reports-outdated-file.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

ファイルを書くサブコマンドは、書いたファイル 1 つを item 1 つにし、`changes[]` に `add` か `modify` を並べると
決めている。`model` は生成した内容と違うファイルだけを書くと決めているが、`--check` の無い `index` が、生成した
内容と同じ `index.md` も書くかは決めていなかった。

## 決定

`--check` の無い `index` は、生成した内容とファイルの内容が違うときだけ `index.md` を書き、結果にも書いた
ファイルだけを並べる。

- 無かったファイルは `add`、違っていたファイルは `modify` の item にする。同じ内容のファイルは書かず、item にもしない
- どの `index.md` も生成した内容と同じなら、何も書かず、text 出力は `No findings.` の 1 行になる

## 根拠

書いたファイルだけを結果に並べれば、生成し直して変わった `index.md` を結果から見分けられる。`changes[]` は
加えた変更を表すので、何も変えていないファイルを `modify` と報告しない。`model` と同じ扱いになる。

## 棄却した代替案

### すべて書く

結果に毎回すべての `index.md` が `modify` として並び、変わったファイルを見分けられない。
