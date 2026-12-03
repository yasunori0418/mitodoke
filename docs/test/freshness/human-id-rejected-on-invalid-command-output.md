---
id: "TC-6e8fb373-04bd-4145-a18c-19f0ca0fd58a"
type: test_condition
name: "識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる"
description: "識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:43:46+09:00"
---
# 識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる

## 検証のテーマ

[人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../../requirements/human-id-command.md)
の拒む条件で、識別子のコマンドの出力が空・複数行・`"` や `\` を含むか、コマンドが失敗したとき、`verify` が
item に何も書かずにエラーで終わることを確かめる。

拾う失敗の向きは、
[verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く](../../risks/verify-corrupts-item-or-writes-wrong-record.md)
の 2 つめの、不正な出力や失敗したコマンドの出力を `human:<id>` に書く向きである。risk の本文が確かめて
いないとするコマンドの失敗も含める。

## テスト設計

技法は同値分割にする。確かめるのは識別子のコマンドの結果という 1 つの入力の扱いで、受け付ける 1 つの
class と拒む 5 つの class に分かれるので、class ごとに test_case を起こせば足りる。

因子の class は要件の仕様の 3 つめの項目から取った。要件が挙げる「改行を含む」出力は、複数行の出力の
class で扱う。末尾に改行が 1 つだけ付いた出力を受け付けるかは要件が決めていないので、この class の
test_case には 2 行以上の出力を選び、受け付ける class の test_case には末尾に改行の無い 1 行を選ぶ。
