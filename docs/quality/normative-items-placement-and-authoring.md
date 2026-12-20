---
id: "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
type: quality
name: "規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:05:21+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:10:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:55:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:24:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:02+09:00"
---
# 規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ

## 仕様

規範を手書きの文書と item の両方に書くと二重管理になり、改訂で片方だけが古くなる。規範の所在を
1 ファイル 1 item のグラフ側に一本化し、型ごとの item の一覧はグラフから生成した index.md が持つ。製品の全体像の散文は
`solution` が持ち、手書きの文書は item から導けない説明だけを持つ。この分担は文書の分量ではなく
**どちらを正とするか**の宣言であり、手書きの文書へ仕様や item の一覧を書き足すことは規範の複製にあたる。

**配置と採番を規約で固定する**のが要点になる。型を取り違えた item は形が正しい限り機械検証を
検出されずに通るため（[ドキュメントグラフのトレーサビリティは機械的に検証する](document-graph-mechanically-verified.md) の検証は参照の解決・一意性・非循環しか見ない）、正しい型へ置く
ことはレビューで守られる判断になる。採番を手で行わないのは、並列で作業するレーンが同じ番号を
採ることを構造的に避けるため。
各 item は、その規範が何を縛るかに応じてプロジェクトの型判別規約に従った型の下へ置き、その識別子は手で振らずにプロジェクトの採番コマンドから採る。

規範を item のどこに書くかは [規範は item の本文の仕様節に書き、文面の形は定めない](norms-written-in-body-specification-section.md) が持つ。

型の判別基準の具体と採番コマンドの実装は本 item の規範に含めない。判別は
[規範の型は、それが誰を縛るかで決める](norm-type-by-who-it-binds.md) が、採番の仕組みは [トレーサビリティ検証基盤（sara によるドキュメントグラフの機械検証）](../infrastructure/traceability-verification.md) が持つ。

### 棄却した提案と作らないと決めた機能

`use_case`・`requirement`・`design` で棄却した提案は、提案の形の題で `status` を `deprecated` にして
残す。本文の先頭に棄却した旨を書き、規範を持つ型では「## 仕様」節も提案の形で書く。
作らないと決めた機能はその `use_case` を `deprecated` にし、作らない理由を散文で補う。`name` が提案を
表し、`status` が棄却を表すので、棄却 ADR と同じ読み方になる。

肯定の規範が中心で否定が付随するだけの item は対象にしない。題に否定が入っているなら、決定の形に
改めるだけにする。この範囲にした理由は
[棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す](../adr/rejected-proposals-kept-deprecated-in-proposal-form.md) が持つ。

## 出典

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/quality/normative-items-placement-and-authoring.md) を写し、製品の形態に依らない文面に
直したもの。layat での運用の経緯は、原本の出典が持つ。
