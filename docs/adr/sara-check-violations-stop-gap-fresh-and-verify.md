---
id: "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
type: adr
name: "構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える"
description: "ドキュメントグラフが構造の契約の sara check の項目に違反しているとき、gap・fresh・verify は処理を始めずに exit code 2 で終え、この扱いを強さの設定の対象にしない。check は違反を item で報告し、new・index・matrix・export は止めない。"
section: inspection
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:55+09:00"
---
# 構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える

- ステータス: stable
- 日付: 2026-12-09
- 関連: [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

構造の契約の列挙の最初の項目は「`sara check`」で、壊れた参照、strict の接続漏れ、`solution` の `stale_after` の
欠けなどの違反を含む。`check` は、この項目の違反をほかの構造の契約の違反と同じく item で報告する。

一方、ドキュメントグラフを読むほかのサブコマンドが、この項目に違反したグラフをどう扱うかは決めていなかった。
読み飛ばしについては、[読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md) が、検査ではなく読み込みの前提として扱い、グラフを読むほかのサブコマンドを
止めると決めている。写した契約テストは、壊れた参照を持つグラフで `gap`・`fresh`・`verify` が何も出さずに
exit code 2 で終わることを期待している。

## 決定

ドキュメントグラフが構造の契約の「`sara check`」の項目に違反しているとき、`gap`・`fresh`・`verify` は、
処理を始めずに、入力の誤りとして exit code 2 で終える。

- この項目のどの違反でも止める。壊れた参照のほか、接続漏れと `solution` の `stale_after` の欠けでも止める
- この扱いは読み込みの前提で、強さの設定の対象にしない。`check` でこの項目を報告に下げても、3 つの
  サブコマンドは止まる
- `check` は、今のとおり、この違反を構造の契約の違反として item で報告する（既定で exit code 1）
- `new`・`index`・`matrix`・`export` は、この違反では止めない

## 根拠

壊れた参照を持つグラフは辺が欠けていて、relation をたどる `gap`・`fresh`・`verify` は欠けた結果を出す。
`gap` と `fresh` だけを見た人は、欠けた結果を該当なしと読む。読み飛ばしで止める理由と同じである。

接続漏れと `stale_after` の欠けでも止めるのは、上流を持たない item が報告から抜けることに、止めなければ
気づけないためである。この帰結として、上流への relation をまだ書いていない item（起票した直後など）が
あるあいだ、3 つのサブコマンドは exit code 2 で止まる。

`new` と `index` は relation をたどらない。関わりの無い item の違反で、起票と一覧の生成を止めない。

## 棄却した代替案

### 止めずに続ける

`gap` と `fresh` だけを見た人は、欠けた結果を該当なしと読む。写した契約テストの期待も読み替えることになる。

### 壊れた参照だけで止める

上流を持たない item が報告から抜けることに気づけない。

### 読み飛ばしと同じ 7 つのサブコマンドで止める

`new` と `index` は relation をたどらない。関わりの無い item の違反で、起票と一覧の生成が止まる。
