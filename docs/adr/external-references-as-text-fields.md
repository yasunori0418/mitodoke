---
id: "ADR-9f2ef734-a9a7-4b93-92a7-e8ed1c7cf8fe"
type: adr
name: "item にできない外部参照は text フィールドへ逃がす"
section: frontmatter-fields
status: deprecated
sources:
  - id: "issue-203"
    resource: "https://github.com/yasunori0418/layat/issues/203"
    title: "#203"
origin: "epic #203 の grilling セッション（2026-07-31・2026-08-01）で確定。ADR-0048 §2 を書き直した"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:27:06+09:00"
---
# item にできない外部参照は text フィールドへ逃がす

> **廃止（2026-11-29）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - item にできない外部参照を relation でなくフィールドに書く（Issue は `issues` ではなく `sources` に書く） → [item にできない外部の出典は relation にせず、OKF の sources に URL で書く](external-sources-in-okf-sources.md)
> - 起点を `origin` に置く → [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md)
> - 本文の行とフィールドの対応を置く場所 → 後継なし（完了した一回限りの移行の対応表）

- ステータス: deprecated
- 日付: 2026-11-01
- 関連: GitHub Issue #203, `docs/adr/README.md`
- 起点: epic #203 の grilling セッション（2026-07-31・2026-08-01）で確定。ADR-0048 §2 を書き直した

## 背景

ADR は GitHub の Issue や、決定の起点になったセッションを参照する。これらは sara の item ではないので、
relation では表せない。relation の参照先は実在する item でなければならず、実在しない ID は破損した
参照として検出される。

## 決定

item にできない外部参照は text のフィールドに書く。ADR では、Issue 番号を `issues`（text のリスト）に、
起点を `origin`（text）に置く。どの本文の行をどのフィールドへ写すかは `docs/adr/README.md` に置く。

## 根拠

外部参照を relation から外せば、破損した参照の確認が item どうしの参照だけを見るようになり、誤検出が
起きない。text として frontmatter に残すので、Issue 番号で ADR を探す手段も失われない。

## 棄却した代替案

### Issue を item として取り込む

Issue の内容は GitHub にあり、取り込むと二重に管理することになる。

### 外部参照を本文だけに書く

frontmatter に無いと、機械的に一覧を取れない。
