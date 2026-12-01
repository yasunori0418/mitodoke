---
id: "ADR-1c1a4e96-37f6-4165-a829-224dff905bc0"
type: adr
name: "item の出典と ADR が引く文書は、指す文書が消えても書いた時点のまま残す"
description: "item の `## 出典` と ADR の本文が引く文書の名前と節は書いた時点の根拠の記録として扱い、文書が移動・削除されても書き換えず、消えた文書は残っている最後のコミットの permalink で読む。"
section: authoring
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。item の出典は分割した時点のパスのまま残す ADR を書き直した"
justifies:
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
supersedes:
  - "ADR-10e78124-1b8a-4a06-bbc6-1d42e58eea27"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:59:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:41+09:00"
---
# item の出典と ADR が引く文書は、指す文書が消えても書いた時点のまま残す

- ステータス: stable
- 日付: 2026-11-29
- 関連: [item の出典は分割した時点のパスのまま残す](provenance-keeps-split-time-paths.md), GitHub Issue #27, `docs/model.md`
- 起点: issue #27 の grilling（2026-11-29）で確定。item の出典は分割した時点のパスのまま残す ADR を書き直した

## 背景

コンセプト文書を削除すると、`solution` と `use_case` の `## 出典` と、ADR の本文にある「コンセプト文書の §N」が、
無い文書を指すことになる。

置き換える ADR は、文書を item に分割した時点のパスについて、出典を書き換えないと決めていた。ただし、その
根拠は特定の時点の分割の事実に立っていて、分割に限らず文書が移動・削除されたときの扱いは決めていなかった。

## 決定

item の `## 出典` と ADR の本文が引く文書の名前・節は、その item や ADR を書いた時点に何を根拠にしたかの
記録として扱う。指す文書が移動したり削除されたりしたことだけを理由に、書き換えない。消えた文書は、
削除する前の最後の内容を持つコミットの permalink で読む。読み方と permalink は `docs/model.md` の
「item の `## 出典` の読み方」節の 1 か所に置く。item の本文を書き直して根拠そのものが変わるときは、
出典も書き直した時点の根拠に改め、元の原文へは permalink で辿れるようにする。

## 根拠

出典と ADR の引用は根拠の記録で、permalink で原文を読めれば足りる。書き換える先には書いた時点の記述が
無いので、書き換えても出典の役目を果たさない。

## 棄却した代替案

### 出典と ADR の本文を、転記先の新しい置き場所へ書き換える

多くの ADR と item の本文が変わり、`generated` の更新と `use_case` の人の確認のやり直しが要る。節の番号を
転記先に対応させる作業で誤ると、根拠の記録が変わる。

### 出典の節を削る

原文へ戻る手がかりが無くなり、item の由来を後から確かめられない。
