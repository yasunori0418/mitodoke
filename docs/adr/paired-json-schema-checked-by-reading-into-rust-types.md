---
id: "ADR-3195431b-9b50-4ed0-aeaa-174ca293a305"
type: adr
name: "対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる"
description: "対の JSON が Schema に合うかは、JSON Schema の検証器を使わずに Rust の型で読んで確かめ、Schema が拒む形をすべて拒み、同じキーが 2 回ある JSON と整数の書き方でない strength も拒む。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
references:
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:48+09:00"
---
# 対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

[テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md) は、対の JSON の形を 1 つの JSON Schema で定める。`check` がこの Schema への適合を
どう確かめるかは決まっていなかった。Rust の型を serde の derive だけで読むと、Schema が拒む形の一部を受け付ける。

## 決定

対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる。依存する crate は増やさない。

- Schema が拒む形は、どれも拒む。derive だけでは受け付ける、オブジェクトを配列で書いた JSON、`guard` の null、選択肢の値を
  対応で書いた JSON（`"Y"` と書く所を `{"Y": null}` と書く）も拒む
- 同じキーが 2 回ある JSON は、規則の条件（`when`）の中を含めて拒む
- `strength` は整数の書き方だけを受け付け、`2.0` を拒む

拒んだ JSON は、「Schema に合わない」の違反として報告する。

## 根拠

型で読めば、確かめた結果がそのまま Rust の値になる。

Schema より厳しくなるのは、同じキーが 2 回ある JSON と `2.0` の 2 点だけである。同じキーが 2 回ある JSON を受け付けると、
片方の値が何も知らせずに捨てられる。`strength` は 2 以上の整数と決まっている。
どちらも [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md) が定めるキーと値の決定を変えないので、その ADR は置き換えない。

同じキーが 2 回ある JSON は、JSON の構文としては読める。「Schema に合わない」に数えれば、構文の誤りを探さずに済む。

## 棄却した代替案

### JSON Schema の検証器の crate を組み込む

crate が 30 個増え、Schema のファイルを nix のビルドに入れる変更も要る。

### JSON を型の無い値で読み、手で調べる

6 つの技法の規則をすべて書き下すことになり、型が残らない。

### 選択肢の値を対応で書いた JSON を受け付ける

Schema より緩い読み方が残る。

### 規則の条件の中だけ、同じキーが 2 回ある JSON を受け付ける

片方の条件が何も知らせずに捨てられる。

### 同じキーが 2 回ある JSON を、JSON として読めないファイルとして報告する

構文としては読めるので、構文の誤りを探しても見つからない。
