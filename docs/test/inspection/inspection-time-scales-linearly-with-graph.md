---
id: "TC-8aa386b1-50a6-4278-bda5-82f3f5c9d8c8"
type: test_condition
name: "check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる"
description: "check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる"
technique: equivalence_partitioning
human_judgement: "item の数の 2 乗で伸びる向きは機械の合否にせず、fixture に加える item を 10 件と 1000 件にした実行で記録した時間を人が見て判断する。"
status: stable
mitigates:
  - "RISK-b1f3ca41-8969-4f20-94b7-dcbe4a4b2dec"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:10+09:00"
---

# check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる

## 検証のテーマ

`check` と `fresh` が、git と設定のコマンドを文書の数に依らない回数だけ呼ぶことを確かめる。あわせて、検査の
時間が item の数にほぼ比例して伸びることを見る。[CI 連携は CLI と workflow の例で提供する](../../requirements/ci-integration-form.md) は pull request ごとに `check` と `fresh` を
実行する形を示すので、検査の時間はそのまま CI の待ち時間になる。

拾う失敗の向きは、[git と設定のコマンドを文書ごとに呼ぶか、辺の突き合わせが item の数の 2 乗で伸び、大きなグラフで CI の検査が使えなくなる](../../risks/inspection-time-grows-faster-than-graph.md) の 2 つである。git や設定のコマンドを文書ごとに呼ぶ向きと、辺の突き合わせが
item の数の 2 乗で伸びる向きで、後者でこの risk は採点されている。[ドキュメントグラフの読み込みを 1 つの結果にまとめる](../../design/unified-graph-loading.md) の 1 回の読み込みの結果が
辺を引ける形を持たないと、後者の向きになる。

機械の合否は、テスト用に差し替えたコマンドが呼ばれた回数で決める。[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従い、受け入れテストで git と設定のコマンドを回数を数えるテスト用のコマンドに差し替え、fixture に加える item を
10 件と 1000 件にした 2 つの実行で `check`・`check --base`・`fresh --base` のそれぞれがコマンドを呼ぶ回数が等しければ合格とする。
`--base` を渡す実行では、加える item を基準のコミットに含め、作業ツリーで本文を変える。加える item には、
対の JSON も変えた test_condition と、作業ツリーで改名した item も、加える数に比例して含める。基準の側に無い item は更新漏れの対象に
ならず、文書ごとに git を呼ぶ誤りが回数に表れないためである。時間は記録に留め、合否に
使わない。時間の比は CI の機械のばらつきで揺れるためである。2 乗で伸びる向きは、記録した時間を人が見て確かめる。

設定の `test_asset_commands` に書いた列挙のコマンドでは、どちらの実行でも、`check` がコマンド 1 つにつき 1 回だけ呼ぶことも合格の
条件にする。

## テスト設計

技法は `equivalence_partitioning` にした。合否は「サブコマンドと経路」の同値クラスごとに、2 つの実行で呼ぶ
回数を比べる 1 つの比較で決まるからである。加える item の 10 件と 1000 件の組は 1 つの test_case の中の比較なので、因子にしない。
時間のしきい値を置かないので、境界値分析は当たらない。時間を見るのは `human_judgement` の側で、因子に入れない。
