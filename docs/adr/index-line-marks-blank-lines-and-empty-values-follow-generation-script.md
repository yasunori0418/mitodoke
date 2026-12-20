---
id: "ADR-9f8253a7-7f1f-462a-806e-78b884f16eac"
type: adr
name: "index.md の行の記号と空行、空の description と別言語の名前を、生成のスクリプトの出力に合わせる"
description: "index.md の 1 行の記号と題・見出し・行のあいだの空行、空白だけの description と description の改行、空の別言語の名前の扱いを、index.md の生成のスクリプトの出力と同じにする。"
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
  - "ADR-75d3a9fe-9457-4b16-aadc-49736a71d77b"
  - "ADR-66d47608-df88-44ff-9b51-511fb8680445"
  - "ADR-affbedf9-d769-4554-ae5f-86cbf732bb39"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:42+09:00"
---
# index.md の行の記号と空行、空の description と別言語の名前を、生成のスクリプトの出力に合わせる

- ステータス: stable
- 日付: 2026-12-19
- 関連: [index.md の行はリンク文字列の角括弧をエスケープし、説明が無ければ説明の部分を省く](index-line-escapes-brackets-and-omits-missing-description.md), [用語のリンク文字列には、設定で選んだ言語ごとの名前を設定の順に添える](term-index-link-shows-configured-language-names.md), [OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](okf-index-generated-and-mismatch-warned-in-ci.md), [index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md) は、`index.md` の 1 行の中身（リンク文字列・説明・`status`）を
定めるが、行の先頭の記号、リンク先の書き方、題・節の見出し・行のあいだの空行は定めていない。空白だけの
`description`、`description` の中の改行、空の文字列の別言語の名前の扱いも決めていなかった。写した契約テストは、`index.md` の生成のスクリプトが出した `index.md` の中身を期待している。

## 決定

`index.md` の書式の細部は、`index.md` の生成のスクリプトの出力に合わせる。

- 行は `* [<リンク文字列>](./<ファイル名>)` の形にする。題・節の見出し・行のあいだの空行もスクリプトと同じにする
- `description` が空の文字列か空白だけの item は、`description` を持たないものとして本文の段落で代用する
- `description` の中の改行は、空白 1 つに畳む
- 用語の別言語の名前が空の文字列のときは、値を持たないものとして飛ばす

## 根拠

生成のスクリプトの出力に合わせれば、既にある `index.md` と写した契約テストの期待をそのまま使え、生成し直しても
書式の差が出ない。

## 棄却した代替案

### 個別に決める

変えたいものが挙がらなかった。
