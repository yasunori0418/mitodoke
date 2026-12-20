---
id: "ADR-b43747a6-7a98-4366-92e9-1c8fa22f6eda"
type: adr
name: "index.md には型の置き場所の直下にある item だけを並べ、直下に無い item はどの index.md にも載せない"
description: "index.md には、その型の置き場所の直下にある item と、区分のディレクトリの直下にあるテストの item だけを並べ、直下に無い item は止めずにどの index.md にも載せない。"
section: doc-layout
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
  - "DSG-db8bc56e-f98f-41c5-94f7-1eaeebdbc55b"
references:
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-f900c722-23d9-4dcb-8407-97b4eb98b92a"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:54+09:00"
---
# index.md には型の置き場所の直下にある item だけを並べ、直下に無い item はどの index.md にも載せない

- ステータス: stable
- 日付: 2026-12-19
- 関連: [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](type-location-match-is-structural-contract.md), [index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

型と置き場所の一致は構造の契約で、違反は `check` が報告する。構造の契約の「`sara check`」の項目の違反では、
`index` を止めないと決めている。型の置き場所の下のサブディレクトリにある item など、置き場所の直下に無い item を
どの `index.md` に載せるかは決めていなかった。

## 決定

`index.md` には、その型の置き場所の直下にある item だけを並べる。

- テストの item は、区分のディレクトリの直下にあるものだけを並べる
- 直下に無い item は、どの `index.md` にも載せない。`index` は止めない

## 根拠

置き場所の直下に無い item は、`check` が型と置き場所の一致の違反として見つける。`index` は違反を判定せずに済み、
構造の契約の違反で `index` を止めないという決定とも揃う。

## 棄却した代替案

### exit code 2 で止める

`check` と同じ判定を `index` にも持つことになり、構造の契約の違反で `index` を止めないとした決定と食い違う。
