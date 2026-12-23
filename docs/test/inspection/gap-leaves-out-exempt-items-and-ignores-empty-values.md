---
id: "TC-58a5d29b-7032-451c-be0d-97d1f3fba8a0"
type: test_condition
name: "gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う"
description: "gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う"
technique: decision_table
status: stable
mitigates:
  - "RISK-b62f399e-1a4e-4d2f-a238-62d492474a50"
  - "RISK-279f53b7-3dc8-457b-9286-c161df1f3bc3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:18:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:14+09:00"
---
# gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う

## 検証のテーマ

`gap` が、`risk_exempt` を持つ `requirement` と `infrastructure_exempt` を持つ `quality` をつながりの欠けと到達率の
分母から外して情報の一覧に出し、`human_judgement` を持つ `test_condition` を一覧に出すことを確かめる。3 つの欄の
値が長さ 0 の文字列か null のときは欄を持たないものとして扱い、空白だけの値は値として扱う。一覧は `result.info` の
`exempt`・`exempt_quality`・`human_judgement` のキーに置き、要素は `id`・`name`・`file` の 3 つのキーを持つ。
定めは [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) にある。

拾う失敗の向きは 2 つの risk にまたがる。

- [gap が免除の欄と対象外の品質特性の宣言を読み誤り、品質特性の報告を誤る](../../risks/gap-misreads-exemptions-and-quality-characteristic-declarations.md) のうち、`risk_exempt` を持つ `requirement` を欠けとして報告するか一覧から落とす向きと、空の値を免除や
  印とみなすか空白だけの値を空とみなす向き。この risk は、空の値を免除とみなして欠けを見逃す向きで採点されている
- [gap が到達率の分子か分母を誤るか、result.info のキーを取り違える](../../risks/gap-reach-ratio-miscounted.md) のうち、分母に免除の item を入れる向きと、一覧のキーを取り違える向き

## テスト設計

技法は `decision_table` にした。欠けと分母で数えるか、一覧に出すかは、item が有効か、欄が免除の欄か、欄を持つか、
値が空かの組で決まり、免除の欄と `human_judgement` で動作が分かれるからである。条件と動作は前記の要件から取った。

展開では、免除の欄の規則を `risk_exempt` と `infrastructure_exempt` のそれぞれに当てる。「値が空である」の Y には
長さ 0 の文字列と null を、N には理由の 1 文と空白だけの値を選ぶ。一覧に出す規則では、`result.info` のキーと要素の
3 つのキーまで確かめる。空の値の規則では、`check` がその item を違反にしないことも確かめる。
