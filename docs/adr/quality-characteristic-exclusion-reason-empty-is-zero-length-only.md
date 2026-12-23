---
id: "ADR-dfbf8496-47e2-4697-9d78-5a26fb14db2d"
type: adr
name: "対象外の品質特性の宣言の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける"
description: "対象外の品質特性の宣言で不正な設定として拒む空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける。"
section: model-config
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-4faec796-9a96-463d-8eb3-97b08a4129d6"
  - "ADR-75d8929a-aaa8-4e90-a4c3-cd83b59dfb39"
  - "ADR-c4cf467c-a712-4fd4-95d8-d1ea2b405081"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:29+09:00"
---
# 対象外の品質特性の宣言の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける

- ステータス: stable
- 日付: 2026-12-23
- 関連: [値に無い特性名、理由の無い宣言、同じ特性を重ねた宣言を、不正な設定として拒む](invalid-quality-characteristic-exclusions-rejected.md), [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](empty-exempt-and-judgement-values-treated-as-absent.md), [generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](empty-generated-by-is-zero-length-only.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

対象外の品質特性の宣言は、理由が無いか空なら不正な設定として拒むと決めている。空白だけの理由を空に数えるかは決まって
いなかった。

## 決定

空の理由とみなすのは、長さ 0 の文字列だけにする。空白だけの理由は受け付ける。

## 根拠

`risk_exempt` などの理由の欄と `generated.by` は、長さ 0 の文字列だけを空とし、空白だけの値を値として扱う。同じ規則にすれば、
空の値の扱いが欄ごとに割れない。

## 棄却した代替案

### 空白だけの理由も空として拒む

`risk_exempt` と `generated.by` の扱いと割れる。どの文字を空白に数えるかの規則も要る。
