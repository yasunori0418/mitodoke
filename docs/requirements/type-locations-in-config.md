---
id: "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
type: requirement
name: "item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない"
description: "設定に型ごとの置き場所を持ち、item の型と置き場所の一致を構造の契約として確かめ、index の見出しも同じ表から決める。"
section: model-config
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:42:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:20+09:00"
---
# item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない

## 仕様

- 設定ファイルは、独自の型を含む型ごとの置き場所を持つ
- test_condition と test_case を除く組み込みの型の置き場所は必須で、既定の置き場所は持たない。独自の型の
  置き場所は任意である
- 置き場所は、設定ファイルのあるディレクトリからの相対パスで書く。空のパス、絶対パス、`..` を含むパス、
  2 つの型で同じになるパス、テストの置き場所 `docs/test/` かその下になるパス、空の題を持つ設定と、
  test_condition か test_case の置き場所を書いた設定は、不正な設定として拒む
- ある型の置き場所が、別の型の置き場所かテストの置き場所 `docs/test/` の親になる設定は、不正な設定として拒む
- item の置き場所が、その型に設定した置き場所と一致することを、構造の契約として確かめる。
  置き場所の直下にある item だけを一致とする。置き場所の下のサブディレクトリにある item は違反になる。
  `docs/test/` の外に置いた test_case も、この一致で見つける
- 置き場所を設定に持たない独自の型の item は、ほかの型の置き場所かその下、`docs/test/` かその下にあれば違反にし、それ以外の
  場所にあれば違反にしない。`new` がこの型の起票を拒む規則と同じである
- 型ごとの index の見出しも、同じ置き場所の表から決める
- 走査の範囲（mitodoke が読むディレクトリ）も、同じ置き場所の表から導く。型ごとの置き場所とテストの置き場所
  `docs/test/` のすべてを含む最も深いディレクトリ 1 つを読み、設定に走査の範囲のための別の項目は設けない。共通の親を読むので、
  その下にある、どの型の置き場所でもないディレクトリに置いた item も読まれる。置き場所を持つ型の item なら、
  上の一致の確かめで不一致として見つかる

test_condition と test_case を置く区分のディレクトリは、
[テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](test-categories-from-config.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](../adr/type-location-match-is-structural-contract.md)
- [置き場所を設定に持たない独自の型の item は、new が拒む場所にあるときだけ置き場所の違反にする](../adr/custom-types-without-location-checked-by-new-location-rule.md)
- [走査の範囲は、型ごとの置き場所とテストの置き場所のすべてを含む最も深いディレクトリ 1 つにする](../adr/scan-scope-is-common-parent-of-type-locations-and-test-root.md)
- [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](../adr/type-locations-required-without-defaults-and-not-nested.md)
