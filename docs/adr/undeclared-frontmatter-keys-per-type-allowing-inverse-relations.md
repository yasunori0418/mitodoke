---
id: "ADR-19c08c83-6f43-476e-a051-b551b05d727b"
type: adr
name: "宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける"
description: "sara の組み込みのキー、OKF の 4 つのキー、その item の型で宣言されたフィールドと relation、その型を張り先に宣言した relation の逆向きの名前のどれでもない frontmatter のキーを、構造の契約の違反にする。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
supersedes:
  - "ADR-2fd15581-e1fb-4eb0-9549-024bb6b4015a"
references:
  - "ADR-3ce405ab-fc58-4267-98fa-e2197943a48e"
  - "ADR-e0faef6d-5dd6-46a9-a8d8-42d63003ce99"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:08+09:00"
---
# 宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける

- ステータス: stable
- 日付: 2026-12-25
- 関連: [gap は上流と下流のどちらの item に書いた辺も同じに数える](gap-counts-edges-written-from-either-side.md), [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。宣言の無い frontmatter のキーを違反にし、宣言はその item の型のものに限る ADR を書き直した

## 背景

sara は、model.yaml で宣言していないキーが frontmatter にあっても、エラーにせずに受け付ける。ただし、そのキーを検査もせず、
JSON にも出さない。mitodoke は、受け付けるキーを、sara の組み込みのキー、OKF の 4 つのキー、その item の型で宣言された
フィールドと relation に限り、ほかを構造の契約の違反にすると決めていた。

sara-core は relation を、張る側のキー（`covers`）でも、張られる側の逆向きのキー（`is_covered_by`）でも読み、片側だけに
書いたグラフは `sara check` が成功する。[gap は上流と下流のどちらの item に書いた辺も同じに数える](gap-counts-edges-written-from-either-side.md) は、逆向きのキーを `check` が拒むかを
決めずに残していた。

sara-core は、`supersedes` や `depends_on` のような同じ層の relation を名前で区別しない。モデルでその型に宣言していない
relation を書いても、受け付けて辺を作る。

## 決定

item の frontmatter で受け付けるキーは、次のものに限る。

- sara の組み込みのキー（`id`・`type`・`name`・`description`）
- OKF の 4 つのキー（`generated`・`verified`・`sources`・`stale_after`）
- その item の型で宣言されたフィールドと relation
- その item の型を張り先に宣言した relation の、逆向きの名前。たとえば test_condition の `is_covered_by`

それ以外のキーは、構造の契約の違反として `mitodoke check` で失敗にする。ほかの型だけで宣言されたフィールドと relation も
違反にする。`requirement` に書いた `supersedes` のように、sara-core が受け付けて辺を作る relation でも、その型が宣言して
いなければ違反である。ほかの検査と同じく、強さは設定で変えられる。

## 根拠

フィールドを設定で宣言する手段があるので、宣言せずに書く理由は残らない。宣言の無いキーは、検査にも JSON 出力にも入らない。
書いた人が期待した働きをせず、しかもそれに気づく手段が無い。違反として失敗にすれば、書いた時点で気づける。

逆向きの名前のキーは、sara-core が辺として読み、`gap` も数える。どちらの側に書いても同じに扱えば、sara でできる書き方を
狭めない。

その型が宣言していない relation は、sara-core の検証では見つからない。mitodoke が見なければ、モデルの表に無い張り方が
成功する。

OKF のキーは mitodoke が扱うので、違反にしない。

## 棄却した代替案

### 逆向きの名前のキーをすべて拒む

sara-core が受け付け、`gap` も数える書き方を狭める。sara-core で解けない事情も無い。

### 型を問わず、relation のすべての名前を受け付ける

ほかの型だけの宣言を違反にする決定に反する。

### その型が宣言していない relation も、sara-core が受け付けるなら受け付ける

`requirement` に `supersedes` を書いても、どの検査も働かなくなる。

### model のどれかの型で宣言されたフィールドなら受け付ける

フィールドは型ごとに宣言するので、ほかの型だけで宣言されたフィールドは、その item の型では宣言されていないキーである。

### つながりの欠けと同じく、CI で報告するだけにする

記録には、この案に固有の不採用の理由は無い。利用者は、構造の契約の違反として失敗にする推奨の案を選んだ。

### sara と同じく、エラーにせずに受け付けて無視する

宣言の無いキーが検査にも JSON 出力にも入らないまま、書いた人がそれに気づく手段が無い。
