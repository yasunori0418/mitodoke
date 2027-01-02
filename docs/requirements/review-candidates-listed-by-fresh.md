---
id: "REQ-80056465-11e5-4d3c-8b1c-03c6a45d24dd"
type: requirement
name: "fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する"
description: "mitodoke fresh は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation で上流が新しくなった下流を、見直しの候補として result.info に列挙し、item にも exit code にも影響させない。"
section: inspection
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:21:18+09:00"
---
# fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する

## 仕様

`mitodoke fresh` は、`refines` のほかの伝播する relation で上流が新しくなった下流の item を、見直しの候補として列挙する。

### 判定

- 辿る relation は、組み込みの `derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` の 6 つと、設定で伝播を宣言した独自の relation とする
- 上流の item の `generated.at` が下流の item の基準時刻より新しい辺があれば、その下流の item を見直しの候補とする
- `justifies` と、peer の relation（`depends_on`・`supersedes`・`references`）は辿らない
- 基準時刻、下流と上流の向き、直接の辺だけを比べること、`deprecated` の item を外すこと、時刻として比べることは、再確認待ちの判定と同じにする
- 候補は、実行のたびに frontmatter の時刻から導く。候補の一覧をファイルに書き出さない

独自の relation の宣言は
[独自の relation は、見直しの候補を伝えるかを設定で宣言する](staleness-propagation-declared-for-custom-relations.md) が、
再確認待ちの判定は
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](staleness-judgement.md)
が定める。

### 扱い

- 見直しの候補は列挙するだけにする。候補であることを理由に `verify` の対象にせず、確認済みの扱いも変えない
- item にせず、見直しの義務の契約にも加えない
- 候補が何件あっても、`fresh` の exit code は変えない
- `check` の結果には出さない

### 出力

- 候補は、`result.info` のキー `review_candidates` に、下流の item の ID の順の配列で置く。要素は次のキーを持つ
  - `id`: 下流の item の ID
  - `file`: 下流の item の文書のファイルの、設定ファイルのあるディレクトリからの相対パス
  - `upstreams`: この判定で辿る relation の上流のうち、基準時刻より新しいものの配列。`refines` の上流は入れない
- `upstreams` は、再確認待ちの item に添える `upstreams` と同じ形にする。上流と relation の組ごとに 1 要素を置き、上流の ID の順、同じ上流の中は relation の名前の順に並べる。要素は次のキーを持つ
  - `id`: 上流の item の ID
  - `relation`: たどった relation の名前
  - `at`: 上流の `generated.at`
  - `kept`: その上流に当たる据え置きの記録があるときだけ置く。記録した者の `by`、記録した時刻の `at`、理由の文の `reason` を持つ
- 同じ上流を 2 つの relation で指すときは、2 つの要素のどちらにも、同じ記録の `kept` を置く
- 当たる記録があっても、候補は一覧に残す
- text 出力は、同じ内容を見出し `## review_candidates` の節に出す
- 候補が 0 件のときは、`review_candidates` を空の配列で出し、text 出力は見出しを出す

据え置きの記録の形と、記録が候補に当たる条件は
[据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ](keep-record-file-format.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](../adr/review-candidates-only-listed-for-other-propagating-relations.md)
- [見直しの候補の判定は、設定で宣言した独自の relation も辿る](../adr/declared-custom-relations-propagate-review-candidates.md)
- [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](../adr/reference-time-from-generated-at-and-later-verified.md)
- [上流の新旧は、有効な item どうしの直接の辺だけで比べる](../adr/upstream-compared-only-on-direct-edges-between-active-items.md)
- [見直しの候補は fresh の result.info に並べ、item にも契約にもしない](../adr/review-candidates-placed-in-fresh-result-info-not-as-items.md)
- [据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](../adr/keep-records-hold-only-judgements-with-candidates-derived-each-run.md)
- [fresh は、当たる据え置きの記録を見直しの候補の上流に添え、候補を一覧に残す](../adr/fresh-attaches-matching-keep-record-to-review-candidates.md)
