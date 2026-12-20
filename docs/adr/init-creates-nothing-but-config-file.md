---
id: "ADR-49e87592-a68c-4077-9b47-0a0231c494f6"
type: adr
name: "init は初期の mitodoke.yaml だけを作る"
description: "mitodoke init は初期の mitodoke.yaml だけを作り、型ごとの置き場所のディレクトリ・model.yaml・sara.toml を作らない。"
section: commands
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
supersedes:
  - "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:33:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:46+09:00"
---
# init は初期の mitodoke.yaml だけを作る

- ステータス: stable
- 日付: 2026-12-20
- 関連: [適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md), [new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](new-creates-missing-location-directory.md), [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](missing-scan-root-loaded-as-no-items.md), [init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](init-writes-config-path-and-refuses-existing-entry.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), [init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない](../requirements/init-creates-config-file-only.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。init は初期の mitodoke.yaml だけを作り、置き場所のディレクトリ・規範・model.yaml と sara.toml は作らない ADR の「決定」節のうち、初期の mitodoke.yaml だけを作り、置き場所のディレクトリ・model.yaml・sara.toml を作らない決定を書き直した

## 背景

`init` は、適用先の製品に初期の設定ファイルを作るサブコマンドである。設定ファイルのほかに、何を作るかを決める必要がある。
プロジェクトを始めるのに要るほかのファイルとディレクトリは、別のサブコマンドが作ると決めている。

- 置き場所のディレクトリは、`new` が起票のとき（[new は照合を通った置き場所のディレクトリが無ければ作り、拒んだ起票では作らない](new-creates-missing-location-directory.md)）と、
  `index` が一覧を書くとき（[走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](missing-scan-root-loaded-as-no-items.md)）に作る。走査の根がまだ無くても、
  グラフを読むサブコマンドは item の無い読み込みとして進む
- model.yaml と `sara.toml` は、`model` が設定ファイルから生成する（[model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md)、
  [model は model.yaml と sara.toml を設定ファイルのあるディレクトリの直下に書き、中のパスをそこからの相対パスにする](generated-model-files-written-beside-config.md)）

書く先にすでに何かあるときの扱いは、[init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](init-writes-config-path-and-refuses-existing-entry.md) が決めている。

## 決定

`mitodoke init` は、初期の `mitodoke.yaml` だけを作る。型ごとの置き場所のディレクトリ、model.yaml、`sara.toml` は作らない。

文書管理の規範を適用先の製品へ複製しないことは、[適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md) が決める。

## 根拠

雛形の置き場所は利用者が選んだ値ではない。書き換える前にディレクトリを作ると、使わないディレクトリを消す手間が残る。
置き場所のディレクトリを作る働きは `new` と `index` が持つので、`init` にも持たせると同じ働きの手段が増える。model.yaml と
`sara.toml` を `init` も作ると、同じ生成を 2 つのサブコマンドが持つことになる。

## 棄却した代替案

### 初期の mitodoke.yaml と型ごとの置き場所のディレクトリを作る

設定の値を決めていないのに、雛形の置き場所のディレクトリが作られる。

### 置き場所のディレクトリを作らず、設定がある状態で足りないディレクトリを作る手段を別に加える

`new` と `index` と同じ働きの手段が増える。

### init が model.yaml と sara.toml も作る

同じ生成を `init` と `model` の 2 つのサブコマンドが持つことになる。
