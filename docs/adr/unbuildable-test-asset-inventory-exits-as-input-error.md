---
id: "ADR-7829cc77-2eb9-484d-b3ef-e05af78ffd37"
type: adr
name: "テスト資産の一覧を作れないときは、check と matrix が exit 2 で終える"
description: "一覧を出すコマンドの失敗、一覧のファイルが無いこと、形の崩れた行、同じ資産識別子の行の間の種別の食い違いで一覧を作れないときは、check と matrix のどちらも exit 2 で終える。"
section: commands
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T08:06:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:30+09:00"
---
# テスト資産の一覧を作れないときは、check と matrix が exit 2 で終える

> **廃止（2026-12-28）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 一覧を作れないときは、`check` と `matrix` のどちらも exit code 2 で終える → 一覧を読む実行に限る決定に変えて [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)
> - 一覧を作れない 5 つの場合 → 読めない一覧のファイルと UTF-8 でない中身を加えて [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)
> - 長さ 0 の行だけを読み飛ばし、コメント行の書式を設けない → [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)
> - 種別の食い違いは、出どころに依らず一覧を作れない場合に当たり、重複の判定より先に働く → [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](test-assets-listed-by-configured-sources.md), [exit code の 0・1・2 の意味と 1 を返す場合を、すべてのサブコマンドに共通の 1 つの規則にする](exit-codes-shared-by-all-subcommands.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

テスト資産の一覧は、設定に書いた列挙のコマンドの出力とコミットした一覧のファイルから作る。各行は
`<資産識別子>\t<種別>\t<テスト名>` の形である。一覧は `check` が test_case との 1:1 とテスト資産の重複を
判定する前提で、`matrix` が対応表を作る入力でもある。

一覧を作れないとき（一覧を出すコマンドの失敗、一覧のファイルが無い、形の崩れた行）の扱いは決めていなかった。
1 つの出どころの中で同じ資産識別子が複数の行に出ることは受け付けるので、その行の間で種別が食い違うときの
扱いも要る。

## 決定

テスト資産の一覧を作れないときは、`check` と `matrix` のどちらも exit code 2 で終える。一覧を作れない
ときは次のとおりである。

- 一覧を出すコマンドが失敗した
- 一覧のファイルが無い
- 列の数が 3 でない行がある
- 資産識別子か種別が空の行がある
- 同じ資産識別子の行の間で、種別が食い違う

長さ 0 の行だけは読み飛ばす。コメント行の書式は設けず、`#` で始まる行もほかの行と同じ規則で読む。

種別の食い違いは、その行が同じ出どころにあっても別の出どころにあっても一覧を作れない場合に当たり、重複の
判定より先に働く。出どころをまたいで種別も食い違う資産識別子は、重複として報告せず、exit code 2 で終える。

## 根拠

一覧は test_case との 1:1 を判定する前提である。作れないまま `check` を続けると、1:1 の違反を出せないのに
「違反なし」に見える結果になる。
[モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md)
と同じく、誤った前提で続けると、結果が適用先に合っているかを、結果を読む側が見分けられない。

5 つの場合は、どれも同じ理由で 2 にする。どれか 1 つだけを 1 に戻すと、同じ理由で 2 にした残りと理由が
食い違う。

列の数が 3 でない行を字義どおりに読むと、空行も形の崩れた行になる。そのため、長さ 0 の行だけを読み飛ばす。

## 棄却した代替案

### 形の崩れた行を、`check` では構造の契約の違反（1）にする

一覧は test_case との 1:1 の判定の前提で、前提を読めないまま判定を続けることになる。

### 一覧を作れないときも、`check` は 1 で報告し、ほかの検査を続ける

1:1 とテスト資産の重複の 2 つの項目を判定しないまま、ほかの項目の結果だけが出る。
