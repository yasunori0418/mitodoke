# authoring

## テスト条件（`test_condition`）

* [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](./generated-by-rejects-only-empty-quote-backslash-newline.md) - generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む
* [index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる](./index-check-detects-diff-from-committed-file.md) - index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる
* [index.md は deprecated の item を主題の節から外し、末尾の節にまとめる](./index-deprecated-items-in-trailing-section.md) - index.md は deprecated の item を主題の節から外し、末尾の節にまとめる
* [index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える](./index-line-shows-name-description-and-adr-status.md) - index.md の行は name と説明（無ければ本文の最初の段落）と adr の status を出し、角括弧をエスケープし、用語には設定で選んだ言語の名前を添える
* [index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ](./index-sections-follow-location-and-category-tables.md) - index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ
* [index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる](./index-stops-on-section-value-without-heading.md) - index は見出しを持たない section の値の item があると、index.md を書かずに exit code 2 で終わる
* [new は区切りの後のオプションで frontmatter の値を受け取り、name を省けば slug を name にして、検査に違反しない frontmatter を書く](./new-accepts-arguments-and-field-options.md) - new は区切りの後のオプションで frontmatter の値を受け取り、name を省けば slug を name にして、検査に違反しない frontmatter を書く
* [new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける](./new-accepts-only-matching-location-and-description.md) - new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける
* [new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む](./new-generated-by-source-precedence.md) - new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む
* [new は型の接頭辞と UUIDv4 の ID を採番し、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す](./new-prints-id-and-file-of-written-item.md) - new は型の接頭辞と UUIDv4 の ID を採番し、frontmatter の id と同じ ID と書いたファイルのパスを id: と file: の 2 行で出す
* [new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない](./new-refuses-invalid-slug-and-existing-output.md) - new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない
* [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける](./new-rejects-missing-section-stale-after-quality-characteristic.md) - new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける

## テストケース（`test_case`）
