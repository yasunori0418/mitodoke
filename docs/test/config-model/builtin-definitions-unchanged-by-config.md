---
id: "TC-e5c3a717-eea9-4ac9-8841-391f266dad1d"
type: test_condition
name: "生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる"
description: "生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる"
technique: decision_table
status: stable
mitigates:
  - "RISK-bae814d8-9483-4d58-adad-30b0c076fbcf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:38:52+09:00"
---

# 生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる

## 検証のテーマ

生成したモデルの組み込みの型・relation・フィールドが設定によらず同じになり、組み込みの定義を変える設定が
exit code 2 で拒まれることを確かめる。
[組み込みの定義は設定で削除も変更もできない](../../requirements/builtin-definitions-immutable.md) が、組み込みの
定義の削除と変更を禁じ、組み込みの型に加えてよいものを、独自のフィールドと、張り先が独自の型だけで
`direction` が `upstream` の独自の relation に限る。
[組み込みの型は 12 型で、すべて必須とする](../../requirements/twelve-builtin-types.md) が、設定で使う型を
選ばないと定める。

拾う失敗の向きは
[設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](../../risks/config-alters-builtin-definitions.md)
の次の 2 つである。組み込みの型を外すのは組み込みの定義の削除の 1 つの場合なので、1 本で確かめる。

- 設定が組み込みの型の relation やフィールドを削除または変更できるか、組み込みの relation の張り先への
  独自の型の追加、張り先に組み込みの型を含む relation か upstream でない relation の追加、使えない名前と定めた
  名前のフィールドの追加が通る
- 設定で組み込みの型を選ぶか外せる

同じ risk の、採点の軸と値の集合を変える向きは
[設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる](risk-matrix-config-validated.md)
が拾う。

## テスト設計

技法はデシジョンテーブルにした。設定が組み込みの定義をどう変えようとするかの組で、反映されるか拒まれるかが
分かれ、許す追加と拒む変更の境を規則で示せる。

条件と結果は [組み込みの定義は設定で削除も変更もできない](../../requirements/builtin-definitions-immutable.md)
と [組み込みの型は 12 型で、すべて必須とする](../../requirements/twelve-builtin-types.md) から取った。
拒むときの終わり方は [設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md)
から取った。

- 1 つ目の条件は、組み込みの型・relation・フィールドの削除と、それらの定義の変更を数える。組み込みの型の
  属性（prefix・ID の書式・親の型など）を変える設定、組み込みの relation の張り先に独自の型を加える設定、
  組み込みの型を外す設定も、ここに入る。組み込みの型と同じ型の定義に、加えるフィールドと張れる relation の
  ほかの属性を、組み込みと同じ値で書く設定も、ここに入る
- 2 つ目の条件は、組み込みの型に加えるフィールドの名前が、使えない名前と定めた名前（`status`・`stale_after`・
  `section`、OKF のキー、sara のキー、その型の組み込みのフィールド、用語の別言語の名前）かを問う。名前の種類（固定の
  10 個、その型の組み込みのフィールド、用語の別言語の名前）ごとに test_case を選ぶ
- 3 つ目の条件は、組み込みの型に加える relation の張り先に組み込みの型が含まれるか、その relation の
  `direction` が `upstream` でないかを問う。独自の型と組み込みの型が混ざる張り先は Y に入る。Y になる理由ごとに
  test_case を選び、張り先が独自の型だけの `peer` と `downstream` の relation を含める

3 つの条件がどれも N の規則 1 には、組み込みの型へ独自のフィールドを加える設定（risk の型へ採点の軸の
フィールドを加える設定を含む）と、張り先が独自の型だけで `direction` が `upstream` の独自の relation を加える
設定が入る。拒むときは、検査や報告の結果を出さず、ファイルを書かずに終わることも確かめる。
