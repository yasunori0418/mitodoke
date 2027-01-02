---
id: "TC-daeece9d-4ce6-4037-967a-049838f6f82c"
type: test_condition
name: "見直しの候補は fresh の result.info に下流の ID の順で並び、item にも exit code にも check の結果にも出ない"
description: "見直しの候補は fresh の result.info に下流の ID の順で並び、item にも exit code にも check の結果にも出ない"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-d540e9a3-d52e-48b4-905b-fd6fe7311d8d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
---
# 見直しの候補は fresh の result.info に下流の ID の順で並び、item にも exit code にも check の結果にも出ない

## 検証のテーマ

見直しの候補が、`fresh` の `result.info` のキー `review_candidates` に決まった形で並び、item にも exit code にも `check` の結果にも
影響しないことを確かめる。出力の形は
[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](../../requirements/review-candidates-listed-by-fresh.md)
が、item にしないことは [check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) が定める。

拾う失敗の向きは
[見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる](../../risks/review-candidate-missed-or-mixed-with-stale.md)
の次の 2 つである。

- 6 つめ: 候補を item にするか、候補の有無で `fresh` の exit code を変えるか、`check` の結果に出す
- 7 つめ: 候補の出力の形を誤る

据え置きの記録を候補に添えることは
[据え置きの記録は、上流の generated.at が記録と同じ時刻のときだけ候補に添えられ、候補は一覧に残る](keep-record-matched-by-upstream-instant.md)
が確かめる。

## テスト設計

技法は同値分割にする。出力は、候補の数、候補が持つ上流の形、見直しの義務の該当の有無、実行の仕方で変わり、どの class も入力として
有効である。

- 候補の数: 0 件では、`review_candidates` が空の配列になり、text 出力が見出し `## review_candidates` を出すことを確かめる。2 件以上では、
  下流の item の ID の順と、ファイル名の順が食い違うものを選ぶ
- 候補の新しい上流: 2 つ以上の上流では上流の ID の順を、同じ上流を 2 つの relation で指すものでは、組ごとに 1 要素になり relation の
  名前の順に並ぶことを確かめる。frontmatter に書いた順と食い違うものを選ぶ。`at` は、上流の `generated.at` が書かれたままの値になる
- 候補が一緒に持つ上流: 基準時刻より新しくない上流と、`refines` の新しい上流は、候補の `upstreams` に入らない。`refines` の新しい上流も
  持つ item は、再確認待ちと見直しの候補の両方に挙がる
- 見直しの義務の該当: 無ければ候補が何件あっても exit code 0 で、`failed` の item が無い。あれば exit code 1 で、item は該当だけになる
- 実行の仕方: `fresh` の `--json` と text は同じ候補を出す。`check` は、`result.info` にも text 出力にも候補を出さず、候補だけがある
  グラフでは指摘も出さない
- 設定ファイルの場所: `--config` で別のディレクトリの設定を指しても、`file` は設定ファイルのあるディレクトリからの相対パスになる
