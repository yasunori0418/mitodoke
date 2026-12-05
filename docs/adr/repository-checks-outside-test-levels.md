---
id: "ADR-1651caae-3c8a-4718-bab3-0cd0e4e9c8e1"
type: adr
name: "mitodoke 自身のリポジトリのファイルを読む検査は、テストのレベルの外のリポジトリの検査として dev/tests/ に置く"
description: "テストのレベルは単体のテストと受け入れテストの 2 つのままにし、mitodoke 自身のリポジトリのファイルを読む検査はレベルの外のリポジトリの検査として dev/tests/ に置く。test_case の resource はその検査を指す。"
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
  - "ADR-5797f9d8-b199-4abf-909e-9e7ac4579596"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:57:24+09:00"
---
# mitodoke 自身のリポジトリのファイルを読む検査は、テストのレベルの外のリポジトリの検査として dev/tests/ に置く

- ステータス: stable
- 日付: 2026-12-04
- 関連: [mitodoke 自身のテストのレベルを、単体のテストと受け入れテストの 2 つにする](two-test-levels-unit-and-acceptance.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

mitodoke 自身のテストのレベルは、単体のテスト（crate の中のモジュールを確かめる）と受け入れテスト（ビルドした
バイナリを fixture に対して実行する）の 2 つである。test_condition のうち 5 本は、リポジトリのファイルを読んで
確かめる（`Cargo.lock` と flake の input のタグの一致、README の例と `.github/workflows` の比較など）。どちらの
レベルにも当たらず、test_case が指すテスト資産の置き場所が無かった。同じテスト計画は、`term-avoid.sh` を
mitodoke 自身のリポジトリの検査として、すでにレベルの外に置いている。

## 決定

テストのレベルは 2 つのままにする。mitodoke 自身のリポジトリのファイルを読む検査は、レベルの外の「リポジトリの
検査」として `dev/tests/` に置く。この検査で確かめる test_case の `resource` は、その検査を指す。

## 根拠

レベルは CLI を確かめる単位として決めたもので、CLI を実行しない検査はレベルに数えない。`term-avoid.sh` を
レベルの外に置いた今の扱いと揃う。

## 棄却した代替案

### 3 つ目のテストのレベルを立てる

CLI を実行しない検査をレベルに数えると、レベルを CLI を確かめる単位とした決定を覆すことになる。

### 単体のテストでリポジトリのファイルを読む

単体のテストは crate の中のモジュールを確かめると決めてある。`Cargo.lock` や README は crate のモジュールで
ない。
