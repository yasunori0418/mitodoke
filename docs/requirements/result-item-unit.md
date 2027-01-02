---
id: "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
type: requirement
name: "check・gap・fresh の item は契約と文書の組を単位とする"
description: "check・gap・fresh の結果エンベロープは、1 つの文書が 1 つの契約に反したことを item 1 つで表し、成り立った組は item にしない。"
section: json-output
status: stable
derives_from:
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:03:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:49:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:17+09:00"
---
# check・gap・fresh の item は契約と文書の組を単位とする

## 仕様

`check`・`gap`・`fresh` は、検査の結果を、契約と文書の組を単位とする item で表す。1 つの文書が
1 つの契約に反したこと（`gap` と `fresh` では、1 つの文書が 1 つの節に該当したこと）が、item
1 つになる。item の `kind` は契約の名前、`key` は文書の ID である。

- 読み飛ばされたファイルのような、文書の ID を持たない item の `key` と `label` は、設定ファイルのある
  ディレクトリからの相対パスにする
- 文書を表す item の `label` は、文書の `name` にする
- 文書を表す item には、どのサブコマンドでも、文書のファイルの、設定ファイルのあるディレクトリからの
  相対パスを添える
- 有効な risk を持たない品質特性を表す item の `key` と `label` は、文書の ID を持たない item の規則によらず、
  品質特性の値（モデルの enum の値）にする
- テスト資産を表す item の `key` と `label` は、文書の ID を持たない item の規則によらず、資産識別子にする
- `gap` と `fresh` の文書を表す item は、節ごとに、文書の ID の順に並べる。`fresh` の節は、見直しの義務の要件の列挙の順に並べる
- 再確認待ちの item は、添える上流を item の `info` のキー `upstreams` に持つ
- `check` の item は、契約の順に並べる。順は、読み飛ばし、構造の契約の「`sara check`」の項目の契約、構造の契約のほかの
  項目（要件の列挙の順）、つながりの欠け（`gap` の節の順）、見直しの義務（要件の列挙の順）とする。同じ契約の中は `key` の順に並べ、有効な risk を
  持たない品質特性だけは、`gap` と同じくモデルの enum の順に並べる
- item は、`subject.name` が `documents` の、`results[]` のただ 1 つの要素に置く。`check`・`gap`・
  `fresh` は読むだけのサブコマンドなので、`dryRun` を `true` にし、`changes[]` を出さない

`check` は、文書 1 つに結びにくい指摘を、次の対象の item にする。

- 壊れた参照と不正な relation は、relation を張る側の文書
- 冗長な relation（上流への同じ辺を両側の文書に書いたもの）は、逆向きの名前（`is_covered_by` など）で書いた側の文書
- 循環は、循環に入る文書ごと
- ID の重複は、同じ ID を持つファイルごと。文書を表す item にせず、ファイルを表す item にする
- 必須のフィールドの空の値の指摘で文書を 1 つに絞れないときは、sara-core が返したパスのファイル
- `supersedes` の先が `deprecated` でない違反は、`supersedes` を張る側の ADR
- テスト設計の対の JSON の違反は、同じ slug の test_condition があれば `technique` の有無に依らずその文書、無ければ JSON の
  ファイル
- test_case の無いテスト資産と、テスト資産の重複は、その資産
- 資産の無い `resource` は、その test_case の文書。指摘の文が資産識別子を名指す
- 同じ資産を指す 2 本以上の test_case は、それぞれの test_case の文書。指摘の文が、資産識別子とほかの test_case を名指す
- 一覧に無い資産の除外と、test_case を持つ資産の除外は、設定ファイル。指摘の文が資産識別子を名指す
- ID が重複した文書の違反は、どの契約でも、そのファイル

ファイルを表す item は、文書の ID を持たない item の規則に従う。

その実行で指摘に働く強さは、その指摘がその実行の exit code を 0 でなくするかどうかで決まる。0 でなく
するなら失敗、しないなら報告である。

- 失敗の指摘を持つ組は、`status` が `failed` の item で表す
- 報告の指摘だけを持つ組も item にし、`status` が `success` で、指摘を `warnings` に持つ item で表す
- 成り立った組は item にしない
- 単体の `gap` と `fresh` では、節に該当した組はすべて失敗で、該当した組があれば exit code 1 で終わる
- `check` は強さの設定に従う。報告の指摘だけなら exit code 0 で終わり、`status` は `success` になる
- `gap` の情報の節（`risk_exempt` を持つ要件の一覧、`human_judgement` を持つテスト条件の一覧と、
  `infrastructure_exempt` を持つ `quality` の一覧）と到達率は、item にせず、`result.info` に置く。一覧の
  行が持つ文書のファイルのパスも、設定ファイルのあるディレクトリからの相対パスにする。`check` は、これらの一覧と
  到達率を、`result.info` にも text 出力にも出さない
- `fresh` の見直しの候補は、item にせず、`result.info` のキー `review_candidates` に置く。候補が何件あっても `fresh` の
  exit code は変わらない。`check` は、見直しの候補を `result.info` にも text 出力にも出さない。要素の形は
  [fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](review-candidates-listed-by-fresh.md)
  が定める
- `check` が欠けたグラフで働かせなかった契約の名前は、item にせず、結果の情報に 1 つのキーで記録する。値は契約名の列で、
  item の並びと同じ順にする。並べる契約が無い実行では、キーを出さない。text 出力は、同じ結果から 1 行を出す
- 基準のリビジョンを渡さない `check` と `fresh` で、generated の更新漏れを検査しなかったことは、item に
  せず、`result.info` のキー 1 つで記録する。text 出力は、同じ結果から 1 行を出す
- 基準のリビジョンを渡さない実行で働かせない更新漏れの契約は、グラフが欠けていても、働かせなかった契約の名前に並べない。
  基準のリビジョンを渡した `check` が欠けたグラフで更新漏れを検査しなかったときは、働かせなかった契約の名前に並べ、更新漏れを
  検査しなかったことのキーは出さない

指摘に付けるコードは
[契約の違反と報告は E_MITODOKE_ と W_MITODOKE_ のコードで表す](error-and-warning-codes.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [check・gap・fresh の item を契約 × 文書の単位にする](../adr/result-items-per-contract-and-document.md)
- [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](../adr/finding-strength-decided-by-nonzero-exit-code.md)
- [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](../adr/findings-as-failed-items-or-success-item-warnings-by-strength.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
- [見直しの候補は fresh の result.info に並べ、item にも契約にもしない](../adr/review-candidates-placed-in-fresh-result-info-not-as-items.md)
- [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](../adr/envelope-changes-dry-run-label-and-path-keys.md)
- [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](../adr/update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
- [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](../adr/gap-and-fresh-items-ordered-by-id.md)
- [check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる](../adr/check-items-ordered-by-contract-with-review-obligations-last.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
- [check は、sara の指摘を、relation を張る側の文書、循環に入る文書ごと、ID が重複したファイルごとの item にする](../adr/sara-findings-placed-on-declaring-document-cycle-members-and-files.md)
- [ID が重複した文書の違反は、どの契約でもファイルを表す item にする](../adr/violations-of-documents-with-duplicate-ids-keyed-by-file-path.md)
- [対の JSON の違反は、同じ slug の test_condition があればその文書の item に、無ければ JSON のファイルの item にする](../adr/paired-json-violations-placed-on-same-slug-test-condition.md)
- [check は、gap の情報の一覧と到達率を結果に出さない](../adr/check-leaves-out-gap-info-sections-and-reach.md)
- [文書を表す item には、どのサブコマンドでも、設定ファイルのあるディレクトリからの文書のパスを添える](../adr/document-items-carry-config-relative-file-path.md)
- [有効な risk を持たない品質特性を表す item は、key と label を品質特性の値にする](../adr/quality-characteristic-items-keyed-by-enum-value.md)
- [1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする](../adr/one-to-one-violations-placed-on-asset-document-or-config-file.md)
