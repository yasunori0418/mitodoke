---
id: "ADR-0d1bff6d-f08a-42e8-bdc7-b38b80da1cb1"
type: adr
name: "設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く"
description: "設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く。"
section: model-config
status: stable
sources:
  - id: "issue-277"
    resource: "https://github.com/yasunori0418/mitodoke/issues/277"
    title: "設定とモデルの生成（#30）の残り — custom の数値風の値が変わる欠陥と、要件・risk・test_condition の補足"
justifies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
supersedes:
  - "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-17T22:47:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-18T21:23:59+09:00"
---
# 設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く

- ステータス: stable
- 日付: 2026-12-17
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), GitHub Issue #277
- 起点: issue #277 の作業の途中で方針を見直し（2026-12-17）、確定。[設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする](config-notation-follows-embedded-sara-core.md) を書き直した

## 背景

独自の型・relation・フィールドは、sara の model.yaml と同じ書き方で設定ファイルに書く。受け付ける書き方は sara の版によって変わりうるので、どの版の書き方かを決める必要がある。

sara-core は、文字列の欄に書いた引用符の無い数値・真偽値・null を、書かれた文字の文字列として受け付ける。mitodoke はこれを不正な設定として拒むので、sara-core が受け付ける書き方のすべてを書けるとは言えない。

## 決定

設定の書き方の正本は、mitodoke が組み込む版の sara-core が model.yaml として受け付ける書き方とする。そこから、mitodoke の要件が不正な設定と定めた書き方だけを除く。

YAML のアンカーとエイリアスも、その sara-core が受け付けるので含まれる。

## 根拠

[設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md)は、書き方を別に決めて変換しないことを根拠にしている。組み込む sara-core の版を正本にすれば、mitodoke は書き方を自分で列挙せずに済み、組み込む版を上げたときも要件を書き直さずに済む。

除く書き方を要件が定めたものに限れば、利用者は要件だけを読んで、sara の model.yaml と違うところを知ることができる。

## 棄却した代替案

### 書き方を要件に列挙する

sara の版を上げるたびに要件が古くなる。書き方を変換しないという、設定ファイルの書き方を決めた ADR の根拠とも食い違う。

### sara-core が受け付ける書き方を、例外なく受け付ける

文字列の欄の引用符の無い数値・真偽値・null を、YAML の仕様から外れて読むことになり、ほかのツールの解釈と食い違う。
