# authoring

## テスト条件（`test_condition`）

* [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](./generated-by-rejects-only-empty-quote-backslash-newline.md) - generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む
* [index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる](./index-check-detects-diff-from-committed-file.md) - index の検査の実行は、生成した結果とコミットされた index.md の差分を該当として報告し、差分が無ければ該当なしで終わる
* [index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ](./index-sections-follow-location-and-category-tables.md) - index の見出しと節は型ごとの置き場所の表とテストの区分の一覧から導かれ、節は表の順に、節の中はファイル名順に並ぶ
* [new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける](./new-accepts-only-matching-location-and-description.md) - new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける
* [new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む](./new-generated-by-source-precedence.md) - new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む

## テストケース（`test_case`）
