---
id: "ADR-cea04aae-7d2e-46b3-8f33-e6d153cf8385"
type: adr
name: "区分の index.md は、テスト条件とテストケースの見出しを item が無くても出す"
description: "区分の index.md は、テスト条件の節とテストケースの節の見出しを、その節に item が無くても出す。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-c158253e-34e3-491b-b4d7-067bc4dceb25"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:26:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:12:46+09:00"
---
# 区分の index.md は、テスト条件とテストケースの見出しを item が無くても出す

- ステータス: stable
- 日付: 2026-12-09
- 関連: [deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

区分の `index.md` は、その区分の test_condition の節と test_case の節を持つ。[deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md) は 2 つの節が
あることを前提にするが、節に item が無いときに見出しを出すかは決めていなかった。

写した契約テストは、区分の `index.md` の 2 つの見出しを、item が無くても出すことを期待している。一方、
`section` の節に分ける型の `index.md` では、item の無い節を出さないことを期待している。

## 決定

区分の `index.md` は、test_condition の節と test_case の節をこの順に持ち、item が無い節も見出しを出す。

## 根拠

区分の `index.md` の 2 つの節は、型ごとに決まった固定の 2 つである。空でも見出しがあれば、「この区分に
テストケースはまだ無い」と読める。設定の値の数だけある `section` の節とは事情が違うので、空の節の扱いを
分ける。見出しを出すかどうかについては、写した契約テストの期待を読み替えずに済む。

## 棄却した代替案

### item の無い節は、区分の `index.md` でも出さない

item の無い節の見出しを含めて区分の `index.md` の全文を比べる、写した契約テストの期待を読み替えることになる。テストケースが無いことが、
見出しの欠けからしか読めない。
