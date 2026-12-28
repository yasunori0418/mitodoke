---
id: "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
type: requirement
name: "model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる"
description: "model.yaml と sara.toml は設定ファイルから生成してコミットし、生成し直した結果との差分が無いことを CI で確かめる。"
section: model-config
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:57:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:22+09:00"
---
# model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる

## 仕様

mitodoke は、適用先の製品の model.yaml と sara.toml を、設定ファイルから生成する。生成物は
コミットし、設定ファイルから生成し直した結果と差分が無いことを CI で確かめる。生成物は、設定ファイルのある
ディレクトリの直下に `model.yaml` と `sara.toml` の名前で書き、生成物の中のパスはそのディレクトリからの相対パスに
する。ドキュメントグラフを読むサブコマンドは、コミットした生成物を読まず、組み込みの定義と設定から組み立てた
モデルを使う。コミットした生成物は、mitodoke の外のツールのためのものである。

設定ファイルは、型ごとに `section` の値と、値ごとの見出しを持つ。生成する model.yaml は、その型の
`section` に設定の値だけを許す。値を持たない型には、`section` のフィールドを生成しない。同じ型の中で重なる値、
空の値、空の見出しと、risk の値を書いた設定は、不正な設定として拒む。risk の値はテストの区分の一覧から導く。

生成する sara.toml は、次の 3 つだけを持つ。

- 生成した model.yaml を指す `model_schema`
- mitodoke の走査の範囲を持つ `repositories.paths`。走査の範囲は、設定ファイルが持つ型ごとの置き場所と
  テストの置き場所 `docs/test/` のすべてを含む最も深いディレクトリ 1 つである
- 既定の強さのもとで、`sara check` の合否が、`check` の構造の契約「`sara check`」の合否と同じになる `validation` の設定。
  `strict_mode` は強さの設定に依らず `true` にする。設定で強さを変えたときに、2 つの合否が揃うことは求めない

## 出典

根拠の決定は次の ADR が持つ。

- [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](../adr/model-generated-from-config.md)
- [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](../adr/config-file-mitodoke-yaml.md)
- [model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする](../adr/generated-model-files-written-beside-config.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [生成する sara.toml は、model.yaml の場所・走査の範囲・既定の強さの check と合否が揃う検証の設定の 3 つだけを持つ](../adr/sara-toml-holds-scan-scope-and-validation-matching-default-strengths.md)
- [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](../adr/scan-scope-is-common-parent-of-type-locations-and-test-root.md)
- [section の値と見出しは型ごとに設定し、値を持つ型にだけ必須の section を生成し、risk を書いた設定を拒む](../adr/section-field-generated-only-for-types-with-values.md)
- [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](../adr/type-locations-required-without-defaults-and-not-nested.md)
