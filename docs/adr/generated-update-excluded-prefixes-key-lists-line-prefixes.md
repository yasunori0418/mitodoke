---
id: "ADR-f92d84a0-a31b-4a27-b61c-cc8f0b60a34a"
type: adr
name: "更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む"
description: "generated の更新漏れの比較で除く行の先頭の文字列を、設定のトップレベルのキー generated_update_excluded_prefixes の列に書き、長さ 0 の文字列と同じ文字列の重なりを不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-78303c64-c0db-43c7-aa6a-ed7c4f9a3b3c"
  - "ADR-df8a7f64-2b0e-44a0-8f89-b07065fdb1b2"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:51+09:00"
---
# 更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む

- ステータス: stable
- 日付: 2026-12-30
- 関連: [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md), [設定ファイルは入力 1 つにトップレベルのキーを 1 つ置いて英語のスネークケースで名付け、キーの一覧は設計が持つ](config-top-level-key-list-held-by-design.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

generated の更新漏れの比較で、固定で除く行のほかに除く行は、設定に行の先頭の文字列の一覧として書くと決めている。設定のキーの
名前、拒む値、文字列の当て方は決まっていなかった。

## 決定

- 一覧は、設定のトップレベルのキー `generated_update_excluded_prefixes` に、文字列の列で書く。キーを省いた設定と空の列は、同じに扱う
- 長さ 0 の文字列と、同じ文字列の重なりは、不正な設定として拒む。空白だけの文字列は受け付ける
- 文字列は、行頭の空白を除かない行の先頭と比べる。コードフェンスの中の行にも当てる

## 根拠

検査しなかったことを記録するキー `generated_update_check_skipped` と語が揃い、何の比較から除くかを名前が表す。

長さ 0 の文字列はどの行の先頭とも一致し、本文の変更がすべて比較から消える。重なりは、書き誤りの跡である。空白だけの文字列は、
字下げした行を除く指定として意味を持つ。

コードフェンスの外に限るのは、見出しと見分けるための H1 の行の規則である。設定の文字列は利用者が選んだ行を指すので、書かれた
ままの行と比べれば、どの行を除くかを設定だけから読める。

## 棄却した代替案

### キーを `update_check_excluded_prefixes` にする

結果のキーと語が揃わず、何の更新の検査かを名前が表さない。

### コードフェンスの中の行には当てない

設定の文字列に、設定に書かれていない限定が加わる。
