---
id: "TC-c04af9e4-8f4f-49b9-bd2c-8262b1ced746"
type: test_condition
name: "check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする"
description: "check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする"
technique: decision_table
status: stable
mitigates:
  - "RISK-9b097a3d-e946-4c81-b940-cca8816b33d2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:59+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:24+09:00"
---

# check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする

## 検証のテーマ

`check` が指摘ごとに、その検査の強さの設定か、設定が無ければ既定の強さで、失敗か報告かを決めることを
確かめる。強さの単位は契約名ごとである。単体の `gap` と `fresh` は強さの設定に従わず、該当した組をすべて
失敗にする。確かめるのは失敗か報告かと exit code までで、指摘のコードの接頭辞や item の `status` は扱わない。

拾う失敗の向きは、[強さの設定が働かず、失敗にする指摘を報告として扱うか、読み込みの前提まで設定で緩む](../../risks/strength-setting-misapplied.md) のうち、設定で失敗にした指摘を報告として扱う向き（既定で失敗の構造の
契約を設定なしで報告にする向きを含む）、設定で報告にした指摘を失敗として扱う向き、ある契約名に書いた強さがほかの契約名の
指摘か `index` と `model` の `--check` に及ぶ向きである。前者でこの risk
は採点されている。あわせて、[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) が定める、単体の `gap` と `fresh` と `check` の分かれ目を誤る向きを
拾う。

## テスト設計

実行するサブコマンド、強さの設定の有無と値、既定の強さの組み合わせで失敗か報告かが決まるので、
decision_table を選んだ。条件は [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) の既定の強さと設定、[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md) の単体の `gap` と `fresh`
の扱いから取った。既定の強さを決める条件は、構造の契約かどうかの 1 つにまとめた。つながりの欠けと見直しの
義務は、どちらも既定で報告になるためである。強さの単位が契約名ごとであることは、設定の無い検査の規則の
展開で確かめる。次の fixture で、設定が波及しないことを見る。

- 同じ分類の別の契約に強さの設定を置いた fixture
- 構造の契約の「`sara check`」の項目の 8 つの契約のうち、1 つだけを報告に下げ、下げた契約とほかの契約の違反を持つ fixture
- 対の JSON の契約を報告に下げ、JSON として読めない対の JSON だけを違反に持つ fixture。`check` は、違反を報告にして
  exit code 0 で終わる
- `index.md` の差分の契約を報告に下げた fixture。`check` は、差分を報告にして exit code 0 で終わる

最後の fixture では、`index --check` と、生成物に差分を置いた `model --check` も同じ設定で実行し、どちらも差分を失敗にして
exit code 1 で終わることを確かめる。対の JSON の規則は `check` と単体の `gap`・`fresh` だけを対象にし、`index` と `model` の
`--check` は規則の外で確かめる。
