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
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:56:26+09:00"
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
  - by: "human:yasunori0418"
    at: "2026-12-18T21:32:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:37:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:37+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:17+09:00"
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
  model.yaml として受け付けない独自の定義と、YAML のキーの重なり、値の型の違い、名前の重なり、モデルに無い型のような、
  どの入力にも共通する規則に反する設定
- [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../requirements/type-locations-in-config.md):
  組み込みの型の置き場所の欠け、空か絶対か `..` を含むパス、同じか入れ子になるパス、空の題
- [用語の別言語の名前のフィールドは設定で選んだ言語から生成する](../requirements/term-name-languages.md):
  使えない文字を含むか、空か、重なる言語の値
- [fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../requirements/fresh-reports-unverified-validation-and-expiry.md):
  1 未満か整数でない間隔
- [model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../requirements/model-and-sara-toml-generated-from-config.md):
  設定に書いた risk の `section` の値と、同じ型の中で重なる `section` の値、空の値、空の見出し
- [組み込みの定義は設定で削除も変更もできない](../requirements/builtin-definitions-immutable.md):
  使えない名前のフィールドを持つ独自の型
- [独自の relation は、見直しの候補を伝えるかを設定で宣言する](../requirements/staleness-propagation-declared-for-custom-relations.md):
  `direction` が `downstream` か `peer` の relation に見直しの候補の伝播を宣言した設定
- [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md):
  品質特性の 9 つの値に無い特性名、特性か理由の無い宣言、理由が長さ 0 の宣言、同じ特性を 2 回以上重ねた宣言のような、対象外の品質特性の
  宣言の誤り
- [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md):
  強さを設定できる契約名でない名前（読み飛ばしの契約名と、まだ実装していない検査の名前を含む）、同じ名前の重なり、失敗と
  報告のほかの強さを書いた設定。綴りを誤った契約名を受け付けると、書いた強さが働かず、既定の強さのまま検査する。
  更新漏れの比較で除く行の先頭の文字列の、長さ 0 の文字列と、同じ文字列の重なり。長さ 0 の文字列を受け付けると、どの行も比較から
  除かれ、frontmatter の外の行の変更による更新漏れを 1 つも報告しない
- [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../requirements/test-asset-inventory-sources.md):
  段の列の列でないか、段を 1 つも持たないコマンド、空か絶対か `..` を含む一覧のファイルのパス、`resource` か `reason` を欠くか
  長さ 0 で書いた除外、同じ `resource` を重ねた除外
- [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md):
  対応でないか、`args` が列でないか、中身のある `args`（要素が 1 つ以上の列）を持って `command` を欠くか、`command` を空にするか、定めていないキーを持つ `viewer_command` と `editor_command`

どの向きも、誤った前提での検査になる点で同じ重さである。組の欠けた導出表では、表に無い組の risk の
`level` を確かめられず、その risk の検査が抜けるが、何も報告されないので誤りは表に出ない。組み込みの値の
集合を変える設定や、組み込みの採点の軸を導出表から外す設定は
[設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](config-alters-builtin-definitions.md)
が持ち、正しい独自の定義を受け付けない懸念は
[独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る](custom-definitions-rejected-or-out-of-scope.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。導出表、区分の一覧、独自の定義と、確かめる設定の部分が
多く、それぞれに不正の形がある。見逃しやすさは低い。設定のモジュールの単体のテストが、規則ごとに不正な設定を
拒むことを確かめ、モデルの生成のモジュールの単体のテストが、sara-core の受け付けない独自の定義を拒むことを確かめている。
`model` の受け入れテストは、拒むときの終わり方を確かめている。対象外の品質特性の宣言では、設定のモジュールの単体の
テストが、9 つの値に無い特性名、特性か理由の欠け、長さ 0 の理由、同じ特性の重なりを拒むことを確かめ、`gap` の
受け入れテストが、特性の欠けを除くこれらの誤りで exit code 2 で終わり、誤りの文が設定ファイルのパスとキーを名指すことを
確かめている。

impact は medium とした。誤った前提での検査は出荷物の誤動作だが、設定を直して再実行すれば回復できる。
