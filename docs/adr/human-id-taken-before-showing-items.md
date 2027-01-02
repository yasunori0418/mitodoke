---
id: "ADR-548e3d35-1d7b-409d-917e-c27f0c0c6b6e"
type: adr
name: "人の識別子は、端末からの実行であることを確かめたあと、item を表示する前に取る"
description: "verify は、端末からの実行であることを確かめたあと、item を表示する前に人の識別子を取り、不正なら item を表示せずに終わる。"
section: commands
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
references:
  - "ADR-f314f58d-3de1-43af-ac8d-4409b1611d6d"
  - "ADR-5475649a-5578-4ccf-82ac-e878d5c37b57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:12+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:10+09:00"
---
# 人の識別子は、端末からの実行であることを確かめたあと、item を表示する前に取る

- ステータス: stable
- 日付: 2026-12-09
- 関連: [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md), [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../requirements/human-id-command.md)
は、`verify` が「端末での確認のあと」に識別子のコマンドを実行すると定める。「端末での確認」は、人が確認を
入力することとも、端末からの実行かどうかを判定することとも読める。前者と読むと、item を表示したあとで識別子を取る
ことになる。
[人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md)
も、同じ「端末での確認のあと」を決定に持つ。

写した契約テストは、識別子が不正なときに item を 1 つも表示せず、何も書かずに exit code 2 で終わることを期待する。
[verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md)
は、「確認」を端末かどうかの判定の意味でも使っている。

## 決定

`verify` は、端末からの実行であることを確かめたあと、item を表示する前に人の識別子を取る。「端末での確認」は、
端末からの実行かどうかの判定を指す。識別子が不正なときやコマンドが失敗したときは、item を表示せず、何も書かずに
exit code 2 で終わる。

識別子の取り方と拒む規則は
[人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md)
のまま変えない。この ADR はその決定を置き換えない。

## 根拠

- 表示の前に拒めば、人が item を読んだあとで記録できないと分かる無駄が無い
- [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md) の「確認」の使い方と合う

## 棄却した代替案

### 「端末での確認」を明確にするだけで、表示の前かどうかは定めない

受け入れテストの「何も表示しない」の期待の出どころが要件に残らない。

### 人の確認の入力のあとに識別子を取る

人がすべての item を読んで記録を選んだあとに拒むことになり、確認の手間が無駄になる。
