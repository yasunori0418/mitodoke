---
id: "ADR-7d849821-e40a-40f1-a0c4-39382e8e03c6"
type: adr
name: "生成する sara.toml は、model.yaml の場所・走査の範囲・check と合否が揃う検証の設定の 3 つだけを持つ"
description: "生成する sara.toml は、生成した model.yaml を指す model_schema、走査の範囲と同じ repositories.paths、sara check の合否を check の構造の契約に揃える validation の設定の 3 つだけを持つ。"
section: model-config
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
supersedes:
  - "ADR-15d8ca44-09be-48e0-8e3f-6cebe4837843"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:13:49+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:57:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:08+09:00"
---
# 生成する sara.toml は、model.yaml の場所・走査の範囲・check と合否が揃う検証の設定の 3 つだけを持つ

> **廃止（2026-12-25）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `model_schema` と `repositories.paths` を持ち、3 つのほかの設定を持たない → [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md)
> - `sara check` の合否が `check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定を持つ → 合否が揃う範囲を既定の強さに限る決定に変えて [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](scan-scope-is-common-parent-of-type-locations-and-test-root.md), GitHub Issue #160
- 起点: 2026-12-04 の grilling（issue #160 の項目 5）で確定

## 背景

mitodoke は、適用先の製品の model.yaml と sara.toml を設定ファイルから生成する。sara.toml も生成するのは、
sara の CLI が mitodoke と同じ model.yaml と走査の範囲を使うようにするためである。しかし、生成する sara.toml が
何を持つかを決めた文書は無かった。中身が決まっていないと、この目的が果たされているかを test_condition から
確かめられない。

## 決定

生成する sara.toml は、次の 3 つだけを持つ。

- 生成した model.yaml を指す `model_schema`
- mitodoke の走査の範囲と同じ `repositories.paths`
- `sara check` の合否が、`check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定

## 根拠

sara の CLI が mitodoke と同じ結果を出すには、同じモデルで、同じ範囲を、同じ厳しさで読む必要がある。3 つの
設定はこの 3 点に 1 つずつ当たる。中身を要件に書けば、生成した sara.toml を設定ファイルに照らして確かめる
test_condition を置ける。

## 棄却した代替案

### sara.toml の中身を実装に任せる

生成する sara.toml の中身を決めず、実装が選ぶ案。「sara の CLI が同じ model.yaml と走査の範囲を使う」という
目的を、test_condition から確かめられないので採らない。
