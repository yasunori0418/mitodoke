---
id: "ADR-c3b78732-f38f-4c5c-ad64-4667502acfeb"
type: adr
name: "既定の強さでの sara check と check の合否の一致は、check のモジュールの単体のテストで確かめる"
description: "既定の強さで sara check と check の合否が同じことを、sara の CLI を実行せず、生成した sara.toml の設定で sara-core の検証を呼ぶ src/check.rs の単体のテストで確かめる。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "DSG-8f6fb613-a3d0-401f-8703-8f803d269c76"
references:
  - "ADR-8ccd8cb0-a889-4e9a-8d98-983ce02c0e65"
  - "ADR-cf26f12e-d5ef-4038-9b28-ddba40b2b375"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:54+09:00"
---
# 既定の強さでの sara check と check の合否の一致は、check のモジュールの単体のテストで確かめる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md), [sara の挙動の回帰は別のレベルにせず、mitodoke の結果で確かめる](sara-behavior-checked-through-mitodoke-results.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

生成する sara.toml は、既定の強さのもとで、`sara check` の合否が、`check` の構造の契約「`sara check`」の合否と同じになる検証の
設定を持つ。この一致を、どのテストで確かめるかは決まっていなかった。

受け入れテストを流す製品の flake の check には、sara の CLI が無い。開発用の flake は、sara の CLI を個人の NUR から取っている。

## 決定

- 合否の一致は、`check` のモジュールの単体のテストで確かめる。実際の sara の CLI は実行しない
- 生成した sara.toml を sara-core の設定の読み取りで読み、その `strict_mode` の値で sara-core の検証を呼んだ合否と、`check` の
  「`sara check`」の 8 つの契約の既定の強さでの合否を比べる
- 満たす集合、破る集合、warning だけを持つ集合の 3 つで比べる
- sara-core の設定の読み取りと検証を呼ぶ部分だけを、sara-core を呼ぶモジュールに関数として置く

## 根拠

このテストは、生成する sara.toml の中身と、既定の強さの両方を使う。どちらも使える上の層に置けば、sara-core を呼ぶモジュールは、
ほかのモジュールに依らないままになる。

[sara の挙動の回帰は別のレベルにせず、mitodoke の結果で確かめる](sara-behavior-checked-through-mitodoke-results.md) は、sara-core 自体が何を返すかを確かめないと決めている。期待にするのは合否の
一致だけなので、sara を上げて両方の結果が同じ向きに変わっても、このテストは失敗しない。

## 棄却した代替案

### 製品の flake の check に sara の CLI を入れ、受け入れテストで実行して比べる

製品の flake の入力に個人の NUR が加わり、製品をビルドするすべての利用者がそれを取ることになる。

### CI の sara の job に、両方を実行して比べる script を加える

テスト資産の列挙は `#[test]` を持つ Rust のファイルだけを拾う。script を `resource` に持つ test_case は、test_case とテスト資産の
1:1 の検査を成功させられない。

### sara-core を呼ぶモジュールの単体のテストに置く

最下層のモジュールのテストが上の 2 つのモジュールに依り、sara-core を呼ぶモジュールを独立に保つ設計が崩れる。

### 生成のモジュールの単体のテストに置き、合否を指摘の有無で代える

既定の強さを引かないので、既定の強さを変える変更があってもテストが失敗しない。
