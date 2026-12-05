---
id: "ADR-decdc2dc-33f4-4652-a5dd-d18a530bcd38"
type: adr
name: "外す理由が空の除外の設定は、不正な設定として拒む"
description: "テスト資産を一覧の対象から外す設定のうち、外す理由が空のものは、不正な設定として exit 2 で拒む。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:41+09:00"
---
# 外す理由が空の除外の設定は、不正な設定として拒む

- ステータス: stable
- 日付: 2026-12-04
- 関連: [テスト資産の列挙は内蔵せず、設定のコマンドかコミットしたファイルから読む](test-assets-listed-by-configured-sources.md), [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

設定には、テスト資産の一覧の対象から外す資産を、外す理由とともに書ける。外す理由が空の設定の扱いは
決めていなかった。

## 決定

外す理由が空の除外の設定は、不正な設定として拒む（exit code 2）。

## 根拠

外す理由が空かどうかは、一覧も test_case も読まずに、設定だけで判定できる。設定だけで判定できる誤りは、
ほかの不正な設定と同じく、設定を読むときに拒む。

## 棄却した代替案

### 外す理由が空の設定を、報告の強さにする

写した契約テストの期待（失敗）と食い違う。

### 設定の誤りを、`check` の構造の契約の違反（1）として報告する

不正な設定の全般について退けた案である。設定は文書の item でない。`model` や `index` では表せない。
