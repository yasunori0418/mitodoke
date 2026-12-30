---
id: "ADR-8d65cace-335b-4a62-a28d-8e0e42d3a874"
type: adr
name: "generated の更新漏れの検査は、merge-base との差分で、frontmatter の外の行とテスト設計の対の JSON を本文に数える"
description: "基準のリビジョンと HEAD の merge-base のコミットと作業ツリーを比べ、frontmatter の外の行と test_condition の対の JSON が変わったのに generated.at が変わっていない item を更新漏れとして挙げ、基準のリビジョンが無ければ検査せずにそのことを記録する。"
section: verification
status: deprecated
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
  - id: "issue-113"
    resource: "https://github.com/yasunori0418/mitodoke/issues/113"
    title: "epic: test_condition にテスト設計の技法を表すフィールドを加える — technique と対の JSON、その検査"
  - id: "issue-74"
    resource: "https://github.com/yasunori0418/mitodoke/issues/74"
    title: "cli-upstream: 3 全体の構造の設計を design と ADR に起こす"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
supersedes:
  - "ADR-d9b3f9ad-3587-429b-ac1e-d3075d3fb58b"
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:39:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:26:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:43+09:00"
---
# generated の更新漏れの検査は、merge-base との差分で、frontmatter の外の行とテスト設計の対の JSON を本文に数える

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - base と比べる対の JSON を読めないとき、`check` は構造の契約の違反とし、`fresh` は exit code 2 で終える → 作業ツリーの側に限り、基準の側は `check` も `fresh` も exit code 2 で終える決定に変えて [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
> - そのほかの決定のすべて（時刻を比べないこと、本文に数える範囲、対の JSON の比べ方、比べる 2 点、除く行の参照先、新規・削除・改名の扱い、報告に留めること、基準のリビジョンが無い実行） → [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)

- ステータス: deprecated
- 日付: 2026-12-06
- 関連: [generated の更新漏れの検査は、merge-base との差分で、frontmatter の specification とテスト設計の対の JSON も本文に数える](generated-update-check-body-includes-specification-and-paired-json.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md), [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), GitHub Issue #181, GitHub Issue #160, GitHub Issue #113, GitHub Issue #74
- 起点: issue #181 の grilling（2026-12-06）で確定。generated の更新漏れの検査は、merge-base との差分で、frontmatter の specification とテスト設計の対の JSON も本文に数える ADR を書き直した

## 背景

本文を変えたら `generated` を更新する規約がある。`generated.at` が古いまま残ると、上流の relation を辿る
鮮度の比較が、本文の変更を見落とす。そのため、base との差分で本文が変わったのに `generated.at` が
変わっていない item を、更新漏れとして挙げている。

前の ADR は、frontmatter の `specification` と `specification_<言語>` も本文に数えていた。規範は本文の
「## 仕様」節に置き、frontmatter に規範文のフィールドを持たないことにした
（[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)）
ので、本文に数える範囲の決定だけを変える。この ADR は、前の ADR の決定のうち本文に数える範囲のほかを
すべて写す。

## 決定

base との差分で本文が変わったのに `generated.at` が変わっていない item を、更新漏れとして挙げる。時刻は
比べない。

- 本文は、frontmatter の外の行とする。`name`・`description`・`status`・relation・OKF のキーの変更は、
  本文の変更に数えない
- `test_condition` では、対の JSON も本文に数える。対の JSON の中身が変わったら、Markdown が変わって
  いなくても本文が変わったとみなす。JSON を加えた場合と消した場合も、本文が変わったとみなす
- 対の JSON はキーの順と空白の差を数えず、配列の順の差は数える。base と比べる対の JSON を JSON として
  読めないときは、`check` は構造の契約の違反として報告し（exit code 1）、`fresh` は exit code 2 で終える。
  base と比べない対の JSON は読まない
- base と比べる対の JSON は、base に旧パスがあり `deprecated` でない `test_condition` の対の JSON の
  うち、git の差分に出たもの、改名した `test_condition` のもの、base に無く作業ツリーにあるものとする
- git が追跡していない対の JSON も、作業ツリーにあれば数える
- 比べる 2 点は、基準のリビジョンと HEAD の merge-base（`git merge-base <base> HEAD`）のコミットと、
  作業ツリーとする
- frontmatter の外の行の比較で除く行は、[更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
  が決める
- 新しく足した item と削除した item は対象にしない。改名した item は旧パスの内容と比べる。改名した
  `test_condition` の対の JSON は旧パスの対の JSON と比べる。Markdown と JSON を一緒に改名して中身が
  同じなら、本文が変わったとみなさない
- 挙げた結果は報告に留める
- 基準のリビジョンを渡さない実行では、この検査をしない。`check` と `fresh` は、検査しなかったことを
  結果に記録する。基準のリビジョンを暗黙に決めることはしない

## 根拠

規範は本文の「## 仕様」節にあり、frontmatter の外の行に含まれる。規範を変えたら下流が再確認待ちに
挙がるべきである。
`name`・`description`・`status`・relation・OKF のキーは、規範の中身ではなく、item の見出しや状態や
つながりなので、数えない。対の JSON の因子の表はテストケースへ展開する中身そのものなので、
規範と同じく数える。

JSON のキーの順と空白は意味を持たないので数えない。配列の順は数える。`cfd` の `path` のように、評価の順に
並べた配列が順に意味を持つためである。読めない JSON は比べる相手が決まらないので、更新漏れが無いと
報告しない。base と比べない対の JSON は読まなくても見逃しにならない。JSON として読めない
ファイルは、対の JSON の検査が場所を問わず違反にするためである。

更新漏れは本文を変えるその変更の中で起きる。PR の差分を見れば、変更した item ごとに本文と
`generated.at` が一緒に変わったかを判定でき、時刻の精度に左右されない。merge-base と比べれば、基準の
側だけで起きた変更を、比べる相手の差に含めない。新しく足した item は起票時に `generated` が付き、削除した
item は残らないので、比べる相手が無い。改名は `generated` を更新しない変更なので、旧パスの内容と旧パスの
対の JSON と比べて、中身の差だけを見る。起こしたばかりでコミットしていない JSON も、手元の実行で検査に
掛かる。

基準のリビジョンが無ければ、比べる 2 点が決まらない。暗黙に決めると、実行する場所や時点で比べる相手が
変わる。検査しなかったことを結果に残せば、更新漏れが無かったのか、検査しなかったのかを読み分けられる。

## 棄却した代替案

### 基準のリビジョンの先端と比べる

基準の側だけで起きた変更を、更新漏れとして誤って挙げる。

### 改名は消して加えたと数え、未追跡の JSON は見ない

slug を直すだけの変更で `generated` の更新を求めることになり、Markdown の改名の扱いと食い違う。また、
起こしたばかりでコミットしていない JSON が、手元の実行で検査に掛からない。

### すべての対の JSON を毎回読む

base との差分を判定する検査に、すべての対の JSON を読めるかの検査が重なる。読めるかは対の JSON の
検査が確かめている。

### `generated`・`verified`・`status` のほかの frontmatter をすべて本文に数える

規則は単純になるが、relation を 1 本加えただけでも `generated` の更新が要るようになる。

### 全履歴で、本文を変えたコミットの時刻と `generated.at` を比べる

規約どおりに書いた item でも、`generated.at` はコミットの author date より数分古くなる。本文を書いた時刻に
`generated` を付け、その後にコミットするためである。機械的な一括書き換えのコミットも履歴に並び、
更新漏れを見分けられない。

### 許容幅を付けて時刻を比べる

書いてからコミットするまでの時間には上限が無く、幅をいくつにしても規約どおりの item が外れるか、
更新漏れを見逃す。一括書き換えのコミットは幅では除けない。
