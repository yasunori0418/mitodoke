---
id: "TC-d8d38df4-c3fa-4ca9-8bde-5f64d989b507"
type: test_condition
name: "mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む"
description: "mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
  - "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:25:50+09:00"
---

# mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む

## 検証のテーマ

`mitodoke.yaml` に書いた独自の型・relation・フィールドの定義を、sara の model.yaml として成り立つかどうかの
境で受け付けるか拒むかが分かれることを確かめる。
[設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md) は、独自の定義を
sara の model.yaml が受け付ける書き方（YAML のタグを含む）のすべてで書けることを求める。

拾う失敗の向きは次の 2 つで、受け付ける側と拒む側は同じ境の両側にあるので 1 本で確かめる。

- [独自の型・relation・フィールドを設定に書けないか、契約と再確認待ちの伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md):
  model.yaml が受け付ける書き方の一部を `mitodoke.yaml` に書けない
- [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md): sara の model.yaml の
  書き方として成り立たない独自の定義を受け付ける

## テスト設計

技法は同値分割にした。確かめたいのは書き方ごとの受け付けと拒否で、書き方は互いに独立したクラスに分かれ、
クラスの組み合わせで結果が変わらない。

因子は次のところから取った。

- 独自の定義の種類（型・relation・フィールド）: [設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md)
- `field_type` の `!enum` と `!list text`: 同じ要件が名指す書き方
- `field_type` の `text` と `date`: 要件は名指していないので、`docs/model.yaml` が使う `field_type` から取った
- 成り立たない書き方: [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md)

要件は「書き方のすべて」とだけ言い、書き方の一覧を定めていない。上の 4 つの `field_type` を超える書き方は、
因子のクラスに入れていない。成り立たない書き方をどう拒むか（exit code と報告の形）も要件が決めていない。
