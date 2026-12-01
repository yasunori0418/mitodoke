---
id: "ADR-c158253e-34e3-491b-b4d7-067bc4dceb25"
type: adr
name: "deprecated の item は index.md の末尾の節に、主題で分けずにまとめる"
description: "index.md は status が deprecated の item を主題の並びと section の節から外し、末尾の「有効でない item」の節に、主題ごとの小見出しを付けずファイル名順でまとめて出す"
section: doc-layout
status: stable
sources:
  - id: "issue-149"
    resource: "https://github.com/yasunori0418/mitodoke/issues/149"
    title: "docs: #27 のレビューで決めずに残した論点と、範囲の外で見つけた直し"
origin: "issue #149 の裁定（2026-12-01）で確定。deprecated の item は index.md の末尾の節にまとめる ADR を書き直した"
justifies:
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
supersedes:
  - "ADR-3fe7901b-5cc0-4677-8761-fcdd4118450a"
references:
  - "ADR-52dccd7e-666c-46f8-8a8d-1a50dd0f721b"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-01T14:36:07+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:09:10+09:00"
---
# deprecated の item は index.md の末尾の節に、主題で分けずにまとめる

- ステータス: stable
- 日付: 2026-12-01
- 関連: [deprecated の item は index.md の末尾の節にまとめる](deprecated-items-listed-at-index-end.md), GitHub Issue #149, `dev/scripts/okf-index.sh`
- 起点: issue #149 の裁定（2026-12-01）で確定。deprecated の item は index.md の末尾の節にまとめる ADR を書き直した

## 背景

[OKF の index.md を sara check の出力から生成してコミットする](okf-index-generation.md) で生成する
index.md が、`status` が `deprecated` の item を有効な item と同じ並びに置くと、読み手は行ごとに
有効かどうかを確かめることになる。行末にステータスが出るのは `adr` だけで、ほかの型では行を見ても
有効かどうか分からない。

deprecated の item には、後の決定に置き換えられた決定のほかに、棄却した提案も含まれる
（→ [棄却した提案の要求・要件・設計は提案の形の題で deprecated にして残す](rejected-proposals-deprecated-including-use-cases.md)）。
`section` の節に分ける型では、deprecated の item も主題の `section` を持つ。

## 決定

index.md は、`status` が `deprecated` の item を主題の並びから外し、末尾の節にまとめて出す。

- 型ごとのディレクトリの index.md は、deprecated の item を主題の並びに出さず、末尾の
  ``## 有効でない item（`deprecated`）`` の下にファイル名順で出す。主題ごとの小見出しは付けない。
  `section` の節に分ける型でも、分けない型でも同じにする
- `docs/test/<区分>/index.md` は、テスト条件の節とテストケースの節から deprecated の item を外し、
  2 つの節の後ろに末尾の節を 1 つ置く。`docs/index.md` と `docs/test/index.md` は item を並べない
  ので、対象にしない
- deprecated の item が 1 件も無い index.md には、末尾の節の見出しを出さない。`status` が `draft` の
  item は主題の並びに残す。`adr` の行末のステータス表示は変えない
- 末尾の節を「廃止」と呼ばない。`deprecated` は置き換えられた決定のほかに、棄却した提案も
  含むためである
- `section` の enum に deprecated を表す値は足さない。deprecated の item も主題の `section` を持つ

## 根拠

主題の並びに有効な item だけを残せば、いまの規範を探す読み手は行末の表示を確かめずに済む。
deprecated の item は後継の決定や棄却した理由を辿るときに読むので、一覧から消さずに末尾へ残す。
item の一覧は生成した index.md だけが持つので、一覧から外すと、その item へ辿れなくなる。

振り分けは、生成スクリプトが frontmatter の `status` を見て行う。`status` は item が既に持つ値なので、
item を deprecated にするときに書き換える値は 1 つで済む。

末尾の節を主題ごとの小見出しに分けないのは、deprecated の item の読まれ方による。主題から探す
読み手が求めるのは有効な item で、それは主題の並びが受ける。deprecated の item は、後継の ADR の
関連の行や、ほかの item の出典のリンクから、名前を知ったうえで辿って読む。末尾の節は名前で
引ければ足り、ファイル名順は件数が増えても同じ規則で引ける。

`draft` の item は置き換えられても棄却されてもいないので、主題の並びに残す。

## 棄却した代替案

### `section` の enum に deprecated を表す値を足す

`status` と `section` の 2 か所で同じことを表すことになる。item を deprecated にするたびに
`section` も書き換える必要があり、片方だけ直したときの食い違いが残る。元の主題も失われる。

### 末尾の節の中を主題ごとの小見出しに分ける

deprecated の item は名前やリンクから辿って読むので、主題で分けても探しやすくならない。
deprecated の件数が少ない型では 1〜2 件の節が並ぶ。多い型では、主題の並びと同じ見出しの列が
1 つの index.md に 2 回出て、有効な item の並びがどちらかを見出しだけでは見分けられなくなる。

### 主題の節に残し、行末のステータス表示で見分ける

行末のステータス表示は `adr` にしか出ず、ほかの型では見分けられない。`adr` でも、
有効な item を探すたびに行末を確かめる必要が残る。
