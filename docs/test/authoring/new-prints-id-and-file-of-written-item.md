---
id: "TC-5edde429-3676-482f-8c8a-e2880ca0a4e5"
type: test_condition
name: "new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す"
description: "new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
  - "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:46+09:00"
---

# new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す

## 検証のテーマ

`new` が新しい item の ID を型の ID の書式に従って採番することを確かめる。組み込みの型では型の prefix と UUIDv4 の組になり、
`adr` でも連番を使わない。連番の書式の型では、その型の書式に合う既存の ID の最大の番号の次になる。`--id` で ID を指定した起票ではその ID を書き、
採番した ID と指定した ID のどちらでも、ほかのファイル（ほかの型の item を含む）が既に持つ ID なら起票を拒む。ID の形でない `--id` の値も拒む。
`--json` の無い実行で起票に成功したときに、標準出力に `id:` と `file:` の 2 行だけをこの順に出し、`id:` の値が書いた
item の frontmatter の `id` と同じで、`file:` の値が書いたファイルの、置き場所の引数を畳んだ形のパスであることも確かめる。規則は
[new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../../requirements/new-prints-id-and-file.md) が定める。

拾う失敗の向きは、[new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る](../../risks/new-writes-wrong-item-or-output-lines.md) のうち、ID の形か連番の番号を誤る向き、`id:` と `file:` の行を出さないかこの順で出さないか、2 行のほかの行を出す向き、
`id:` と `file:` の値が書いた item と食い違う向き、`--id` で指定した ID と違う ID を書く向きと、[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](../../risks/new-accepts-wrong-location-or-missing-description.md)
のうち、ほかのファイルが既に持つ ID で起票する向きと、使えない値（ID の形でない `--id` の値）を持つ起票を受け付ける向きである。

## テスト設計

ID の採番と 2 行の出力は型によって分かれうるので、型を因子にして equivalence_partitioning を選んだ。要件が
`adr` も同じ形で採番すると名指すので、`adr` とほかの型を別のクラスにした。連番の書式の型は、既存の item から番号を
決めるので別のクラスにし、その型の書式に合う ID を持つ item を置いて、最大の番号の次になることを確かめる。
`file:` の値は置き場所の引数の綴りによって畳むかが分かれうるので、置き場所の引数の綴りも因子にし、型ごとの置き場所と同じ綴りと、末尾の `/` か `./` を付けた綴りを
クラスにした。ID の出どころは、採番と `--id` の指定で書く ID が分かれ、どちらでもほかのファイルが持つ ID は拒むので、因子にした。
ほかのファイルが持つ ID は無効のクラスにし、連番の書式の型の採番した番号をほかの型の item が持つ場合と、指定した ID を既存の
item が持つ場合から選ぶ。`--id` の値が ID の形（英数字・`-`・`_`）でない場合も、ID を書く前に拒むので無効のクラスにした。ほかのクラスは起票を受け付ける入力なので、有効のクラスにした。
