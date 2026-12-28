---
id: "ADR-8ccd8cb0-a889-4e9a-8d98-983ce02c0e65"
type: adr
name: "生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ"
description: "生成する sara.toml は、model_schema、走査の範囲と同じ repositories.paths、既定の強さのもとで sara check の合否を check の構造の契約に揃える validation の設定の 3 つだけを持ち、strict_mode は強さの設定に依らず true にする。"
section: model-config
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
supersedes:
  - "ADR-7d849821-e40a-40f1-a0c4-39382e8e03c6"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:58+09:00"
---
# 生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ

- ステータス: stable
- 日付: 2026-12-25
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](scan-scope-is-common-parent-of-type-locations-and-test-root.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。生成する sara.toml は、model.yaml の場所・走査の範囲・check と合否が揃う検証の設定の 3 つだけを持つ ADR を書き直した

## 背景

mitodoke は、適用先の製品の model.yaml と sara.toml を設定ファイルから生成する。sara.toml も生成するのは、
sara の CLI が mitodoke と同じ model.yaml と走査の範囲を使うようにするためである。生成する sara.toml は 3 つの設定だけを
持ち、その 1 つを、`sara check` の合否が `check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定と
決めていた。

`check` の検査の強さは設定で変えられる。sara-core の `strict_mode` は全体で 1 つの真偽値で、もとが warning の 3 種類
（接続漏れ、冗長な relation、ID の書式）を error に上げるだけである。残りの 5 種類は `false` にしても error のままになる。
接続漏れだけを報告に下げた製品では `check` が成功して `sara check` が失敗し、どの値を書いても、合否が揃わない強さの
組み合わせが残る。

## 決定

生成する sara.toml は、次の 3 つだけを持つ。

- 生成した model.yaml を指す `model_schema`
- mitodoke の走査の範囲と同じ `repositories.paths`
- 既定の強さのもとで、`sara check` の合否が、`check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定

`validation` の `strict_mode` は、強さの設定に依らず `true` にする。設定で強さを変えたときに、2 つの合否が揃うことは
求めない。

## 根拠

sara の CLI が mitodoke と同じ結果を出すには、同じモデルで、同じ範囲を、同じ厳しさで読む必要がある。3 つの
設定はこの 3 点に 1 つずつ当たる。中身を要件に書けば、生成した sara.toml を設定ファイルに照らして確かめる
test_condition を置ける。

構造の契約「`sara check`」の既定の強さは、8 種類のどれも失敗である。`strict_mode` を `true` にすれば、`sara check` も
8 種類のどれでも失敗し、合否が揃う。`true` のもとでは読み飛ばしでも `sara check` が失敗するので、読み飛ばしを常に失敗に
する `check` とも揃う。

合否を揃える範囲を既定の強さに限れば、生成物は強さの設定に依らず同じになる。強さを緩めた製品では、`sara check` のほうが
`check` より厳しくなる。

## 棄却した代替案

### もとが warning の 3 種類がすべて報告のときだけ、strict_mode を false にする

合否が揃う範囲は広がるが、3 種類のうち 1 つだけを下げた設定では揃わないままになる。強さの設定を変えるたびに、sara.toml の
生成し直しも要る。

### validation の設定を生成しない

既定の強さで `sara check` と `check` が同じ結果になるという、いま成り立っている性質まで失う。

### sara.toml の中身を実装に任せる

生成する sara.toml の中身を決めず、実装が選ぶ案。「sara の CLI が同じ model.yaml と走査の範囲を使う」という
目的を、test_condition から確かめられないので採らない。
