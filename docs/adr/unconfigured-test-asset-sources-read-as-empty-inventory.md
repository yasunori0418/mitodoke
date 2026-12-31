---
id: "ADR-968f6659-83bf-49f4-bcf1-1b1c855c2d45"
type: adr
name: "テスト資産の出どころの設定が無いときは、0 件の一覧として 2 つの契約を働かせる"
description: "テスト資産を列挙するコマンドも一覧のファイルも設定に無いときは特別に扱わず、0 件の一覧として、test_case とテスト資産の 1:1 とテスト資産の重複の契約をほかと同じに働かせる。"
section: commands
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-701e68e1-f08e-4a6a-ade1-eccf26751f8e"
  - "ADR-ec85f440-0a5f-49fe-9230-7b012d67bd57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:08+09:00"
---
# テスト資産の出どころの設定が無いときは、0 件の一覧として 2 つの契約を働かせる

- ステータス: stable
- 日付: 2026-12-28
- 関連: [テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く](test-asset-commands-files-and-exclusions-as-three-keys.md), [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

`test_asset_commands` と `test_asset_files` のキーは、どちらも省ける。出どころを 1 つも設定していない製品で、`check` の
「test_case とテスト資産の 1:1」と「テスト資産の重複」の契約をどう扱うかは決まっていなかった。

## 決定

出どころを 1 つも設定していないときは、特別に扱わない。一覧は 0 件で、2 つの契約はほかと同じに働く。有効な test_case があれば、
資産の無い `resource` の違反になる。

## 根拠

出どころを設定したが列挙の結果が 0 件だったときと、同じ結果になる。出どころを書き忘れた製品は、test_case を起こした時点で違反に
なるので、書き忘れに気づける。

test_case も資産も無い導入の直後の製品は、違反なしで終わる。使わない出どころを書かなくてよい。

## 棄却した代替案

### 2 つの契約を働かせず、働かせなかった契約の名前に並べる

出どころを書き忘れた製品で、1:1 を検査しないまま exit code 0 になる。欠けたグラフで働かせなかった契約を記録する欄の意味も
広がる。

### 不正な設定として拒む

test_case を持たない導入の直後の製品も、出どころを書くことになる。
