---
id: "ADR-4faec796-9a96-463d-8eb3-97b08a4129d6"
type: adr
name: "値に無い特性名、理由の無い宣言、同じ特性を重ねた宣言を、不正な設定として拒む"
description: "対象外の品質特性の宣言のうち、品質特性の 9 つの値に無い特性名、理由が無いか空の宣言、同じ特性を 2 回以上重ねた宣言を、不正な設定として処理を始める前に exit code 2 で拒む。"
section: model-config
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-f81a18ff-267f-47fb-9041-c34fcbd36469"
  - "ADR-de680290-f34d-4283-8f47-6cd21ed8b73e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:44+09:00"
---
# 値に無い特性名、理由の無い宣言、同じ特性を重ねた宣言を、不正な設定として拒む

- ステータス: stable
- 日付: 2026-12-09
- 関連: [対象外の品質特性は、設定ファイルに特性と理由の組の一覧で宣言する](quality-characteristic-exclusions-declared-in-config.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), [risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](risk-quality-characteristic.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

[対象外の品質特性は、設定ファイルに特性と理由の組の一覧で宣言する](quality-characteristic-exclusions-declared-in-config.md) は、対象外の品質特性を設定ファイルに特性と理由の組の一覧で宣言すると決めた。要件 [設定ファイルは YAML の mitodoke.yaml とする](../requirements/config-file-format.md) は、何が
不正な設定に当たるかを、設定のそれぞれの入力を定める要件が決めるとしている。[不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md) は、不正な設定を処理を
始める前に exit code 2 で拒むと決めている。

対象外の宣言のどれが不正な設定に当たるかは、どの文書にも無かった。写した契約テストも確かめていない。

## 決定

対象外の品質特性の宣言が次のどれかに当たるときは、不正な設定として、処理を始める前に exit code 2 で拒む。検査や
報告の結果を出さず、ファイルを書かずに終わる。

- 宣言の特性が、品質特性の 9 つの値に無い
- 宣言の理由が無いか、空である
- 同じ特性を 2 回以上宣言している

3 つの場合は、どれも写した契約テストに無い挙動である。

## 根拠

不正かどうかを入力の要件が決めるという [設定ファイルは YAML の mitodoke.yaml とする](../requirements/config-file-format.md) の定めを、対象外の宣言で満たす。

[risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](risk-quality-characteristic.md) が対象外に理由を求めるのは、検討して外した特性と、検討していない特性を区別するためである。理由の無い
宣言を受け付けないことで、この区別を保てる。

同じ特性を重ねた宣言も、ほかの不正な宣言を拒む扱いにそろえて拒む。

## 棄却した代替案

### 不正な宣言は無いものとして扱い、その特性を報告する

綴りを誤った宣言が効かないことに、宣言した人が気づけない。

### 不正な宣言の扱いを定めない

不正かどうかを入力の要件が決めるという [設定ファイルは YAML の mitodoke.yaml とする](../requirements/config-file-format.md) の定めが満たされない。
