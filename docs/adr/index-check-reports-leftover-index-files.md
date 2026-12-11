---
id: "ADR-e2fd62ad-7f07-44a6-aafe-6dde28cc1745"
type: adr
name: "index の検査の実行は、生成の対象に無いのに残っている index.md も差分にする"
description: "index の検査の実行は、型ごとの置き場所のディレクトリとテストの置き場所の下に、生成の対象に無いのに残っている index.md も差分にして failed の item にし、changes[] には並べず、書き出しでは消さない。"
section: commands
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
references:
  - "ADR-f73b7fe7-3ce1-473d-a32f-95b4fb7d18a0"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:39:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:23+09:00"
---
# index の検査の実行は、生成の対象に無いのに残っている index.md も差分にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](missing-committed-file-counted-as-check-diff.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`index --check` は、生成し直した `index.md` をコミットしたファイルと比べ、差分があれば exit code 1 で終わる。
[index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](missing-committed-file-counted-as-check-diff.md) は、比べる相手のコミットしたファイルが無いときも差分にすると決めている。一方、区分を一覧から
外したあとや、置き場所を変えたあとに、生成の対象でなくなった `index.md` が残っているときの扱いは決めて
いなかった。

`--check` は書き込みをせず、書くはずだった変更を `changes[]` に並べる。写した契約テストは、外した区分の
ディレクトリに残った `index.md` を差分として出し、生成の対象でないディレクトリの `index.md` は出さない
ことを期待している。

## 決定

`index --check` は、生成の対象に無いのに残っている `index.md` も差分にし、そのファイルを `failed` の item に
して exit code 1 で終える。

- 見る範囲は、型ごとの置き場所のディレクトリと、テストの置き場所の下（すべての深さ）に限る
- 残った `index.md` は `changes[]` に並べない
- `--check` の無い実行は、残った `index.md` を消さない

## 根拠

この範囲なら、区分を外したあとや置き場所を変えたあとに残る `index.md` を拾い、生成の対象でないディレクトリ
に人が置いた `index.md` は拾わない。写した契約テストの期待も読み替えずに済む。

`changes[]` に並べないのは、書き出しが残った `index.md` を消さないためである。`changes[]` を「書くはずだった
変更」とする要件の文と食い違わない。

## 棄却した代替案

### 走査の範囲の全体を見る

人が置いた `index.md` をすべて差分にし、写した契約テストの期待も読み替えることになる。

### 差分にしない

古い区分の `index.md` が残ったまま CI を通る。

### `changes[]` に `remove` を並べ、書き出しでも残った `index.md` を消す

書き出しがファイルを消すという、一次の文書にも写した契約テストにも無い挙動を足すことになる。
