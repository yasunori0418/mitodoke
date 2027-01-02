---
id: "TC-f869882c-08d9-49f9-a842-8b2161bf6d81"
type: test_condition
name: "基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない"
description: "基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない"
technique: decision_table
status: stable
mitigates:
  - "RISK-9ed4873c-9822-4f24-bcee-279cc363b2cf"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:40:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:22+09:00"
---
# 基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない

## 検証のテーマ

[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
と
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
のとおり、基準のリビジョンを渡さない `check` と `fresh` が、generated の更新漏れを検査せず、検査しなかった
ことを結果に記録することを確かめる。

拾う失敗の向きは、
[generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る](../../risks/generated-update-omission-misjudged.md)
の 5 つめの、検査しなかったことを `check` と `fresh` の結果に記録しない向きと、12 個めの、欠けたグラフで基準のリビジョンを渡した
`check` が、解決できないか merge-base の無いリビジョンを見逃すか、検査しなかったことを記録しない向きである。

記録の形は、
[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md)
が item にせず `result.info` のキー 1 つで表すと定め、
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md)
がキーを `generated_update_check_skipped`（真偽値）と決めている。基準のリビジョンを渡した実行では、
このキーを出さない。この test_condition は、基準のリビジョンを渡さない `check` と `fresh` の `result.info` で、
このキーの値が `true` であることを確かめる。あわせて、基準のリビジョンを渡した `check` と `fresh` の
`result.info` にこのキーが無いことを確かめ、常にキーを出す誤りを拾う。2 回書いた `--base` を引数の誤りとして
拒むことも確かめる。

## テスト設計

技法はデシジョンテーブルにする。どちらのキーに記録するかと、結果を出さずに終わるかが、`--base` を 2 回書いたか、基準のリビジョンを渡したか、比べられるリビジョンか、グラフが欠けているか、
どちらのサブコマンドかの組で決まるからである。条件と規則は、前記の 3 つの要件から取った。`contracts_not_run` は、欠けたグラフで
働かせなかった契約の名前を並べる `result.info` のキーである。

- `fresh` は欠けたグラフで処理を始めないので、基準のリビジョンに依らず exit code 2 で終わる
- グラフが欠けている規則では、読み飛ばしたファイルがあるグラフと、検証の前段の違反があるグラフをそれぞれ選ぶ
- 欠けたグラフで基準のリビジョンを渡さない規則では、`contracts_not_run` に再確認待ちの契約が並び、更新漏れの契約が並ばない
  ことを見る
- `--base` を 2 回書いた規則では、`check` と `fresh` のそれぞれで、同じリビジョンを 2 回書いた実行と、違うリビジョンを書いた実行を
  選び、後の値で続けないことを見る
- 解決でき merge-base があることが N の規則では、解決できないリビジョンと、解決できても `HEAD` との merge-base が無いリビジョンを
  それぞれ選び、`check` は揃ったグラフと欠けたグラフの両方で、`fresh` は揃ったグラフで確かめる
- 記録は、`--json` の `result.info` と text 出力の行の両方で確かめる
