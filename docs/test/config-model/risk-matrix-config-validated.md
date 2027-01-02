---
id: "TC-7f3ec33b-2dea-4de3-8e1d-f362c3cddc89"
type: test_condition
name: "設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる"
description: "設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-bae814d8-9483-4d58-adad-30b0c076fbcf"
  - "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:42+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:35:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:08+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:44+09:00"
---

# 設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる

## 検証のテーマ

設定の導出表を受け付けるのは、表が `likelihood` と `impact` を含む risk のフィールドの軸を持ち、low・medium・high
の値の組のすべてをちょうど 1 回ずつ `level` に対応させるときだけであることを確かめる。
[level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../../requirements/risk-matrix-configuration.md)
が、組み込みの採点の軸を外せないこと、軸の追加を導出表が risk の独自のフィールドを名指すことで宣言すること、値の
集合を変えられないこと、組のすべてをちょうど 1 回ずつ対応させること、導出表が名指す軸が互いに異なることを定める。

拾う失敗の向きは次のもので、どれも導出表の設定を受け付けるかの判定なので 1 本で確かめる。

- [設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](../../risks/config-alters-builtin-definitions.md):
  採点の軸と `level` の値の集合を変えられるか、組み込みの採点の軸を導出表から外せる
- [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md): 組を過不足なく並べない
  導出表、risk のフィールドに無い軸を名指す導出表、同じ軸を 2 回以上名指す導出表を受け付ける

## テスト設計

技法は同値分割にした。導出表の設定の誤りは、軸の名前、組の過不足、値の集合の 3 つの形に分かれ、形ごとに無効の
クラスを置ける。軸の追加は導出表が軸を名指すことで宣言するので、導出表の有無と軸の追加は食い違わない。導出表の中身に関わるクラス（軸の名前、値の組と
level の対応、導出表のセルの値）は、導出表を持つ設定で展開する。

因子は [level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../../requirements/risk-matrix-configuration.md)
の各項から取った。組の過不足の分け方は、`dev/tests/risk-matrix.sh` が導出表の違反を組の欠けと重なりに
分けているのに合わせた。導出表が無く軸も追加していない設定は既定の表を使うので、有効のクラスに入れた。
同じ軸を 2 回以上名指す導出表は、導出表が名指す軸は互いに異なるという同じ要件の項から、軸の名前の無効の
クラスに置いた。無効のクラスの設定は、不正な設定として、ファイルを書かずに exit code 2 で拒まれることを
確かめる。組み込みの likelihood・impact・level のフィールドの値の集合を変えるクラスだけは、組み込みの定義の
変更として拒まれることを確かめる。拒むときの終わり方は
[設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md) から取った。
