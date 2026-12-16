---
id: "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
type: risk
name: "不正な設定を受け付け、誤った前提で検査する"
description: "不正な設定を受け付け、誤った前提で検査する"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: config-model
status: stable
threatens:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:40+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:48:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:02:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:22+09:00"
---
# 不正な設定を受け付け、誤った前提で検査する

## リスク

不正な `mitodoke.yaml` を誤りとして拒まずに受け付け、その設定を前提に検査や生成をする懸念である。不正な
設定の例は次のものである。

- [level の導出表は設定で変えられ、設定が無ければ既定の表を使う](../requirements/risk-matrix-configuration.md):
  すべての採点の軸の値の組を過不足なく並べない導出表、risk のフィールドに無い軸を名指す導出表、同じ採点の
  軸を 2 回以上名指す導出表、値の集合が low・medium・high でない risk のフィールドを軸に名指す導出表
- [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../requirements/test-categories-from-config.md):
  空の一覧、同じ値を 2 回持つ一覧、ディレクトリの名前 1 つとして使えない値を持つ一覧のような、区分の一覧の
  誤り
- [設定ファイルは YAML の mitodoke.yaml とする](../requirements/config-file-format.md): 組み込む版の sara-core が
  model.yaml として受け付けない独自の定義
- [独自の relation は、再確認待ちを伝播させるかを設定で宣言する](../requirements/staleness-propagation-declared-for-custom-relations.md):
  `direction` が `downstream` か `peer` の relation に再確認待ちの伝播を宣言した設定
- [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md):
  品質特性の 9 つの値に無い特性名、理由が無いか空の宣言、同じ特性を 2 回以上重ねた宣言のような、対象外の品質特性の
  宣言の誤り

どの向きも、誤った前提での検査になる点で同じ重さである。組の欠けた導出表では、表に無い組の risk の
`level` を確かめられず、その risk の検査が抜けるが、何も報告されないので誤りは表に出ない。組み込みの値の
集合を変える設定や、組み込みの採点の軸を導出表から外す設定は
[設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](config-alters-builtin-definitions.md)
が持ち、正しい独自の定義を受け付けない懸念は
[独自の型・relation・フィールドを設定に書けないか、契約と再確認待ちの伝播が独自の定義に及ぶ範囲を誤る](custom-definitions-rejected-or-out-of-scope.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。導出表、区分の一覧、独自の定義と、確かめる設定の部分が
多く、それぞれに不正の形がある。見逃しやすさは低い。写した契約テストのうち `dev/tests/risk-matrix.sh` は
導出表の 9 つのセルが揃うことを確かめている。

impact は medium とした。誤った前提での検査は出荷物の誤動作だが、設定を直して再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
