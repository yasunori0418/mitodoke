---
id: "ADR-67f9ad73-ac1e-4e30-bc6f-57d396142ed5"
type: adr
name: "verify は verified の末尾に要素を足すだけで、ほかのキーと generated を変えない"
description: "verify は、人の確認を verified のリストの末尾に要素を 1 つ足して書き、既存の要素と、generated を含むほかのキーを変えない。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
references:
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
  - "ADR-118fc416-3137-43b9-ab5b-49899dd4b2dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:35:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:28+09:00"
---
# verify は verified の末尾に要素を足すだけで、ほかのキーと generated を変えない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [item に生成者・確認の記録・期限のフィールドを持たせる](generated-verified-stale-after-fields.md), [verify は、端末で人が確認を入力したときだけ確認の記録を書く](verify-records-human-only-from-terminal.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
は、人の確認を item の `verified` に書くと定める。記録で既存の要素とほかのキーを保つことは、要件にも ADR にも文として
無く、test_condition と risk にだけある。

[item に生成者・確認の記録・期限のフィールドを持たせる](generated-verified-stale-after-fields.md)
は、`generated` を frontmatter だけの変更や改名では動かさないと決めている。

## 決定

- `verified` への記録は、`verified` のリストの末尾に要素を 1 つ足すだけとし、既存の要素と、ほかのキーは変えない
- `generated` も変えない
- `verified` を持たない item には、`verified` のリストを加えて要素を書く

`generated` を変えない点は、
[item に生成者・確認の記録・期限のフィールドを持たせる](generated-verified-stale-after-fields.md)
の決定による。この ADR は、既存の要素とほかのキーを保つ点を決める。

## 根拠

既存の要素を変えると、過去の人の確認の記録が失われる。人の確認の記録は frontmatter だけの変更なので、
`generated` は動かさない。`generated.at` を動かすと、記録した item の下流が再確認待ちになる。

## 棄却した代替案

検討の記録に、この決定と比べた別案は無い。
