---
id: "ADR-e7f77675-7d60-4905-851b-7764754d3225"
type: adr
name: "組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る"
description: "組み込みの型に加えてよい relation は、張り先が独自の型だけの独自の relation に限る。組み込みの relation の張り先に独自の型を加える設定と、張り先に組み込みの型を含む relation を加える設定は、変更として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
supersedes:
  - "ADR-31104a30-7bf2-4198-a492-9a3e93e36455"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:24:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:47:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:12+09:00"
---
# 組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る

- ステータス: stable
- 日付: 2026-12-04
- 関連: [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md) と要件は、組み込みの型から
独自の型へ張れる relation（`allowed_targets`）を加えることを、組み込みの定義を変えない禁止の例外として許して
いた。しかし、この例外が新しい独自の relation を加えることだけを指すのか、組み込みの relation（`threatens`
など）の張り先に独自の型を加えることも含むのかを読み取れなかった。張り先に独自の型と組み込みの型が混ざる
設定の扱いも無かった。

## 決定

組み込みの型に加えてよい relation は、張り先が独自の型だけの、独自の relation に限る。

次の設定は、組み込みの定義の変更として拒む。

- 組み込みの relation の張り先に独自の型を加える設定
- 張り先に組み込みの型を含む relation を加える設定（独自の型と組み込みの型が混ざる場合を含む）

## 根拠

[組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする](../requirements/builtin-relations-and-guaranteed-chain.md)
は、組み込みの relation の張り先を閉じた列挙で決めている。張り先に独自の型を加えることは、この列挙を変える
ことに当たる。

組み込みの relation のうち 7 つは、宣言なしで再確認待ちを伝播させる。組み込みの relation の張り先に独自の型を
加えると、独自の relation は宣言したものだけが伝播させるという規則をすり抜けて、独自の型へ伝播が及ぶ。

## 棄却した代替案

### 組み込みの relation の張り先に独自の型を加えることも許す

張り先を閉じた列挙で決めた要件と食い違う。`gap` の数え方と再確認待ちの伝播を、独自の型ごとに別に決める
必要が出る。

### 混ざる設定は、組み込みの型の分を捨てて独自の型の分だけを反映する

利用者は、設定の一部が働いていないことに気づけない。不正な設定を無視して続ける案と同じ問題である。
