# authoring

## テスト条件（`test_condition`）

* [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](./generated-by-rejects-only-empty-quote-backslash-newline.md) - generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む
* [index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる](./index-check-detects-diff-from-committed-file.md) - index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる
* [index.md は deprecated の item を主題の節から外し、末尾の節にまとめる](./index-deprecated-items-in-trailing-section.md) - index.md は deprecated の item を主題の節から外し、末尾の節にまとめる
* [index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える](./index-line-shows-name-description-and-adr-status.md) - index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える
* [index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ](./index-sections-follow-location-and-category-tables.md) - index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ
* [index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる](./index-stops-on-section-value-without-heading.md) - index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる
* [index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない](./index-writes-only-differing-files.md) - index は --check が無いとき、生成した内容と違う index.md だけを書き、同じ内容のファイルを item にしない
* [new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く](./new-accepts-arguments-and-field-options.md) - new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く
* [new は型ごとの置き場所と合い、置き場所の無い独自の型では走査の範囲の下でほかの置き場所の外にあり、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける](./new-accepts-only-matching-location-and-description.md) - new は型ごとの置き場所と合い、置き場所の無い独自の型では走査の範囲の下でほかの置き場所の外にあり、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける
* [new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む](./new-generated-by-source-precedence.md) - new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む
* [new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す](./new-prints-id-and-file-of-written-item.md) - new は型の ID の書式に従って採番するか --id の ID を使い、ほかのファイルが持つ ID を拒み、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す
* [new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない](./new-refuses-invalid-slug-and-existing-output.md) - new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない
* [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける](./new-rejects-missing-section-stale-after-quality-characteristic.md) - new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける
* [new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める](./new-rejects-unusable-field-options.md) - new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める

## テストケース（`test_case`）

* [index の受け入れテスト](./index-acceptance-tests.md) - index が設定の置き場所の表と区分の一覧から index.md を生成して違うファイルだけを書き、--check で差分と残ったファイルを failed の item にして exit code 1 で終わり、見出しの無い section の値と読み飛ばしで書かずに止まり、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [index のサブコマンドのモジュールの単体のテスト](./index-module-unit-tests.md) - index のサブコマンドが、置き場所の直下の item を型ごとの節と区分の見出しに分け、行に name と説明（無ければ本文の最初の段落）と adr の status と用語の別の言語の名前を書き、deprecated の item を末尾の節に置くことを、ステップごとの単体のテストで確かめる
* [new の受け入れテスト](./new-acceptance-tests.md) - new が置き場所と型の照合を通った起票だけを、型の ID の書式の ID と選んだ出どころの generated.by とローカルのオフセットの時刻で書いて id: と file: を出し、使えない引数と値を書かずに拒み、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [new のサブコマンドのモジュールの単体のテスト](./new-module-unit-tests.md) - new のサブコマンドが、区切りの後のオプションを型のフィールドと relation に照らして書く値にし、使えない値と省いた必須のフィールドを拒み、generated.by の出どころを選び、値を字のまま雛形に埋め込み、書けなかった起票で作ったディレクトリを残さないことを、ステップごとの単体のテストで確かめる
