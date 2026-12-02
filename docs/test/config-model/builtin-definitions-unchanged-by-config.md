---
id: "TC-e5c3a717-eea9-4ac9-8841-391f266dad1d"
type: test_condition
name: "生成したモデルの組み込みの型・relation・フィールドは、組み込みの型の allowed_targets への独自の型の追加を除いて、設定によらず同じになる"
description: "生成したモデルの組み込みの型・relation・フィールドは、組み込みの型の allowed_targets への独自の型の追加を除いて、設定によらず同じになる"
technique: decision_table
status: stable
mitigates:
  - "RISK-bae814d8-9483-4d58-adad-30b0c076fbcf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:44:03+09:00"
---

# 生成したモデルの組み込みの型・relation・フィールドは、組み込みの型の allowed_targets への独自の型の追加を除いて、設定によらず同じになる

## 検証のテーマ

生成したモデルの組み込みの型・relation・フィールドが、組み込みの型の `allowed_targets` へ独自の型を加える
ことを除いて、設定によらず同じになることを確かめる。
[組み込みの定義は設定で削除も変更もできない](../../requirements/builtin-definitions-immutable.md) が組み込みの
定義の削除と変更を禁じ、`allowed_targets` の追加だけを許す。
[組み込みの型は 12 型で、すべて必須とする](../../requirements/twelve-builtin-types.md) が、設定で使う型を
選ばないと定める。

拾う失敗の向きは
[設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](../../risks/config-alters-builtin-definitions.md)
の次の 2 つである。組み込みの型を外すのは組み込みの定義の削除の 1 つの場合なので、1 本で確かめる。

- 設定が組み込みの型の relation やフィールドを削除または変更でき、`allowed_targets` の追加を超えた変更が通る
- 設定で組み込みの型を選ぶか外せる

同じ risk の、採点の軸と値の集合を変える向きは
[設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる](risk-matrix-config-validated.md)
が拾う。

## テスト設計

技法はデシジョンテーブルにした。設定が組み込みの定義を削除または変更しようとするかと、変え方が許された
例外かの組で結果が分かれ、例外の境を規則で示せる。

条件と結果は [組み込みの定義は設定で削除も変更もできない](../../requirements/builtin-definitions-immutable.md)
と [組み込みの型は 12 型で、すべて必須とする](../../requirements/twelve-builtin-types.md) から取った。
1 つ目の条件の「変更」には、組み込みの型の relation を足すことを数え、フィールドを足すことは数えない。
組み込みの型から張れる relation を足す設定は、新しい relation でも既存の relation の張り先でも、張り先が
独自の型なら 2 つ目の規則に、組み込みの型なら 3 つ目の規則に入る。組み込みの型へ独自のフィールドを足す
設定は 1 つ目の規則に入る。[level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../../requirements/risk-matrix-configuration.md)
が許す、risk の型へ採点の軸のフィールドを足す設定もこの規則に入る。
組み込みの定義を削除または変更しようとする設定を誤りとして拒むのか、無視して生成するのかを要件が決めていない
ので、結果は「組み込みの定義を変えない」とだけ書き、拒むか無視するかは規則に入れていない。
