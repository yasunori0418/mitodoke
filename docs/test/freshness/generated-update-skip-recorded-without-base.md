---
id: "TC-f869882c-08d9-49f9-a842-8b2161bf6d81"
type: test_condition
name: "基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない"
description: "基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない"
status: stable
mitigates:
  - "RISK-9ed4873c-9822-4f24-bcee-279cc363b2cf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T19:58:56+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:40:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:45+09:00"
---
# 基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない

## 検証のテーマ

[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../../requirements/subcommand-set.md)
と
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
のとおり、基準のリビジョンを渡さない `check` と `fresh` が、generated の更新漏れを検査せず、検査しなかった
ことを結果に記録することを確かめる。

拾う失敗の向きは、
[generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る](../../risks/generated-update-omission-misjudged.md)
の 5 つめの、検査しなかったことを `check` と `fresh` の結果に記録しない向きである。

記録の形は、
[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md)
が item にせず `result.info` のキー 1 つで表すと定め、
[結果エンベロープを outturn のモジュールで組み立てる](../../design/result-envelope-assembly.md)
がキーを `generated_update_check_skipped`（真偽値）と決め、基準のリビジョンを渡して検査した実行ではこのキーを
出さないと決めている。この test_condition は、基準のリビジョンを渡さない `check` と `fresh` の `result.info` で、
このキーの値が `true` であることを確かめる。あわせて、基準のリビジョンを渡した `check` と `fresh` の
`result.info` にこのキーが無いことを確かめ、常にキーを出す誤りを拾う。
