---
id: "ADR-66929fa6-592d-4abd-8fcb-d46cad085c59"
type: adr
name: "規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない"
description: "規範は item の本文の「## 仕様」節に置き、frontmatter に規範文のフィールドを持たない。節の全体を規範とし、節を書く言語は定めない。"
section: authoring
status: stable
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
justifies:
  - "QA-2f1f2c9b-6150-4aa6-8f93-697da1147cbb"
supersedes:
  - "ADR-a8d24a10-21fd-40bb-a684-8bdf625597ed"
  - "ADR-016ab157-f36d-4c8c-a76d-4f48aabc4e0e"
  - "ADR-96c9e105-7468-46f2-a786-99425fc510c1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T21:33:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:26:34+09:00"
---
# 規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない

- ステータス: stable
- 日付: 2026-12-06
- 関連: [specification は英語で必須にし、ほかの言語は設定で選ぶ](specification-english-required-other-languages-configured.md), [文書運用の規範を 1 主張 1 本の quality の item に持たせる](norms-held-by-one-claim-quality-items.md), [テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md), [規範の文面は検査せず、文章の書式は利用者が選ぶツールに任せる](norm-wording-not-inspected-left-to-adopter-tools.md), GitHub Issue #181
- 起点: issue #181 の grilling（2026-12-06）で確定。specification は英語で必須にし、ほかの言語は設定で選ぶ ADR を、規範の置き場所の決定と用語の別言語の名前の決定に分けて書き直した

## 背景

`requirement`・`quality`・`test_plan` は、規範を frontmatter の `specification`（英語）と
`specification_<言語>` に書き、本文の「## 仕様」節にも書いている。同じ規範を 2 か所に持つと、2 つが
食い違っても見つける手段が無い。frontmatter の規範文にしかない内容を持つ item もある。

sara の RFC2119 のキーワードの検査は、`specification` に語があるかを確かめるだけで、規範の中身は
確かめない。

## 決定

規範は item の本文の「## 仕様」節に置き、frontmatter に規範文のフィールド（`specification`・
`specification_<言語>`）を持たない。

- 「## 仕様」節の全体を規範として扱い、節の中の書き分けは定めない
- 「## 仕様」節を書く言語は定めない

## 根拠

規範を本文の 1 か所に置けば、frontmatter と本文の 2 か所が食い違うことが無くなる。

節の全体を規範として扱えば、人の確認の問いとして節を丸ごと表示する決定と、範囲がそろう。

規範の文面は読まない（[規範の文面は検査せず、文章の書式は利用者が選ぶツールに任せる](norm-wording-not-inspected-left-to-adopter-tools.md)）
ので、節を書く言語を定めても、守られているかを確かめる手段が無い。

## 棄却した代替案

### 「## 仕様」節を英語で必須にする

検査しない文面に必須を課しても、守られているかを確かめられない。既にある仕様節を英語で書き直す
作業も要る。

### 節を書く言語を設定に宣言させる

文面を読まないので、宣言した値を使う処理が無い。

### 規範の文だけを決まった小節に分ける

既にある節の構成を変える作業が要り、確認の問いとして表示する範囲も決め直すことになる。

### 手引きを「## 仕様」節の外の別の節へ移す

どの文が手引きかを item ごとに判断し直すことになる。

### `specification` を英語で残し、RFC2119 のキーワードの検査を続ける

同じ規範を frontmatter と本文の 2 か所に持ち続けることになり、2 つが食い違っても見つける手段が無い。
キーワードの検査が確かめるのは語の有無だけで、規範の中身は確かめない。

### 別言語の規範文（`specification_<言語>`）だけを外す

英語の規範文と本文の二重持ちが残り、上と同じ理由で採らない。
