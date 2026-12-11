---
id: "ADR-ff772816-4fab-4c76-aaa5-a25359e0349b"
type: adr
name: "生成する index.md の、設定から導かない固定の文言を英語にする"
description: "生成する index.md のうち設定から導かない 4 つの固定の文言（区分の index.md の 2 つの見出し、末尾の節の見出し、テストの置き場所の index.md の題）を英語に固定する。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-83727447-1044-4198-965f-8b1f42f31698"
  - "ADR-c158253e-34e3-491b-b4d7-067bc4dceb25"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:26:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:08+09:00"
---
# 生成する index.md の、設定から導かない固定の文言を英語にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [text 出力の見出しと診断の文を英語に固定する](text-output-and-diagnostics-in-english.md), [deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

生成する `index.md` の見出しの多くは、設定から導く。型の `index.md` の題は置き場所の表から、区分の
`index.md` の題は区分の一覧から、`section` の節の見出しは型ごとの設定から導く。設定から導かない固定の
文言は 4 つある。区分の `index.md` の test_condition と test_case の節の見出し、有効でない item をまとめる
末尾の節の見出し、テストの置き場所の `index.md` の題である。

写した契約テストは、これらを日本語の文言の全文の一致で期待している。[text 出力の見出しと診断の文を英語に固定する](text-output-and-diagnostics-in-english.md) は既定の text 出力の
見出しと診断の文を英語にすると決めているが、生成するファイルの中身がこの text 出力に当たるかは書いていない。

## 決定

生成する `index.md` の、設定から導かない 4 つの固定の文言を英語に固定する。

- 区分の `index.md` の見出しは ``## Test conditions (`test_condition`)`` と ``## Test cases (`test_case`)``
- 末尾の節の見出しは ``## Inactive items (`deprecated`)``
- テストの置き場所の `index.md` の題は `Test conditions and test cases`

写した契約テストの日本語の文言の期待は、英語の文言に読み替える。

## 根拠

製品は言語を切り替える仕組みを持たず、利用者に見せる固定の文言を英語にする既存の決定と揃う。型・区分・節の
見出しは設定から導くので、利用者の言語で書きたい部分は設定で書ける。

末尾の節を「廃止」の意味の語で呼ばないのは、[deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md) と同じ理由による。`deprecated` は置き換えられた
決定のほかに、棄却した提案も含む。

この決定の裏側として、設定の見出しを英語以外で書いた製品では、1 つの `index.md` に設定の言語の見出しと英語の見出しが混ざる。

## 棄却した代替案

### 日本語の文言に固定する

英語で使う適用先の製品にも、日本語の見出しが出る。

### 4 つの文言を設定に持たせる

設定の項目が 4 つ増え、写した契約テストにも一次の文書にも無い挙動を加える。
