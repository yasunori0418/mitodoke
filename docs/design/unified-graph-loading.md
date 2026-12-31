---
id: "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
type: design
name: "ドキュメントグラフの読み込みを 1 つの結果にまとめる"
description: "sara-core の読み込みと frontmatter を読む層を合わせた 1 つの読み込みの結果を作り、item の定義、読み飛ばしとモデルを読めないときの扱い、有効な item の判定をそこに置く"
section: product-scope
status: stable
satisfies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T18:50:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-24T23:33:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:00:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:22:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:22+09:00"
---
# ドキュメントグラフの読み込みを 1 つの結果にまとめる

## 設計

ドキュメントグラフの読み込みは、読み込みを 1 つにまとめるモジュールが持つ。このモジュールは、sara-core を
呼ぶモジュールの読み込みの結果と、frontmatter を読む層の結果を合わせて、1 つの読み込みの結果を作る。
どのサブコマンドも item をこの結果からだけ得て、frontmatter を別の読み方で読む箇所を作らない。

### item の定義

item は、sara-core の読み込み（`parse_directory`）が item として返したファイルである。mitodoke は、自分で
ディレクトリを走査しない。`.gitignore` に一致する追跡済みのファイルも、sara が読むなら item である。
mitodoke は、`.gitignore` で item を外す規則を足さない。

### frontmatter を読む層

frontmatter を YAML として読む層を 1 つ持つ。この層は、OKF のキー（`generated`・`verified`・
`stale_after`・`sources`）と宣言の無いキーを含むすべてのキーの値と、区切りの間の文字列を、型を問わずに読む。これらは sara-core が返す item に入らない
ので、この層の結果を合わせて、構造の契約の検査に渡す。

この層が作業ツリーで読むのは、sara-core が item として返したファイルと、sara-core が読み飛ばしたファイルだけである。
読むファイルをこの 2 つに限るので、item の集合は sara-core の読み込みと同じままになる。読み飛ばした
ファイルも読むので、なぜ読めないかを示せる。

generated の更新漏れの検査は、git が返した基準の側の文書の frontmatter も、この層で読む。読んだ結果は比べるためだけに使い、item の
集合に加えない。読み方は [見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](review-obligation-contracts-shared-by-check-and-fresh.md) が持つ。

### 読み飛ばしとモデルを読めないときの扱い

読み飛ばし（scan warning）と、モデルを読めないことは、検査ではなく読み込みの前提として扱い、強さの設定の
対象にしない。sara-core の検証は読み飛ばしを受け取らないので、読み飛ばしを失敗にする判定は、読み込みを
1 つにまとめるモジュールが持つ。

| 起きたこと | `check` | ドキュメントグラフを読み込むほかのサブコマンド |
|---|---|---|
| ファイルを読み飛ばした | 読み飛ばしたファイルを、専用のコードを付けた `failed` の item で表し、exit 1 で終える | `new`・`index`・`gap`・`fresh`・`matrix`・`verify`・`export` は、処理を始めずに入力の誤りとして exit 2 で終える。`new` と `verify` は書き込みを拒む。`index` は `--check` でも止まる。誤りは読み飛ばしたファイル 1 つを `E_INPUT` の誤り 1 つにし、すべてをファイルのパスの順に並べる |
| 「`sara check`」の項目に違反した | 違反を、構造の契約の違反として、強さの設定に従って item で報告する | `gap`・`fresh`・`verify` は、処理を始めずに入力の誤りとして exit 2 で終える。違反 1 つを `E_INPUT` の誤り 1 つにし、すべてを並べる。`new`・`index`・`matrix`・`export` は、この違反では止めない |
| モデルを読めない、またはモデルの install が失敗した | exit 2 で終える | exit 2 で終える |

- 読み飛ばしは、構造の契約・つながりの欠け・見直しの義務のどれにも入れない。読み飛ばしにも契約名を
  1 つ割り当て、その item の `kind` とコードをこの契約名から導く
- 「`sara check`」の項目の違反は、`check` では検査の結果で、`gap`・`fresh`・`verify` では読み込みの前提である。この 3 つは、強さの設定に
  依らず、`status` が `deprecated` の item の違反でも止まる
- 読み飛ばしか、検証の前段の違反（ID の重複と、必須のフィールドの空の値）があるグラフで、`check` がどの契約を働かせるかは
  [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が持つ
- モデルを読めないときは、組み込みの型へ戻らない
- `init` と `model` はドキュメントグラフを読まないので、この扱いの対象にしない
- install するモデルは、組み込みの定義と設定から組み立てたものにし、コミットした model.yaml は読まない。組み立てた
  モデルを sara-core が受け付けないときは、設定の誤りとして exit 2 で終える
- 組み立てたモデルは `section` を持つ型の `section` に設定の値だけを許すので、設定に無い値の item と `section` の無い
  item は読み飛ばしになる。`index` の「見出しの無い `section` の値で止まる」条件は、この読み飛ばしの扱いで満たし、
  `index` は `section` の値を調べる処理を持たない
- 走査の根がまだ無いときは、読み飛ばしにせず、item の無い読み込みにする
- item が 0 件であること自体は、誤りにも該当にもしない。item が 0 件であることだけを理由に、exit code を
  0 以外にしない

### 有効な item の判定

[有効な item](../ubiquitous-language/active-item.md) を「`status` が `deprecated` でない item」と、読み込みを
1 つにまとめるモジュールの 1 か所で判定する。`draft` の item も有効な item である。検査と報告は、この判定を
次のように使い分ける。

- `check` の構造の契約は、`deprecated` の item にも働かせる。例外は「test_case とテスト資産の 1:1」で、有効な test_case だけを
  数える
- `gap` と `fresh` は、すべての節で有効な item だけを数える。辺は、両端が有効な item のものだけを数える
- `matrix` は、有効な test_case・test_condition・risk だけを対応表に載せる
- `index` は、[deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](../adr/deprecated-items-listed-unsectioned-at-index-end.md)
  のとおりにする

## 出典

根拠の決定は次の ADR が持つ。

- [item は sara-core の読み込みが返したファイルとし、mitodoke は自分で走査しない](../adr/items-are-files-returned-by-sara-core-loader.md)
- [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](../adr/frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](../adr/sara-check-violations-stop-gap-fresh-and-verify.md)
- [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](../adr/unreadable-model-exits-without-builtin-fallback.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [index は見出しの無い section の値で止まる条件を読み飛ばしの扱いで満たし、section の値を調べる処理を持たない](../adr/index-stops-on-section-value-without-heading-through-scan-skip.md)
- [走査の根がまだ無いときは、読み飛ばしにせず item の無い読み込みにする](../adr/missing-scan-root-loaded-as-no-items.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
- [matrix の対応表に載せる test_case・test_condition・risk は、有効なものだけにする](../adr/matrix-lists-only-active-items.md)
- [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](../adr/contract-name-per-sara-validation-kind.md)
