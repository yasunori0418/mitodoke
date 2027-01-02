---
id: "TC-901aacf2-a604-42eb-8a91-f8d54817f2fc"
type: test_condition
name: "index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ"
description: "index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ"
status: stable
mitigates:
  - "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
  - "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:36:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:11+09:00"
---

# index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ

## 検証のテーマ

`index` が生成する `index.md` の見出しと節が、設定の表からだけ導かれることを確かめる。型ごとの見出しは
[item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md) の型ごとの置き場所の表から、区分ごとの見出しは
[テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../../requirements/test-categories-from-config.md) の区分の一覧から導かれる。節は表の順に並び、節の中の item はファイル名順に並ぶ。

拾う失敗の向きは、[index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) のうち、見出しが置き場所の表と食い違う向きと、区分の節が欠けるか一覧に
無い節が出る向きである。あわせて [独自の型・relation・フィールドを設定に書けないか、契約と見直しの候補の伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md) のうち、独自の型の置き場所を設定から読まず、index の
見出しから漏らす向きを拾う。そのため fixture の設定には、組み込みの型に加えて独自の型の置き場所を持たせる。

あわせて、[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../../requirements/index-md-shape.md) が定める生成する `index.md` の集合と節の形を確かめる。

- 型ごとの置き場所（test_condition と test_case を除く）、区分のディレクトリ、テストの置き場所に `index.md` が
  生成され、ほかの `index.md` は生成されない
- テストの置き場所の `index.md` は、区分ごとの `index.md` へのリンクを区分の一覧の順に並べる
- 区分の `index.md` は、test_condition と test_case の 2 つの見出しを item が無くても出す
- 設定が `section` の値と見出しを持つ型だけが節に分かれ、同じ値でも型ごとに設定した見出しが使われる
- risk の `index.md` の節は、区分の名前を見出しにして区分の一覧の順に並ぶ
- `section` の節に分けた `index.md` は、item の無い節を出さない。deprecated の item も含めて item を 1 件も持たない型の `index.md` は題だけになる
- 置き場所の直下に無い item（置き場所の下のサブディレクトリの item）と、直下にあるがその置き場所の型でない item は、
  どの `index.md` にも載らない
- 置き場所のディレクトリが無い型と区分の `index.md` も、ディレクトリを作って書かれる。走査の根の無いプロジェクトでは、
  型の `index.md` は題だけに、区分の `index.md` は 2 つの見出しだけになり、テストの置き場所の `index.md` は区分への
  リンクを並べ、exit code 0 で終わる
- 本文を持つ `index.md` は、題の後、節の見出しの後、節と節のあいだに空行が 1 つあり、改行 1 つで終わる。題だけの
  `index.md` は、題の行と改行だけになる
- 節の中、節に分けない型の並び、末尾の節のそれぞれで、行がファイル名のバイト順に並ぶ。fixture には、バイト順と、
  大文字と小文字を区別しない順とで並びが分かれるファイル名の item を置く

これらで拾う失敗の向きは、[index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す](../../risks/index-generation-or-check-wrong.md) の、`index.md` の形が要件と食い違う向きのうち、生成する集合、区分と節の
見出しと順、item の無い節、節の中の並び、置き場所の直下に無い item、直下にあるがその置き場所の型でない item、空行と末尾の改行に関わるものである。

見出しと並びは、生成した `index.md` を期待の行と比べれば合否が決まるので、因子の表から展開するテスト設計を
持たない。
