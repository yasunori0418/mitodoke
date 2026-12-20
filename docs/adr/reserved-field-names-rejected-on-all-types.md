---
id: "ADR-ad0828f8-6c2f-45df-b6e7-a3f160c29370"
type: adr
name: "独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる"
description: "独自のフィールドに使えない名前を status・stale_after・section・generated・verified・sources・id・type・name・description とし、組み込みの型への追加ではその型の組み込みのフィールドと用語の別言語の名前も加え、どの型の定義でも同じ一覧で拒む。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-7a8b93d5-1ffe-4402-acd6-34ed83823f96"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:24:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:06+09:00"
---
# 独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる

- ステータス: stable
- 日付: 2026-12-15
- 関連: [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

組み込みの型に、組み込みのフィールドや OKF のキーと同じ名前のフィールドを加える設定は、組み込みの定義の変更として拒むと決めている。組み込みのフィールドから `status`・`stale_after`・`section` を除いたので、これらの名前は「組み込みのフィールド」にも OKF のキーにも当たらない場合ができる。独自の型の定義に、mitodoke が生成するフィールドと同じ名前を書いた場合の扱いも決まっていなかった。

## 決定

独自のフィールドの名前として、次の名前を拒む。

- `status`・`stale_after`・`section`
- OKF のキー `generated`・`verified`・`sources`
- sara のキー `id`・`type`・`name`・`description`
- 組み込みの型への追加では、加えて、その型の組み込みのフィールドの名前と、`ubiquitous_term` では設定の言語から生成する `name_<言語>`

組み込みの型への追加でも独自の型の定義でも、同じ一覧を使う。組み込みの型への追加で拒むときは組み込みの定義の変更、独自の型の定義で拒むときは不正な設定と呼ぶ。どちらも exit code 2 の `E_INPUT` にする。

## 根拠

mitodoke が生成するフィールドと、frontmatter で mitodoke と sara が読むキーは、どの型でも同じ意味を持つ。同じ一覧をどの型にも当てれば、設定のほかの値によって受け付けたり拒んだりが変わらない。

## 棄却した代替案

### `sections` に値を持つ型でだけ `section` を拒む

あとから `sections` に値を書いたときに、それまで読めていた設定が拒まれるようになる。
