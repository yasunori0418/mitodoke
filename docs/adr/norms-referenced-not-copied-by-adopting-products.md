---
id: "ADR-9088da62-8b1f-4cc2-9b41-dab4b91f4383"
type: adr
name: "適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する"
description: "mitodoke の文書管理の規範は、init を含むどの手段でも適用先の製品のグラフへ複製せず、適用先の製品は mitodoke の文書として参照する。"
section: product-scope
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
supersedes:
  - "ADR-d252b2c6-d54a-40a7-9d0b-3658b333d1dc"
  - "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:28:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:54+09:00"
---
# 適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する

- ステータス: stable
- 日付: 2026-12-20
- 関連: [mitodoke のリポジトリ自身を mitodoke で管理し、規範と文書管理の決定をその item として持つ](own-repository-managed-by-mitodoke.md), [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md), [init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない](../requirements/init-creates-config-file-only.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。規範は mitodoke のリポジトリ自身で管理し、適用先は写さず参照する ADR の「決定」節のうち、適用先の製品が規範を写さずに参照する決定と、init は初期の mitodoke.yaml だけを作り、置き場所のディレクトリ・規範・model.yaml と sara.toml は作らない ADR の「決定」節のうち、規範を適用先の製品へ複製しない決定を書き直した

## 背景

文書管理の規範は、mitodoke のリポジトリの quality item として持つ。適用先の製品が、この規範をどう使うかを決める必要がある。

sara の走査対象（`sara.toml` の `repositories.paths`）は複数のディレクトリを持てる。ただし、別のリポジトリの item を ID で
指すには、そのディレクトリを走査対象に加える必要がある。加えなければ、参照先の無い ID として扱われる。

## 決定

適用先の製品は、規範を自分のグラフへ写さず、mitodoke の文書として参照する。mitodoke は、`init` を含むどの手段でも、
規範を適用先の製品へ複製しない。

適用先の製品の走査対象に mitodoke の規範のディレクトリを加え、ID で参照する形は、後から加えられる。この形は試していない。

## 根拠

規範を適用先の製品へ複製すると、mitodoke の版を上げたときに、適用先の写しが古いまま残る。

適用先の製品のグラフが規範の item を持たなくても、規範のうち機械で確かめられるものは CLI の検査が確かめ、残りは
mitodoke の文書として読まれる。

## 棄却した代替案

### 規範を雛形の item として配り、初期化のコマンドで適用先の製品のグラフへ複製する

mitodoke の版を上げたときに、適用先の写しが古いまま残る。
