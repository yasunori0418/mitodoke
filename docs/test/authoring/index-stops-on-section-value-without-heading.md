---
id: "TC-50a2acaa-2622-439b-afe1-e0075d8d0f26"
type: test_condition
name: "index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる"
description: "index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる"
status: stable
mitigates:
  - "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T00:56:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:31+09:00"
---
# index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる

## 検証のテーマ

節に分ける型の item の `section` の値に設定が見出しを持たないとき、`index` が `index.md` を 1 本も書かずに
exit code 2 で終わることを確かめる。[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../../requirements/index-md-shape.md) の「止まる条件」の節が定める。fixture には、見出しを持たない値の
item のほかに、正しい値の item だけを持つ型も置き、その型の `index.md` も書かれないことを見る。診断にその
item のパスと値が出ることも確かめ、診断の文言は確かめない。`status` が `deprecated` の item だけが
見出しの無い値を持つ fixture を分けて置き、同じく止まることを確かめる。見出しの無い値の item は読み込みの読み飛ばしになるので、診断には読み飛ばしたファイルがすべて、`E_INPUT` の
誤りとして 1 つずつ出ることを、読み飛ばしになるファイルを 2 つ以上置いて確かめる。`--check` でも exit code 2 で
止まることを確かめる。

区分の一覧に無い `section` を持つ risk は読み飛ばしとして扱い、この test_condition の対象にしない。
[生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](../config-model/section-values-follow-test-categories.md)
が確かめる。

拾う失敗の向きは、[index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) のうち、見出しを持たない `section` の値の item を、見出しの無い節に出すか読み
落として生成を続ける向きである。

exit code と、`index.md` を書かないことと、診断に出る値で合否が決まり、どれも fixture の置き方で決まるので、
因子の表に起こさず、テスト設計を持たない。
