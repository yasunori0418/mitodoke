---
id: "ADR-658fde1c-aa67-4b47-9daf-449f77c56595"
type: adr
name: "見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする"
description: "独自の relation でも relation を宣言している item を下流とし、見直しの候補の伝播の宣言は direction が upstream の relation にだけ書ける。downstream と peer の relation への宣言は不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
supersedes:
  - "ADR-d6590926-803d-4f7b-955e-2d114ca68fb1"
references:
  - "ADR-a0a36ae1-d881-4e5d-b568-d33ec9c20ae7"
  - "ADR-de680290-f34d-4283-8f47-6cd21ed8b73e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:49:43+09:00"
---
# 見直しの候補の伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする

- ステータス: stable
- 日付: 2027-01-02
- 関連: [見直しの候補の判定は、設定で宣言した独自の relation も辿る](declared-custom-relations-propagate-review-candidates.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。伝播を宣言できる独自の relation を upstream の向きのものに限り、宣言している item を下流とする ADR を書き直した

## 背景

[見直しの候補の判定は、設定で宣言した独自の relation も辿る](declared-custom-relations-propagate-review-candidates.md) は、
独自の relation が見直しの候補を伝播させるかを設定で宣言すると決めている。宣言した relation のどちらの端を下流（見直しの
候補になる側）とするかを決める必要がある。

組み込みの relation では、relation を宣言している item が下流である。sara の model.yaml は relation ごとに
`direction`（`upstream`・`downstream`・`peer`）を持ち、再確認待ちか見直しの候補を伝播させる組み込みの 7 つの relation は
どれも `upstream` である。

## 決定

独自の relation でも、relation を宣言している item を下流、指されている item を上流とする。

見直しの候補の伝播の宣言は、`direction` が `upstream` の relation にだけ書ける。`downstream` と `peer` の
relation に伝播を宣言した設定は、不正な設定として拒む。

## 根拠

組み込みの relation と同じ向きにすれば、上流の新旧を比べる規則が 1 つで済む。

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
