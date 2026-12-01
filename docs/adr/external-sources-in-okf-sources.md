---
id: "ADR-0e842f2c-9acc-4b37-968d-d8bee1878dc7"
type: adr
name: "item にできない外部の出典は relation にせず、OKF の sources に URL で書く"
description: "Issue など item にできない外部の出典は relation で表さず、frontmatter の sources に id・resource（URL）・title の組で書く。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。ADR の issues を sources に移す ADR と、item にできない外部参照は text フィールドへ逃がす ADR を書き直した"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-6d21ed34-a320-44ff-a8e4-ff57a6e76dff"
  - "ADR-9f2ef734-a9a7-4b93-92a7-e8ed1c7cf8fe"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:09:54+09:00"
---
# item にできない外部の出典は relation にせず、OKF の sources に URL で書く

- ステータス: stable
- 日付: 2026-11-29
- 関連: [ADR の issues を sources に移す](adr-issues-to-sources.md), [item にできない外部参照は text フィールドへ逃がす](external-references-as-text-fields.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。ADR の issues を sources に移す ADR と、item にできない外部参照は text フィールドへ逃がす ADR を書き直した

## 背景

ADR などの item は、決定の起点になった Issue のように、item にできない外部の出典を参照する。
relation の参照先は実在する item でなければならず、実在しない ID は破損した参照として検出される。

OKF には、item の出典を `id` / `resource` / `title` の組のリストで持つ `sources` キーがある。

## 決定

item にできない外部の出典は relation で表さず、frontmatter の `sources` に書く。

- `resource` には出典の URL を書く
- `id` は 1 本の item の中で一意にする
- `title` には、URL を開かなくても出典の見当がつく文字列を書く

書き方の細目は [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) の「出典（sources）」節が持つ。

## 根拠

外部の出典を relation から外せば、破損した参照の確認が item どうしの参照だけを見るようになり、
誤検出が起きない。

URL なら、リポジトリの外から読んでも指す先が一意に決まる。`#N` のような番号は、どのリポジトリの
ものかを知る人にしか読めず、別のリポジトリへ移すと指す先が変わる。

`id` があれば、本文から特定の出典を名指しできる。`title` があれば、URL を開かなくても出典の中身の
見当がつく。frontmatter に置くので、出典の一覧を機械的に取れる。

## 棄却した代替案

### Issue を item として取り込む

Issue の内容はトラッカーにあり、取り込むと二重に管理することになる。

### 外部の出典を本文だけに書く

frontmatter に無いと、機械的に一覧を取れない。

### Issue の番号を独自のリストのキーに書く

番号は、どのリポジトリのものかを知る人にしか読めない。`sources` と併記すると、同じ出典を 2 つの
キーに書くことになり、片方だけを直す食い違いが起きる。

### URL の無い起点も `sources` に入れる

議論のセッションのように URL の無い起点を入れると、`resource` が空の要素ができる。起点は `origin` の
散文に置く。
