---
id: "ADR-7f32ed8a-2882-42e1-a378-91651c563b78"
type: adr
name: "誤りの文は、それだけで診断の 1 行になる文にする"
description: "誤りの Display の文をそれだけで診断の 1 行になる文にし、入れ子の variant は下の層の文をそのまま出し、io::Error を持つ variant は原因の文を含め、文字列の原因を持つ既存の variant の文は原則として変えない。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
references:
  - "ADR-83727447-1044-4198-965f-8b1f42f31698"
  - "ADR-c40b2700-401d-4a80-b01a-7841fd8ff37c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-15T01:56:37+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:19+09:00"
---
# 誤りの文は、それだけで診断の 1 行になる文にする

- ステータス: stable
- 日付: 2026-12-15
- 関連: [text 出力の見出しと診断の文を英語に固定する](text-output-and-diagnostics-in-english.md), [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](input-error-diagnostics-name-the-cause.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

入力や環境の誤りで終えるときの診断の文は英語にし、原因になった入力を名指すと決めている。自分の誤りの型を入れ子で持つと
決めたので、上の層の誤りの文に、下の層の誤りの文と原因の文をどう出すかが残る。

## 決定

誤りの文は次の 4 つの規則で書く。

- `Display` の文は、それだけで診断の 1 行になる文にする
- 自分の誤りを入れ子で持つ variant は `#[error(transparent)]` にし、下の層の文をそのまま出す
- `io::Error` を `#[source]` で持つ variant は、文の中にも原因の文を含める
- 文字列の原因を持つ既存の variant の文は変えない

例外として、frontmatter の区切りの切り出しで sara-core がほかの誤りを返したときの文は、切り出しの失敗であることを示す
前半を下の層の variant の文へ移す。上の層が下の層の文をそのまま出しても、利用者に見える文は入れ子にする前と変わらない。

## 根拠

文がそれだけで診断になれば、誤りの文を使う箇所（診断、読み飛ばしの理由、テスト）は `to_string()` を呼ぶだけで済み、原
因を辿ってつなぐ処理が要らない。入れ子の variant を transparent にすれば、上の層で文を書き直さずに下の層の文が出る。
`io::Error` の原因の文は、文に含めないと診断から消える。

文字列の原因を持つ variant の文を変えなければ、今の診断の文と、それを期待に使うテストが変わらない。

## 棄却した代替案

### `Display` に原因の文を含めず、診断を出す処理が `source()` を辿って `: ` でつなぐ

`to_string()` を使うすべての箇所（診断、読み飛ばしの理由、テスト）で、つなぐ処理を呼ぶ必要が生じる。
