---
id: "ADR-affbedf9-d769-4554-ae5f-86cbf732bb39"
type: adr
name: "OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる"
description: "OKF の index.md を sara check --format json から生成してコミットし、生成し直した結果との食い違いは CI の step が warning として知らせ、CI を失敗にしない。"
section: doc-layout
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
  - id: "issue-662"
    resource: "https://github.com/yasunori0418/layat/issues/662"
    title: "#662"
origin: "issue #160 の PR をマージしたあとの index.md の再生成（2026-12-05）で確定。OKF の index.md を sara check の出力から生成してコミットする ADR を、食い違いの扱いを変えて書き直した"
justifies:
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
supersedes:
  - "ADR-52dccd7e-666c-46f8-8a8d-1a50dd0f721b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:35:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:42+09:00"
---
# OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる

- ステータス: stable
- 日付: 2026-12-05
- 関連: GitHub Issue #160, `dev/scripts/okf-index.sh`, `.github/workflows/check.yml`
- 起点: issue #160 の PR をマージしたあとの index.md の再生成（2026-12-05）で確定。OKF の index.md を sara check の出力から生成してコミットする ADR を、食い違いの扱いを変えて書き直した

## 背景

OKF の読み手は、ディレクトリごとの index.md から item を探す。sara の item には index.md が無く、
一覧は `sara query` や `sara report` で取る。sara を持たない読み手は、これらを使えない。

「リファレンスドキュメントは記述対象のソースから生成し、生成物を持たない」という規範がある。

[OKF の index.md を sara check の出力から生成してコミットする](okf-index-generation.md) は、index.md を
生成してコミットし、生成し直した結果との差分が無いことを契約テストで確かめると決めていた。契約テストは
CI で実行するので、index.md を生成し直していない pull request は CI が失敗した。

item を足す pull request は、どれも同じディレクトリの index.md を変える。複数の pull request を並列に
進めると、index.md が互いに衝突する。先にマージされた pull request があるたびに、残りの pull request は
取り込み直して index.md を生成し直すことになる。これを避けて index.md をマージのあとにまとめて生成すると、
途中の pull request は、生成の動作が正しくても CI が失敗する。

## 決定

ディレクトリごとの index.md を、`sara check --format json` の出力から自前のスクリプトで生成する。
生成した index.md はコミットする。コミットした index.md が生成し直した結果と食い違うことは、CI の step が
warning として知らせ、CI を失敗にしない。

- index.md には item の `name`・`description`・`status` とファイルへのリンクを載せる
- sara の relation は index.md に出さない。OKF の読み手には item の一覧だけを見せる
- `description` を持たない item は、本文の最初の段落で代用する
- index.md のコミットは「リファレンスドキュメントは記述対象のソースから生成し、生成物を持たない」の例外として扱う
- コミットした index.md と生成結果の食い違いを確かめるのは、CI の `okf-index.sh --check` の step だけにする。
  食い違い（exit code 1）は warning にして step を成功で終え、実行の失敗（exit code 2 以上）だけを失敗にする
- 契約テスト `dev/tests/okf-index.sh` は、fixture に対する生成の動作と `--check` の動作だけを確かめる。
  コミットした index.md と生成結果の一致は確かめない
- index.md の食い違いを残した pull request をマージしてよい。index.md は、あとの pull request で生成し直す

## 根拠

OKF の読み手は、リポジトリをそのまま読む。ビルド時に生成する方式では、ビルドを実行しない読み手に
index.md が届かない。そのため「リファレンスドキュメントは記述対象のソースから生成し、生成物を持たない」の例外とし、生成物を
コミットする。

`sara check --format json` は item の一覧とフィールドを機械可読で返すので、frontmatter を
自前で読み直さずに済む。relation を出さないのは、relation が sara のモデルに固有で、OKF の読み手は
その型と向きを解釈できないためである。

食い違いを失敗にしないのは、index.md が item から導ける生成物で、生成し直せば必ず回復できるからである。
食い違いを warning で知らせれば、古い index.md が残っていることは pull request の画面で分かる。一方、失敗に
すると、並列の pull request のすべてが index.md を持つことになり、衝突と生成のやり直しがマージのたびに起きる。

契約テストから実物の一致を外すのは、生成の動作の誤りと、生成し直していないことを、別の結果として
報告するためである。同じ契約テストが両方を確かめていると、生成し直していないだけの pull request で
契約テストが失敗し、生成の動作を壊した変更と区別できない。fixture だけに依る契約テストは、生成の動作を
壊したときにだけ失敗する。

## 棄却した代替案

### index.md を CI で生成して配布物にだけ含める

リポジトリをそのまま読む読み手には届かない。

### relation を Markdown のリンクとして index.md に出す

relation の種類と向きが失われ、OKF の読み手には単なるリンクの束に見える。関係を正しく辿るには
結局 sara が要る。

### 食い違いを CI の失敗のままにし、どの pull request も index.md を生成してコミットする

並列に進める pull request が、同じ index.md を変えて衝突する。先にマージされた pull request があるたびに、
残りの pull request が取り込み直して生成し直すことになる。

### 契約テストは変えず、契約テストの step ごと warning にする

生成の動作を壊した変更でも CI が失敗しなくなる。

### 契約テストに、実物の一致を飛ばす環境変数を足す

契約テストに分岐が増え、CI と手元で確かめる範囲が変わる。実物の一致は CI の step が確かめるので、
契約テストが持つ必要が無い。
