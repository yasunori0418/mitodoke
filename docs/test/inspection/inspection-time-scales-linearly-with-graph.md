---
id: "TC-8aa386b1-50a6-4278-bda5-82f3f5c9d8c8"
type: test_condition
name: "check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる"
description: "check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる"
status: stable
mitigates:
  - "RISK-b1f3ca41-8969-4f20-94b7-dcbe4a4b2dec"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:22:43+09:00"
---

# check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる

## 検証のテーマ

`check` と `fresh` が、git と設定のコマンドを文書の数に依らない回数だけ呼ぶことを確かめる。あわせて、検査の
時間が item の数にほぼ比例して伸びることを見る。[CI 連携は CLI と workflow の例で提供する](../../requirements/ci-integration-form.md) は pull request ごとに `check` と `fresh` を
実行する形を示すので、検査の時間はそのまま CI の待ち時間になる。

拾う失敗の向きは、[git と設定のコマンドを文書ごとに呼ぶか、辺の突き合わせが item の数の 2 乗で伸び、大きなグラフで CI の検査が使えなくなる](../../risks/inspection-time-grows-faster-than-graph.md) の 2 つである。git や設定のコマンドを文書ごとに呼ぶ向きと、辺の突き合わせが
item の数の 2 乗で伸びる向きで、後者でこの risk は採点されている。[ドキュメントグラフの読み込みを 1 つの結果にまとめる](../../design/unified-graph-loading.md) の 1 回の読み込みの結果が
辺を引ける形を持たないと、後者の向きになる。

機械の合否は、テスト用に差し替えたコマンドが呼ばれた回数で決める。item の数を変えた fixture の組で回数が
変わらなければ合格とする。時間は記録に留め、合否に使わない。時間の比は CI の機械のばらつきで揺れるためで
ある。時間のしきい値を定める要件が無く、境界値を要件から埋められないので、テスト設計を持たない。
