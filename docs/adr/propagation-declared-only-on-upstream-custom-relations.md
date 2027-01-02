---
id: "ADR-d6590926-803d-4f7b-955e-2d114ca68fb1"
type: adr
name: "伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする"
description: "独自の relation でも relation を宣言している item を下流とし、再確認待ちの伝播の宣言は direction が upstream の relation にだけ書ける。downstream と peer の relation への宣言は不正な設定として拒む。"
section: model-config
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
supersedes:
  - "ADR-3025eaf5-b673-4f6e-b730-d601620c43c7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:57:21+09:00"
---
# 伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする

> **廃止（2027-01-02）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 宣言している item を下流、指されている item を上流とする → [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md)
> - 再確認待ちの伝播の宣言は、`direction` が `upstream` の relation にだけ書ける → 見直しの候補の伝播の宣言についての決定に変えて [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md)
> - `downstream` と `peer` の relation に伝播を宣言した設定を拒む → [見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする](review-candidate-propagation-declared-only-on-upstream-custom-relations.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[再確認待ちは、設定で宣言した独自の relation も辿る](custom-relations-declare-staleness-propagation.md) は、
独自の relation が再確認待ちを伝播させるかを設定で宣言すると決めている。しかし、宣言した relation でどちらの
端を下流（再確認待ちになる側）とするかを書いた文書が無かった。

組み込みの relation では、relation を宣言している item が下流である。sara の model.yaml は relation ごとに
`direction`（`upstream`・`downstream`・`peer`）を持ち、再確認待ちを伝播させる組み込みの 7 つの relation は
どれも `upstream` である。

## 決定

独自の relation でも、relation を宣言している item を下流、指されている item を上流とする。

再確認待ちの伝播の宣言は、`direction` が `upstream` の relation にだけ書ける。`downstream` と `peer` の
relation に伝播を宣言した設定は、不正な設定として拒む。

## 根拠

組み込みの relation と同じ向きにすれば、再確認待ちの判定の規則が 1 つで済む。

伝播の宣言を `upstream` の relation に限れば、宣言している item を下流とする規則と、relation の `direction` が
食い違わない。`downstream` や `peer` の relation への宣言を拒めば、利用者の意図と逆の向きの伝播が、知らせも
無く行われることが無い。

2 つの決定は 1 本にまとめた。宣言している item を下流とする決定を覆して `direction` に従う向きにすると、
宣言を `upstream` の relation に限る決定は理由を失う。

## 棄却した代替案

### `direction` に従って両方の向きを辿る

`downstream` の relation なら指された側を下流とする案である。逆向きの名前の組を二重に辿ることがある。組み込みの
relation でも逆向きの名前は辿らないので、規則が揃わない。

### `direction` を見ず、常に宣言した側を下流とする

`peer` や `downstream` の relation に宣言したときに、意図と逆の向きの伝播が、誤りの知らせも無く行われる。
