---
id: "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
type: requirement
name: "model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる"
description: "model.yaml と sara.toml は設定ファイルから生成してコミットし、生成し直した結果との差分が無いことを CI で確かめる。"
specification: |
  mitodoke SHALL generate the model.yaml and the sara.toml of an adopting product from its
  configuration file. The generated sara.toml SHALL hold only `model_schema` pointing to the
  generated model.yaml, `repositories.paths` holding the scan scope of mitodoke, and the
  `validation` settings under which `sara check` passes exactly when the structural contract
  "`sara check`" of check passes. The scan scope SHALL be the single deepest directory that
  contains every location of types held by the configuration file. The generated files SHALL
  be committed to the repository, and CI SHALL verify that the committed files do not differ
  from the files regenerated from the configuration file.
specification_ja: |
  mitodoke は、適用先の製品の model.yaml と sara.toml を設定ファイルから生成しなければならない。
  生成する sara.toml は、生成した model.yaml を指す `model_schema`、mitodoke の走査の範囲を持つ
  `repositories.paths`、`sara check` の合否が check の構造の契約「`sara check`」の合否と同じになる
  `validation` の設定だけを持たなければならない。走査の範囲は、設定ファイルが持つ型ごとの置き場所の
  すべてを含む最も深いディレクトリ 1 つでなければならない。
  生成物はリポジトリにコミットしなければならず、CI は、コミットした生成物と、設定ファイルから
  生成し直した結果との間に差分が無いことを確かめなければならない。
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:29+09:00"
---
# model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる

## 仕様

mitodoke は、適用先の製品の model.yaml と sara.toml を、設定ファイルから生成する。生成物は
コミットし、設定ファイルから生成し直した結果と差分が無いことを CI で確かめる。

生成する sara.toml は、次の 3 つだけを持つ。

- 生成した model.yaml を指す `model_schema`
- mitodoke の走査の範囲を持つ `repositories.paths`。走査の範囲は、設定ファイルが持つ型ごとの置き場所の
  すべてを含む最も深いディレクトリ 1 つである
- `sara check` の合否が、`check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定

## 出典

根拠の決定は次の ADR が持つ。

- [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](../adr/model-generated-from-config.md)
- [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](../adr/config-file-mitodoke-yaml.md)
- [生成する sara.toml は、model.yaml の場所・走査の範囲・check と合否が揃う検証の設定の 3 つだけを持つ](../adr/sara-toml-holds-model-scan-scope-and-validation.md)
- [走査の範囲は、型ごとの置き場所のすべてを含む最も深いディレクトリ 1 つにする](../adr/scan-scope-is-common-parent-of-type-locations.md)
