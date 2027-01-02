---
id: "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
type: requirement
name: "検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる"
description: "検査の既定の強さを、構造の契約は失敗、つながりの欠けと見直しの義務は報告とし、どの検査の強さも設定で変えられるようにする。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:19:03+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:44:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:50:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:00:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:22:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:16+09:00"
---
# 検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる

## 仕様

mitodoke の検査は、構造の契約、つながりの欠け、見直しの義務の 3 つに分かれる。既定では、
構造の契約の違反だけを失敗にし、つながりの欠けと見直しの義務は CI で報告する。

構造の契約は次のものとする。

- `sara check`（`solution` の `stale_after` が空の文字列であることを含む）
- frontmatter の形
- ID の置き場所
- test_case とテスト資産の 1:1
- risk の `level` の導出
- `supersedes` の先が `deprecated` であること
- `index.md` の差分
- test_case の `covers` と `follows`
- 宣言の無い frontmatter のキー
- OKF のキーの形と値
- OKF に重ねる制約のうち構造の契約として検査するもの
- 型と置き場所の一致
- テスト資産の重複
- テスト設計の対の JSON

「frontmatter の形」の項目は、次の 2 つを確かめる。OKF のキーの誤りのうち、次の 1 つ目に当たらないものを数える項目は、
[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](okf-key-inspection.md) が定める。

- `generated` と `verified` の要素が mapping であり、その `by` と `at` が文字列であること
- その型が宣言したフィールドと、その型の item で受け付ける relation の値が、宣言の型と合うこと。relation の値は、文字列 1 つか
  文字列の列とする。列の中の null は、宣言の型と合わない値とする。値が null のキーは、キーが無いのと同じに扱う。独自の date と
  `item_ref` のフィールドは、値が文字列かだけを見て、書式は見ない

「OKF に重ねる制約のうち構造の契約として検査するもの」の項目には、[OKF の定義に重ねて 5 つの制約を持つ](constraints-on-top-of-okf.md)
の制約に加えて、[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](generated-by-format.md)
が拒む `generated.by` の値も数える。

「ID の置き場所」の項目は、フル ID（`<接頭辞>-<フル UUIDv4>`）を次の値の外に書くことと、8 文字の省略形を書くことを違反にする。

- frontmatter の `id` の値
- モデルのすべての relation の名前（逆向きを含む）の値。列でも文字列 1 つでもよい
- 型の宣言が `item_ref` かそのリストの、独自のフィールドの値

H1 見出し、本文、frontmatter のほかのキーと YAML のコメント、リンク文字列、リンク先のパス、コードスパンとコードブロックの中も
対象にする。検査するのは、読み込みが item として返したファイルだけである。拾う形は次のとおりとする。

- 接頭辞は、モデルが持つすべての型の接頭辞とする。ただし、UUID を持たない ID の形（連番、日付）の型の接頭辞は拾わない
- フル ID は、前後の文字を問わず、UUID の version と variant の桁まで見る
- 8 文字の省略形は、英数字と `-` のどちらにも続かない接頭辞と区切り、小文字の 16 進の 8 桁が並び、そのあとに 16 進の文字も
  `-` も続かない文字列とする。上の値の中にあっても違反にする
- ID の形が UUIDv7 の型は、UUIDv7 の ID と省略形を、UUIDv4 の型と同じに検査する
- 区切りが `-` でない UUID の形の型は、UUID の前が接頭辞と文字だけなら検査する
- 大文字の 16 進は拾わない

「`supersedes` の先」の項目は、古い ADR の側に `superseded_by` で書いた辺も調べる。`deprecated` の ADR が `supersedes` で
指されているかは確かめない。棄却した提案の ADR も `deprecated` になるので、`deprecated` の ADR が必ず `supersedes` で指されるとは
限らないためである。

「`index.md` の差分」の項目で `index.md` を読むときの、権限が無いなどの入出力の失敗は、違反にせず、入力や環境の誤りとして
exit code 2 で終わる。

1 つの誤りが 2 つの契約に当たるときは、それぞれの契約が独立に数える。例外は OKF のキーの誤りと `solution` の空の文字列の
`stale_after` で、数える項目を 1 つに決める。

つながりの欠けは次のものとする。

- covers されない test_condition
- mitigates されない risk
- threatens されない requirement
- satisfies されない quality
- 有効な requirement を持たない有効な use_case
- 親の use_case がすべて deprecated の有効な requirement
- follows の先の test_plan がすべて deprecated の有効な test_case
- 有効な risk を持たない品質特性

見直しの義務は次のものとする。

- 上流の変更による再確認待ち（`refines` の辺だけで判定する）
- generated の更新漏れ（基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない item）
- 人の確認が無い high の risk
- 人の確認が無い有効な solution と use_case
- stale_after の期限切れ
- stale_after の間隔の超過

見直しの候補は、見直しの義務に数えない。契約名も強さも持たず、`check` の結果にも出さない。見直しの候補は
[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](review-candidates-listed-by-fresh.md)
が定める。

基準のリビジョンは、`check` と `fresh` の `--base <リビジョン>` で渡す。2 回書いた `--base` は、引数の誤りとして拒む。
generated の更新漏れは、基準のリビジョンと `HEAD` の merge-base のコミットと、作業ツリーを比べる。基準の
リビジョンを解決できないときと、merge-base が無いときは、exit code 2 で終わる。
generated の更新漏れの本文は、frontmatter の外の行とする。frontmatter のキーの変更は、`name`・`description`・
`status`・relation・OKF のキーを含め、本文の変更に数えない。`generated.at` の表記だけを書き換えて同じ時刻を指しているときは、`generated.at` が
変わっていないとみなす。`test_condition` では、対の JSON も本文に含める。対の JSON の中身の変化と、
対の JSON の追加と削除は、Markdown が変わっていなくても本文の変更に数える。対の JSON はキーの順と空白の
差を数えずに配列の順の差を数えて比べる。base と比べる対の JSON（base に旧パスがあり `deprecated` でない `test_condition` の対の JSON のうち、git の差分に出て、基準の側と作業ツリーの側の中身がバイト列として違うもの、
改名した `test_condition` のもの、base に無く作業ツリーにあるもの）のうち、作業ツリーの側を JSON として読めないときは、`check` は構造の契約の違反としてだけ報告して、その
`test_condition` を更新漏れの判定から外し、`fresh` は exit code 2 で終わる。基準の側の、比べるのに要る対の JSON、item の
frontmatter、`generated.at` を読めないときと、旧パスを探す ID が基準の側で 2 つのファイルにあるときは、`check` も `fresh` も exit code 2 で
終わる。両方の側を読めないときは、基準の側の誤りを優先する。git が追跡していない対の JSON も、作業ツリーにあれば数える。改名した `test_condition` の対の JSON は旧パスの対の JSON と
比べる。基準のリビジョンを渡さない実行では、generated の更新漏れの検査をしない。`check` と
`fresh` は、検査しなかったことを結果に記録する。frontmatter の外の行の比較では、`# ` で始まる H1 の行と、
空白だけの差を常に除く。コードフェンスの中の行は、`# ` で始まっていても H1 の行とみなさず、比較から除かない。そのほかに除く行は、設定に書いた行の先頭の文字列の一覧のどれかで始まる行と
する。一覧の既定は空にする。文字列は、行頭の空白を除かない行の先頭と比べ、コードフェンスの中の行にも当てる。長さ 0 の
文字列と、同じ文字列の重なりは、不正な設定として拒む。空白だけの文字列は受け付ける。

新しく足した item と削除した item は、generated の更新漏れの対象にしない。改名した item は旧パスの内容と比べる。
base に同じパスが無い item は、同じ ID を持つ base のファイルを旧パスとし、同じ ID を持つファイルが base に
無ければ新しく足した item とする。Markdown と対の JSON を一緒に改名して中身が同じなら、本文が変わったと
みなさない。

`check` は、有効な item の `generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めないとき、`generated` が
無いとき、`verified` がリストでないときに、その item を見直しの義務の判定で数えない。その item を端に持つ辺も、再確認待ちの
判定で比べない。これらの誤りは、構造の契約の違反として報告する。

`human_judgement` を持つ test_condition の一覧は、人が判断する範囲を示す情報で、3 つの分類のどれにも
当たらない。

### item

item は、sara-core の読み込みが item として返したファイルとする。どのサブコマンドも、item をこの結果からだけ
得て、自分でディレクトリを走査しない。`.gitignore` に一致する追跡済みのファイルも、sara-core が読むなら item とする。

### 有効な item

[有効な item](../ubiquitous-language/active-item.md) は、`status` が `deprecated` でない item を指し、
`draft` を含む。この要件の列挙の「有効な」も、この意味である。

- `gap` と `fresh` は、すべての節で有効な item だけを数える。辺は、両端が有効な item のものだけを数える。
  たとえば、`deprecated` の risk からの `threatens` は、requirement を覆ったことにしない
- `check` の構造の契約は、「test_case とテスト資産の 1:1」の項目を除いて、`status` が `deprecated` の item にも働かせる
- 「test_case とテスト資産の 1:1」の項目は、有効な test_case だけを数える。`deprecated` の test_case の `resource` は調べず、
  設定で外していない資産が有効な test_case を持たなければ、test_case の無い資産の違反にする

どの検査も、設定で強さを変えられる。強さの設定が働くのは `check` で、単体の `gap` と `fresh` は該当を
すべて失敗にする。CI のどの job を必須にするかは、適用先の製品が決める。

### 強さの設定

強さを設定する単位は契約名とする。設定ファイルには、契約名から強さ（失敗か報告）への対応を書く。契約名は、`check` の
item の `kind` と同じ名前である。「`sara check`」の項目は、sara の指摘の種類ごとに契約名を持つので、種類ごとに強さを
変えられる。

- 設定に書いていない契約は、既定の強さになる。既定と同じ強さを書いてもよい
- 設定を省いたときと、対応が空のときは、同じに扱う
- 検査を無効にする値は無い
- `index` と `model` の `--check` が同じ契約名の item を出すときも、設定が変えるのは `check` の強さだけである

次の設定は、不正な設定として拒む。

- 強さを設定できる契約名でない名前。読み飛ばしの契約名と、まだ実装していない検査の名前を含む
- 同じ名前の重なり
- 失敗と報告の 2 つのほかの強さ

### 読めない入力

sara-core の読み込みが読み飛ばしたファイル（scan warning）と、モデルを読めないことは、検査ではなく
読み込みの前提として扱う。前提は強さの設定の対象にしない。

- 必須のフィールド（`status`、`solution` の `stale_after`、risk の `level`、test_case の `resource` など）のキーが無いか、値が null か、
  宣言の型と合わないファイルは、読み飛ばされる。`status` のような enum のフィールドの値が空の文字列か一覧に無いファイルも、
  必須かどうかに依らず読み飛ばされる。これらの誤りは、「frontmatter の形」の項目に届かない
- ファイルが読み飛ばされたとき、`check` は、読み飛ばされたファイルを専用のコードを付けた `failed` の
  item で表し、exit code 1 で終わる。読み飛ばしは、構造の契約・つながりの欠け・見直しの義務のどれにも
  入れない
- ファイルが読み飛ばされたとき、ドキュメントグラフを読み込むほかのサブコマンド（`new`・`index`・`gap`・
  `fresh`・`matrix`・`verify`・`keep`・`export`）は、処理を始めずに、入力の誤りとして exit code 2 で終わる。
  `new` と `verify` と `keep` も書き込みを拒む
- ドキュメントグラフが構造の契約の「`sara check`」の項目に違反しているとき、`gap`・`fresh`・`verify`・`keep` は、処理を
  始めずに、入力の誤りとして exit code 2 で終わる。壊れた参照のほか、接続漏れと、`solution` の
  空の文字列の `stale_after` でも止まる。この 4 つのサブコマンドでは、この違反を読み込みの前提として扱い、強さの設定の対象にしない。
  `check` は、この違反を構造の契約の違反として、強さの設定に従って item で報告する。`new`・`index`・`matrix`・
  `export` は、この違反では止めない
- モデルを読めないときと、モデルの install が失敗したときは、`check` とドキュメントグラフを読み込む
  サブコマンドが exit code 2 で終わり、組み込みの型へ戻らない
- `init` と `model` はグラフを読まないので、これらの規則の対象にしない
- item が 0 件であること自体は、誤りにも該当にもしない。item が 0 件であることだけを理由に、exit code を 0 以外にしない

### 欠けたグラフで働かせる契約

`check` は、次の 2 つの場合に、item 1 つで判定できる契約だけを働かせる。

- ファイルが読み飛ばされたとき。読み飛ばしの item と、item 1 つで判定できる契約の指摘を出す。構造の契約の
  「`sara check`」の項目は、下の前段の違反を含めて、どの契約も働かせない
- 検証の前段の違反（ID の重複と、必須のフィールドの空の値）があるとき。前段の違反と、item 1 つで判定できる契約の
  指摘を出す

item 1 つで判定できる契約は、構造の契約の次の 7 項目と、見直しの義務の次の 4 つとする。

- frontmatter の形
- ID の置き場所
- risk の `level` の導出
- 宣言の無い frontmatter のキー
- OKF のキーの形と値
- OKF に重ねる制約のうち構造の契約として検査するもの
- 型と置き場所の一致
- 人の確認が無い high の risk
- 人の確認が無い有効な solution と use_case
- stale_after の期限切れ
- stale_after の間隔の超過

構造の契約のほかの項目と、つながりの欠けと、見直しの義務の再確認待ちと generated の更新漏れは働かせない。働かせなかった契約の
名前は、結果の情報に 1 つのキーで記録する。更新漏れの契約は、基準のリビジョンを渡したときだけ、このキーに記録する。渡された
基準のリビジョンは、更新漏れを検査しなくても確かめ、解決できないか、`HEAD` との merge-base が無ければ exit code 2 で終わる。

前段の違反の強さも設定で変えられるので、報告に下げた設定では、働かせなかった契約があっても exit code 0 で終わることがある。

## 出典

根拠の決定は次の ADR が持つ。

- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](../adr/default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md)
- [検査の強さは、契約名を単位に設定する](../adr/inspection-strength-set-per-contract-name.md)
- [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](../adr/sara-check-violations-stop-gap-fresh-and-verify.md)
- [keep は、fresh と同じ読み込みの前提が成り立たないとき、何も書かずに終える](../adr/keep-stops-on-same-graph-premises-as-fresh.md)
- [item は sara-core の読み込みが返したファイルとし、mitodoke は自分で走査しない](../adr/items-are-files-returned-by-sara-core-loader.md)
- [ID の置き場所の検査は、フル ID を id・すべての relation・item を指すフィールドの値に限り、UUID を持たない ID の形の型を外す](../adr/id-placement-check-by-id-format-allowing-relations-and-item-refs.md)
- [frontmatter の形の契約は、generated と verified の形と、型が宣言したフィールドと relation の値の型を確かめる](../adr/frontmatter-form-covers-provenance-shape-and-declared-value-types.md)
- [1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる](../adr/violations-counted-per-contract-except-okf-key-shapes.md)
- [check は、test_case と supersedes の契約で、どちらの側の item に書いた relation も同じに数える](../adr/check-counts-links-written-from-either-side.md)
- [status を OKF の 3 値にし、deprecated でない item を有効な item とする](../adr/status-three-okf-values-with-draft-counted-as-active.md)
- [フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](../adr/full-ids-written-only-in-frontmatter-and-keep-records.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](../adr/check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)
- [check は、検証の前段の違反があるグラフで、読み飛ばしたファイルがあるときと同じ契約だけを働かせる](../adr/prevalidation-violations-limit-check-like-skipped-files.md)
- [check は、判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えない](../adr/review-obligations-leave-out-items-with-unreadable-timestamps.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
- [generated の更新漏れの検査は、merge-base との差分で、frontmatter の specification とテスト設計の対の JSON も本文に数える](../adr/generated-update-check-body-includes-specification-and-paired-json.md)
- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする](../adr/base-revision-option-taken-by-check-and-fresh.md)
- [更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む](../adr/generated-update-excluded-prefixes-key-lists-line-prefixes.md)
- [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
- [更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける](../adr/renamed-item-found-by-same-id.md)
- [基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える](../adr/unresolvable-base-revision-exits-as-input-error.md)
- [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](../adr/unreadable-model-exits-without-builtin-fallback.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)

新しく足した検査の要件は次の item が持つ。

- [gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](gap-reports-upstream-and-quality-characteristic-gaps.md)
- [fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](fresh-reports-unverified-validation-and-expiry.md)
- [test_case は covers と follows をそれぞれ 1 本以上持たなければならない](test-case-link-contract.md)
- [宣言の無い frontmatter のキーは構造の契約の違反とする](undeclared-frontmatter-keys.md)
- [OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](okf-key-inspection.md)
- [OKF の定義に重ねて 5 つの制約を持つ](constraints-on-top-of-okf.md)
- [item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](type-locations-in-config.md)
- [テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](test-asset-inventory-sources.md)
- [テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する](test-design-json-pair.md)
