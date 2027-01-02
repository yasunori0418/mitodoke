---
id: "RISK-30c42d07-666a-4ed2-904f-4be233bf35c6"
type: risk
name: "index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す"
description: "index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す"
likelihood: low
impact: medium
level: low
quality_characteristic: functional_suitability
section: authoring
status: stable
threatens:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:49:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:49:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:38+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:18+09:00"
---
# index の見出しと並びが置き場所と区分の表と食い違うか、--check が差分を見逃す

## リスク

`index` が生成する `index.md` が、設定の表から導くはずの形と食い違う懸念である。失敗の向きは次の 5 つある。

- [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../requirements/type-locations-in-config.md)
  が型ごとの index の見出しを同じ置き場所の表から決めることに反し、見出しが表と食い違う
- [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../requirements/test-categories-from-config.md)
  が区分ごとの見出しを区分の一覧から導くことに反し、区分の節が欠けるか、一覧に無い節が出るか、risk の節の順が
  一覧と違う
- [index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md)
  が定める形に反する。生成する `index.md` が欠けるか、生成の対象に無い `index.md` を生成する。1 行の形
  （リンク文字列・説明・説明の代用・`adr` の `status`・角括弧のエスケープ・用語の別言語の名前）が要件と
  食い違う。テストの置き場所の `index.md` の区分の順や、`section` の節の見出しと順が設定と食い違うか、item の
  無い節が出る。節の中の並びがファイル名の順でない。置き場所の直下に無い item を載せる。deprecated の item が主題の並びに出るか、有効な item が
  末尾の節に出る。見出しを持たない `section` の値の item を、見出しの無い節に出すか読み落として生成を続ける
- [サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../requirements/subcommand-set.md)
  の `index --check` が、生成した結果とコミットされた `index.md` の差分を見逃し、exit code 0 で終わる。生成の対象に
  無いのに残っている `index.md` を見逃す向きもここに入る
- `--check` の無い `index` が、生成した内容と同じ `index.md` も書き、加えていない変更を `changes[]` で報告する

最も重い向きは、`--check` が差分を見逃す向きで、この risk はこの向きで採点する。見逃すと、置き場所や
区分を変えたあとの古い `index.md` が CI を通って残り、利用者は古い一覧から item を探すことになる。
見出しと並びの食い違いは、生成した `index.md` を読めば分かる。

## 実現性

likelihood は low とした。変わりやすさは低い。この risk が扱う規則は、見出しを置き場所と区分の表から引く
ことと、生成した結果をコミットされたファイルと比べることである。比べ方は `index --check` と、`check` の
構造の契約の `index.md` の差分が共有する。共有しても、2 つのサブコマンドが差分があるかという分岐の無い
1 つの判定を呼ぶだけなので、低いと読む。
[index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する](../requirements/index-md-shape.md)
が定める形に反する向き（生成する集合、1 行の形、節と並び、末尾の節、見出しを持たない値で止まる条件）は、
生成した `index.md` を読めば分かるので、採点した向きの変わりやすさには数えない。見逃しやすさも低い。
写した `dev/tests/okf-index.sh` は、`docs/test/` の区分の節、risk を区分の節に分けること、表に無い
`section` の値で生成を止めること、ファイル名順の並び、1 行の形と角括弧のエスケープ、説明に使う段落、
用語の別言語の名前、deprecated の item の末尾の節、`--check` が食い違うパスを出して exit code 1 で
終わることを確かめている。

impact は medium とした。古い `index.md` は出荷物の誤動作だが、生成し直せば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
