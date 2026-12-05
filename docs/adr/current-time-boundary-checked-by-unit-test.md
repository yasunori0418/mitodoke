---
id: "ADR-30ac3a9d-418f-4aa9-aba0-090029ef58ee"
type: adr
name: "現在時刻との境界は、時刻のモジュールの単体のテストで現在時刻を引数で渡して確かめる"
description: "現在時刻と同じ時刻を違反にしない境界は、受け入れテストでなく、時刻を扱うモジュールの単体のテストで現在時刻を引数で渡して確かめる。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
references:
  - "ADR-3144f2ac-7b9c-49df-a723-efed587cb148"
  - "ADR-5797f9d8-b199-4abf-909e-9e7ac4579596"
  - "ADR-5b4f881c-da4c-46a2-8f04-fe2ab1c80753"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:06:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:05+09:00"
---
# 現在時刻との境界は、時刻のモジュールの単体のテストで現在時刻を引数で渡して確かめる

- ステータス: stable
- 日付: 2026-12-04
- 関連: [現在時刻と同じ時刻は違反にせず、現在時刻より厳密に後の時刻だけを違反にする](timestamp-equal-to-now-not-a-violation.md), [mitodoke 自身のテストのレベルを、単体のテストと受け入れテストの 2 つにする](two-test-levels-unit-and-acceptance.md), [写した契約テストの期待 141 行のうち 110 行を、受け入れテストに引き継ぐ](acceptance-scope-inherited-from-copied-contract-tests.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[現在時刻と同じ時刻は違反にせず、現在時刻より厳密に後の時刻だけを違反にする](timestamp-equal-to-now-not-a-violation.md)
で、現在時刻と同じ時刻と、それより後の時刻の間に境界ができた。テスト計画は実際の現在時刻に依る期待を受け入れ
テストに引き継がないと決めている（[写した契約テストの期待 141 行のうち 110 行を、受け入れテストに引き継ぐ](acceptance-scope-inherited-from-copied-contract-tests.md)）。
受け入れテストのバイナリは実際の現在時刻で動くので、この境界を受け入れテストで確かめることはできない。

## 決定

現在時刻との境界は、時刻を扱うモジュールの単体のテストで確かめる。テストは現在時刻を引数で渡し、渡した現在時刻と
同じ時刻を違反にせず、それより後の時刻を違反にすることを確かめる。

## 根拠

現在時刻を引数で渡せば、実際の現在時刻に依らずに、同じ時刻とその前後を固定した値で比べられる。OKF のキーの検査が
現在時刻と比べる処理は、時刻を扱う共通のモジュールの 1 か所にあるので、そのモジュールを確かめれば、この境界を
確かめたことになる。

## 棄却した代替案

### 境界を確かめる場所を決めない

受け入れテストでは確かめられないので、どこでも確かめないことになる。
