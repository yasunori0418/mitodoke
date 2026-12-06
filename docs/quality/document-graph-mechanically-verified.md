---
id: "QA-6bf957d9-17d9-4660-92b7-ebd6eeb71a8c"
type: quality
name: "ドキュメントグラフのトレーサビリティは機械的に検証する"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
specification: |
  The traceability of the document graph — that every reference resolves to an item that
  exists, that identifiers are unique, and that the graph is acyclic — SHALL be verified
  mechanically rather than by manual inspection, and that verification SHALL run in CI
  rather than on request. A check that does not resolve the reference it inspects SHALL NOT
  be treated as satisfying this.
specification_ja: |
  ドキュメントグラフのトレーサビリティ（すべての参照が実在する item を指すこと・ID が一意で
  あること・グラフが非循環であること）は、人手の点検ではなく機械的に検証されなければならず、
  その検証は要求されたときではなく CI で実行されなければならない。参照先を解決しない確認を
  もってこれを満たしたとみなしてはならない。
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-06T18:53:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:11:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:55:34+09:00"
---
# ドキュメントグラフのトレーサビリティは機械的に検証する

## 仕様

文書間の参照が指す先を失う、というずれ方は「気づいた人が直す」運用では検出できない。存在
しない ID への参照・ID の重複・循環は、人が読んで気づく類の誤りではないため、機械検証に置く。
検証は、要求されたときではなく CI で実行する。

**参照先の実在を確かめる**ことを条件に含めるのが要点になる。ID を文字列として比べる
だけの確認（grep による比較など）は、存在しない ID を書いても検出できず、到達率だけが
実態より高く出る。

検証の**強度**（接続漏れを失敗とするか警告に留めるか）は本 item の規範に含めない。検証が満たす
べき条件と、検出した接続漏れをどの重さで扱うかは切り離して決められる。現在の設定は
[トレーサビリティ検証基盤（sara によるドキュメントグラフの機械検証）](../infrastructure/traceability-verification.md) が、そう決めた根拠は [sara check を strict モードで回す](../adr/sara-check-strict-mode.md) が持つ。

**スコープ境界**: 本 item が対象とするのは**ドキュメント間**のグラフ整合のみ。公開契約と
コードの対応関係（コードが定義する公開の面を機械的に抜き出し、文書と比べること）はドキュメント
グラフの視野外にある。

## 出典

根拠の決定は次の ADR が持つ。

- [文書を 1 ファイル 1 主張の item に分ける](../adr/documents-split-into-one-claim-items.md)
- [item の一覧は生成した index.md だけが持つ](../adr/item-lists-held-by-generated-index.md)
- [製品の全体像は別の概要文書に置かず solution が持つ](../adr/product-overview-held-by-solution.md)
- [model.yaml で組み込みモデルを全面置換し、汎用の型名を使う](../adr/model-yaml-full-replacement.md)
- [欠陥はグラフに置かず GitHub Issues で管理する](../adr/defects-in-github-issues.md)
- [組み込みの型を 12 型にし、すべて必須にする](../adr/twelve-builtin-types-all-required.md)
- [ADR も UUID で採番する](../adr/adr-numbered-by-uuid.md)
- [親を持たない型を solution・adr・ubiquitous_term に限る](../adr/roots-limited-to-solution-adr-term.md)
- [sara check を strict モードで回す](../adr/sara-check-strict-mode.md)
- [テスト計画と品質方針を別々の型で受ける](../adr/test-plan-and-quality-as-separate-types.md)
- [テスト計画と品質方針を別々の型で受け、どちらも solution を親にする](../adr/test-plan-and-quality-as-separate-types-under-solution.md)
- [risk の親に test_plan を含めない](../adr/risk-parent-excludes-test-plan.md)
- [infrastructure を技術基盤として再定義し root から外す](../adr/infrastructure-redefined-non-root.md)
- [infrastructure 型を改名しない](../adr/infrastructure-name-kept.md)
- [design の satisfies 対象に test_plan を含める](../adr/design-satisfies-test-plan.md)
- [ADR の justifies 対象を specification を持つ全型に広げる](../adr/adr-justifies-quality-and-test-plan.md)
- [欠陥とフィードバックから学んだことを上流の item へ追補する](../adr/defect-and-feedback-backfill-upstream.md)
- [item にできない外部の出典は relation にせず、OKF の sources に URL で書く](../adr/external-sources-in-okf-sources.md)
- [status を OKF の 3 値にし、いまも有効かだけを表す](../adr/status-three-okf-values.md)
- [adr の status_note を持たない](../adr/adr-status-note-removed.md)
- [ADR の改訂は丸ごとの置き換えで表す](../adr/adr-revised-by-whole-replacement.md)
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、テスト設計の対の JSON を含めて列挙を閉じる](../adr/default-strength-with-closed-lists-including-test-design-pair.md)
- [フル ID を frontmatter の id と relation だけに書き、散文では item にリンクで触れる](../adr/ids-written-only-in-frontmatter.md)
- [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](../adr/ids-written-only-in-frontmatter-links-in-body.md)

model.yaml の型定義・`strict_mode` の設定・採番コマンドは
[トレーサビリティ検証基盤（sara によるドキュメントグラフの機械検証）](../infrastructure/traceability-verification.md) が持つ。

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/quality/document-graph-mechanically-verified.md) を写し、製品の形態に依らない文面に
直したもの。layat での運用の経緯は、原本の出典が持つ。
