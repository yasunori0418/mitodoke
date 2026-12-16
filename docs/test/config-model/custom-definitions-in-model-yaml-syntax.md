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
  at: "2026-12-16T09:25:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:47+09:00"
---

# mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む

## 検証のテーマ

`mitodoke.yaml` に書いた独自の型・relation・フィールドの定義を、sara の model.yaml として成り立つかどうかの
境で受け付けるか拒むかが分かれることを確かめる。独自の relation ごとの再確認待ちの伝播の宣言を受け付けて
読み取り、`direction` が `upstream` でない relation、組み込みの relation、設定が定義していない relation への宣言と、
同じ relation への 2 回の宣言を拒むことも確かめる。
[設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md) は、独自の定義を、
mitodoke が組み込む版の sara-core が model.yaml として受け付ける書き方（YAML のタグ、アンカー、エイリアスを
含む）のすべてで書けることと、不正な設定を exit code 2 で拒むことを求める。
[独自の relation は、再確認待ちを伝播させるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)
は、独自の relation ごとに伝播を宣言できることと、宣言を `direction` が `upstream` の relation に限ることを
求める。

拾う失敗の向きは次の 3 つで、受け付ける側と拒む側は同じ境の両側にあるので 1 本で確かめる。

- [独自の型・relation・フィールドを設定に書けないか、契約と再確認待ちの伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md):
  model.yaml が受け付ける書き方の一部を `mitodoke.yaml` に書けない
- 同じ risk の、設定が独自の relation ごとの伝播の宣言を受け付けないか、書かれた宣言を読まない向き
- [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md): sara の model.yaml の
  書き方として成り立たない独自の定義や、`direction` が `upstream` でない relation への伝播の宣言を受け付ける

## テスト設計

技法は同値分割にした。確かめたいのは書き方と宣言ごとの受け付けと拒否で、書き方と宣言は互いに独立した
クラスに分かれ、クラスの組み合わせで結果が変わらない。受け付けた伝播の宣言は、宣言した relation が伝播させる
ものとして設定から読み取られることまで確かめる。

因子は次のところから取った。

- 独自の定義の種類（型・relation・フィールド）: [設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md)
- `field_type` の `!enum` と `!list text`: 同じ要件が名指す書き方
- `field_type` の `text` と `date`: `docs/model.yaml` が使う `field_type` から代表として取った
- YAML のアンカーとエイリアス: [設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md)
- 成り立たない書き方: [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md)
- 伝播の宣言と、`upstream` でない relation への宣言: [独自の relation は、再確認待ちを伝播させるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)

「書き方のすべて」の正本は組み込む版の sara-core で、要件は書き方の一覧を持たない。クラスには、要件が名指す
書き方と、`docs/model.yaml` が使う `field_type` を代表として選んだ。無効のクラスの設定は、不正な設定として、
ファイルを書かずに exit code 2 で拒まれることを確かめる。
