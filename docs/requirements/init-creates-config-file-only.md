---
id: "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
type: requirement
name: "init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない"
description: "mitodoke init は、初期の mitodoke.yaml だけを作り、型ごとの置き場所のディレクトリを作らず、書く先にすでにあるものは上書きせずに拒み、文書管理の規範を適用先の製品へ複製しない。"
section: commands
status: stable
derives_from:
  - "UC-a81ec7f7-0fb1-4ada-ae7c-0a20cdc0b074"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:28:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:57:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:58:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:24+09:00"
---
# init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない

## 仕様

- `mitodoke init` は、初期の `mitodoke.yaml` だけを作る。型ごとの置き場所のディレクトリは作らない
- 書く先は作業ディレクトリの `mitodoke.yaml` にし、`--config` を付けたときはそのパスにする
- 書く先にファイル・ディレクトリ・シンボリックリンクのどれかがすでにあるときは、何も書かずに拒む
- 作った `mitodoke.yaml` は、書き換えずに `model` が読める設定にする
- mitodoke の文書管理の規範は適用先の製品へ複製しない

model.yaml と `sara.toml` の生成は、[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](model-and-sara-toml-generated-from-config.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [init は初期の mitodoke.yaml だけを作る](../adr/init-creates-nothing-but-config-file.md)
- [適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](../adr/norms-referenced-not-copied-by-adopting-products.md)
- [init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む](../adr/init-writes-config-path-and-refuses-existing-entry.md)
- [init の雛形は組み込みの 10 型を docs の下に置き、区分を general の 1 つにし、省けるキーを例のコメントで示す](../adr/init-template-places-builtin-types-under-docs.md)
