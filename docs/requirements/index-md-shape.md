---
id: "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
type: requirement
name: "index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する"
description: "index が生成する index.md の集合、1 行の形、節の分け方と並び、末尾の節、止まる条件を、設定の表と item の frontmatter から決まる形で定める。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T17:22:25+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:09+09:00"
---
# index は型ごとと区分ごとの index.md を、設定の表と item の frontmatter から決まった形で生成する

## 仕様

`index` は、設定の型ごとの置き場所の表とテストの区分の一覧、item の frontmatter から、次の形の `index.md`
を生成する。

### 生成する index.md

- `index` は次の `index.md` を生成し、これらのほかの `index.md` は生成しない
  - test_condition と test_case を除く型ごとの置き場所のディレクトリに 1 本ずつ。独自の型も、置き場所を設定に
    持てば含む
  - 区分のディレクトリ `docs/test/<区分>/` に 1 本ずつ
  - テストの置き場所 `docs/test/` に 1 本
- 置き場所のディレクトリが無ければ、作ってから `index.md` を書く。走査の根がまだ無いときも、item の無い `index.md` を書く
- 型の `index.md` には、その型の置き場所の直下にある item だけを並べる。区分の `index.md` には、区分のディレクトリの
  直下にある test_condition と test_case だけを並べる。直下に無い item は、どの `index.md` にも載せない
- 型の `index.md` の題は、置き場所の表がその型に持つ見出しにする。区分の `index.md` の題は、区分の名前に
  する。テストの置き場所の `index.md` の題は `Test conditions and test cases` にする
- テストの置き場所の `index.md` は、区分ごとの `index.md` へのリンクを、区分の一覧に書いた順に 1 行ずつ
  並べ、item を並べない
- 区分の `index.md` は、その区分の test_condition の節と test_case の節をこの順に持ち、item が無い節も
  見出しを出す。見出しは ``## Test conditions (`test_condition`)`` と ``## Test cases (`test_case`)`` にする

### 1 行の形

- `index.md` の 1 行は 1 つの item を表し、`* [<リンク文字列>](./<ファイル名>)` の形にする。リンク文字列は item の
  `name` にし、リンク先はその item のファイルにする
- `description` を持つ item は、リンクの後ろに ` - ` で `description` を続ける。`description` を持たない
  item は、本文の最初の段落で代用する。`description` が空の文字列か空白だけの item も、`description` を持たないものと
  して扱う
- `description` の中の改行は、前後の空白と合わせて空白 1 つに畳む
- `adr` の item の行は、行末に ` (<status>)` の形で `status` を添える。ほかの型の行には `status` を
  添えない
- `description` も本文の段落も持たない item の行は、` - ` と説明を省き、リンクだけにする。`adr` の行は
  行末の `status` を残す
- リンク文字列の角括弧（`[` と `]`）は、バックスラッシュでエスケープする。用語に添える別言語の名前の
  角括弧も同じにする
- ubiquitous_term の行のリンク文字列は、設定で選んだ言語の名前を持つ語では `name（<別言語の名前>）` にし、
  括弧は全角にする。2 つ以上の言語の名前を持つ語は、設定に書いた言語の順に「、」で区切って括弧の中に並べる。
  値を持たない言語と、値が空の文字列の言語は飛ばし、別言語の名前を 1 つも持たない語は `name` だけにする。ほかの型のリンク文字列は
  変えない

### 説明に使う段落

- 代用する段落は、H1 の見出しの後にある最初の散文の塊とする。見出し・箇条書き・表・引用の行、HTML の行、
  字下げした行、コードフェンスの中身は段落に数えない。段落の途中に見出し・箇条書き・表・引用の行が来たら、
  段落はその前で終わる
- 段落の行は前後の空白を除いてつなぐ。改行の両側が ASCII の文字のときだけ空白 1 つを入れ、それ以外は空白を
  入れない

### 節と並び

- 設定が `section` の値と見出しを持つ型の `index.md` は、item を `section` の値ごとの節に分ける。節の
  見出しは、その型の値に設定した見出しにし、節は設定に書いた値の順に並べる。同じ値でも、型が違えば
  それぞれの型に設定した見出しを使う
- risk の `index.md` は、区分の一覧から節を作る。見出しと順は
  [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](test-categories-from-config.md) が定める
- 設定が `section` の値を持たない型の `index.md` は、節に分けない
- `section` の節に分けた `index.md` は、item の無い節を出さない。どの節にも item が無い `index.md` は、
  題だけにする
- `index.md` は題の行 `# <題>` で始め、題の後、節の見出しの後、節と節のあいだに空行を 1 つ置き、改行 1 つで終える。
  題だけの `index.md` は、題の行と改行だけにする
- 節の中の行は、item のファイル名の順（バイト順）に並べる。節に分けない型の `index.md` の並びと、末尾の節の
  並びも同じにする

### 有効でない item の節

- `status` が `deprecated` の item は主題の並びに出さず、`index.md` の末尾の節に、主題で分けずに出す。
  主題の並びは、節に分ける型では `section` の節、分けない型では題の下の並び、区分の `index.md` では
  test_condition と test_case の 2 つの節を指す
- 区分の `index.md` の末尾の節には、deprecated の test_condition と test_case を 1 つの並びにまとめる
- deprecated の item が 1 件も無い `index.md` には、末尾の節を出さない。主題の並びが空のときは、題の直後に
  末尾の節を置く
- `status` が `draft` の item は主題の並びに残す
- 末尾の節の見出しは ``## Inactive items (`deprecated`)`` にする

### 止まる条件

- 節に分ける型の item の `section` の値に、設定が見出しを持たないとき、`index` は、その item のパスと値を
  診断に出し、`index.md` を 1 本も書かずに exit code 2 で終わる。`status` が `deprecated` の item でも止まる。この条件は、
  見出しの無い値の item を読み込みの読み飛ばしとして扱うことで満たし、ほかに読み飛ばしたファイルがあれば、それらも
  すべて診断に出す
- 区分の一覧に無い `section` を持つ risk は、
  [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](test-categories-from-config.md)
  のとおり読み飛ばしとして扱う

## 出典

根拠の決定は次の ADR が持つ。

- [index.md の行はリンク文字列の角括弧をエスケープし、説明が無ければ説明の部分を省く](../adr/index-line-escapes-brackets-and-omits-missing-description.md)
- [製品の index は最上位の目次の index.md を生成しない](../adr/index-generates-no-top-level-index.md)
- [テストの置き場所の index.md は、区分を区分の一覧に書いた順に並べる](../adr/test-index-lists-categories-in-configured-order.md)
- [区分の index.md は、テスト条件とテストケースの見出しを item が無くても出す](../adr/category-index-always-shows-condition-and-case-headings.md)
- [生成する index.md の、設定から導かない固定の文言を英語にする](../adr/generated-index-fixed-headings-in-english.md)
- [index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にする](../adr/index-sectioned-for-types-with-configured-section-values.md)
- [index.md の section の節は、item が無ければ出さない](../adr/index-omits-sections-without-items.md)
- [index.md の節の中の行は、ファイル名のバイト順に並べる](../adr/index-lines-ordered-by-file-name.md)
- [説明に使う本文の段落の取り出し方と、改行のつなぎ方を定める](../adr/index-description-paragraph-extraction-and-line-joining.md)
- [用語のリンク文字列には、設定で選んだ言語ごとの名前を設定の順に添える](../adr/term-index-link-shows-configured-language-names.md)
- [index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない](../adr/index-stops-on-section-value-without-heading-through-scan-skip.md)
- [index.md の行の記号と空行、空の description と別言語の名前を、生成のスクリプトの出力に合わせる](../adr/index-line-marks-blank-lines-and-empty-values-follow-generation-script.md)
- [index.md には型の置き場所の直下にある item だけを並べ、直下に無い item はどの index.md にも載せない](../adr/index-lists-only-items-directly-under-location.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)

開発用のスクリプトの決定として書かれた次の ADR も、この要件の規範の元になった。

- [OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](../adr/okf-index-generated-and-mismatch-warned-in-ci.md)
- [deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](../adr/deprecated-items-listed-unsectioned-at-index-end.md)
- [index.md の節は 6 つの型で item の section から生成する](../adr/index-sections-in-six-types.md)
- [用語の index.md はリンク文字列に name_ja を添える](../adr/term-index-shows-name-ja.md)
- [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](../adr/model-generated-from-config.md)
- [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](../adr/type-location-match-is-structural-contract.md)
- [テストの区分を製品の概念にし、中身は設定で決める](../adr/test-categories-configured-per-product.md)
