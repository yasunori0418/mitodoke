---
id: "TC-9ec20376-149c-4ac0-84c0-3c9ed7b89b33"
type: test_condition
name: "組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く"
description: "組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く"
technique: decision_table
status: stable
mitigates:
  - "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:36:35+09:00"
---

# 組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く

## 検証のテーマ

検査の契約が独自の型の item に及ぶかどうかが、契約が組み込みの名前を条件に持つかで決まることを確かめる。
[検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける](../../requirements/inspection-scope-for-custom-types.md)
が、組み込みの型・relation・フィールドの名前を条件に持つ契約を組み込みの型だけに働かせ、それ以外の契約を
独自の型を含むすべての型に働かせると定める。
[item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)
の型と置き場所の一致は、組み込みの名前を条件に持たない契約の 1 つで、独自の型の item にも働く。

拾う失敗の向きは
[独自の型・relation・フィールドを設定に書けないか、契約と再確認待ちの伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md)
の次の 2 つである。

- 組み込みの名前を条件に持つ契約を独自の型に働かせるか、それ以外の契約を独自の型に働かせない
- 独自の型の置き場所を設定から読まず、一致の検査から漏らす

同じ risk の、index の見出しから独自の型を漏らす向きは、index の生成を確かめる authoring の区分の
test_condition が拾う。独自の relation で再確認待ちを伝播させる範囲を誤る向きは、再確認待ちの伝播を
確かめる freshness の区分の test_condition が拾う。

## テスト設計

技法はデシジョンテーブルにした。契約が働くかは、契約の条件と item の型の 2 つの条件の組で決まり、
組ごとに結果が違う。

条件と結果は
[検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける](../../requirements/inspection-scope-for-custom-types.md)
の 2 つの区分から取った。組み込みの名前を条件に持たない契約は item の型によらず働くので、その規則では
item の型を問わない。この規則の test_case は、独自の型の item に契約が働くことを必ず含める。型と置き場所の
一致は、この規則の test_case の 1 つとして展開する。`status`・`stale_after`・`section` は組み込みのフィールドに
数えないので、これらの名前だけを条件に持つ契約もこの規則に入る。
