---
id: "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
type: adr
name: "init は初期の mitodoke.yaml だけを作り、置き場所のディレクトリ・規範・model.yaml と sara.toml は作らない"
description: "mitodoke init は初期の mitodoke.yaml だけを作り、型ごとの置き場所のディレクトリは new に作らせ、書く先にすでにあるものは上書きせず、文書管理の規範は複製せず、model.yaml と sara.toml は model に生成させる。"
section: commands
status: deprecated
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
supersedes:
  - "ADR-80d1238a-f2ba-4c39-8213-22263a92d91a"
references:
  - "ADR-7f129590-f719-42a9-b50e-8f94392dcfb8"
  - "ADR-d252b2c6-d54a-40a7-9d0b-3658b333d1dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:20+09:00"
---
# init は初期の mitodoke.yaml だけを作り、置き場所のディレクトリ・規範・model.yaml と sara.toml は作らない

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `mitodoke init` は、初期の `mitodoke.yaml` だけを作る → [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md)
> - 型ごとの置き場所のディレクトリは作らない → [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md)
> - ディレクトリは `new` が起票のときに作る → `index` も一覧を書くときに作る決定に変えて [new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](new-creates-missing-location-directory.md)、[走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](missing-scan-root-loaded-as-no-items.md)
> - 書く先にすでにあるものは上書きしない → 書く先にファイル・ディレクトリ・シンボリックリンクのどれかがあれば、何も書かずに拒む決定に変えて [init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](init-writes-config-path-and-refuses-existing-entry.md)
> - 文書管理の規範は、適用先の製品へ複製しない → [適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md)
> - model.yaml と `sara.toml` は `init` では作らない → [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md)
> - model.yaml と `sara.toml` は `model` が生成する → [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md)、[model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする](generated-model-files-written-beside-config.md)

- ステータス: deprecated
- 日付: 2026-12-15
- 関連: [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する](subcommands-split-ten-ways-with-init-creating-config.md), [new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](new-creates-missing-location-directory.md), [規範は mitodoke のリポジトリ自身で管理し、適用先は写さず参照する](norms-kept-in-own-repository.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定。init は初期の mitodoke.yaml と型ごとの置き場所のディレクトリを作り、規範は複製しないの ADR を書き直した

## 背景

`init` は、初期の `mitodoke.yaml` と、設定が型ごとに持つ置き場所のディレクトリを作ると決めていた。雛形の置き場所は利用者が選んだ値ではないので、設定を書き換える前にディレクトリができると、使わないディレクトリを消す手間が残る。`new` は、照合を通った置き場所のディレクトリが無ければ作って起票すると決めている。

## 決定

`mitodoke init` は、初期の `mitodoke.yaml` だけを作る。

- 型ごとの置き場所のディレクトリは作らない。ディレクトリは `new` が起票のときに作る
- 書く先にすでにあるものは上書きしない
- mitodoke の文書管理の規範は、適用先の製品へ複製しない
- model.yaml と `sara.toml` は `init` では作らず、`model` が生成する

## 根拠

雛形の置き場所は利用者が選んだ値ではない。書き換える前にディレクトリを作ると、消す手間が残る。置き場所のディレクトリを作る働きは `new` が持つので、`init` にも持たせると同じ働きの手段が 2 つになる。すでにある `mitodoke.yaml` は利用者が書き換えた設定で、上書きすると失われる。規範を複製すると、mitodoke の版を上げたときに写しが古いまま残る。model.yaml と `sara.toml` を `init` も作ると、同じ生成を 2 つのサブコマンドが持つことになる。

## 棄却した代替案

### 初期の mitodoke.yaml と型ごとの置き場所のディレクトリを作る

設定の値を決めていないのに、雛形の置き場所のディレクトリが作られる。

### 置き場所のディレクトリを作らず、設定がある状態で足りないディレクトリを作る手段を別に加える

`new` と同じ働きの手段が 2 つになる。

### 規範を雛形の item として、初期化のコマンドで適用先の製品へ複製する

mitodoke の版を上げたときに、適用先の写しが古いまま残る。

### init が model.yaml と sara.toml も作る

同じ生成を `init` と `model` の 2 つのサブコマンドが持つことになる。
