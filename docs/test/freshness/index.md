# freshness

## テスト条件（`test_condition`）

* [check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する](./check-leaves-out-items-with-unreadable-timestamps-from-review-obligations.md) - check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する
* [fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする](./expiry-and-interval-overrun-reported.md) - fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする
* [fresh はすべての節で、有効な item と両端が有効な辺だけを数える](./fresh-counts-only-active-items.md) - fresh はすべての節で、有効な item と両端が有効な辺だけを数える
* [fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](./fresh-stops-on-unreadable-timestamps.md) - fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる
* [generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる](./generated-update-judged-by-body-and-instant.md) - generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる
* [基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない](./generated-update-skip-recorded-without-base.md) - 基準のリビジョンを渡さない check と fresh は、generated の更新漏れを検査せず、検査しなかったことを結果に記録し、基準のリビジョンを渡した実行ではその記録のキーを出さない
* [識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる](./human-id-rejected-on-invalid-command-output.md) - 識別子のコマンドの出力が空・複数行・二重引用符やバックスラッシュを含むか、コマンドが失敗したとき、verify は何も書かずにエラーで終わる
* [人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](./human-verification-counted-by-actor-and-time.md) - 人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める
* [keep は、記録した者を --by、環境変数、端末の人の識別子の順に取り、渡された human: の値を拒む](./keep-actor-taken-in-order-and-human-prefix-rejected.md) - keep は、記録した者を --by、環境変数、端末の人の識別子の順に取り、渡された human: の値を拒む
* [据え置きの記録は、上流の generated.at が記録と同じ時刻のときだけ候補に添えられ、候補は一覧に残る](./keep-record-matched-by-upstream-instant.md) - 据え置きの記録は、上流の generated.at が記録と同じ時刻のときだけ候補に添えられ、候補は一覧に残る
* [keep は、理由が無いときと、当たる記録の無い見直しの候補が無い item では、何も書かずに exit code 2 で終わる](./keep-rejects-missing-reason-and-item-without-unrecorded-candidates.md) - keep は、理由が無いときと、当たる記録の無い見直しの候補が無い item では、何も書かずに exit code 2 で終わる
* [keep は、当たる記録の無い見直しの候補の上流のすべてに記録を 1 つずつ書き、当たる記録とほかの item の記録を変えずに残し、渡された item の当たらない記録を落とす](./keep-writes-only-unrecorded-candidates-and-drops-unmatched-records.md) - keep は、当たる記録の無い見直しの候補の上流のすべてに記録を 1 つずつ書き、当たる記録とほかの item の記録を変えずに残し、渡された item の当たらない記録を落とす
* [据え置きの記録のファイルが TOML でないか決まった形でないとき、fresh と keep は結果を出さず何も書かずに exit code 2 で終わる](./malformed-keep-record-stops-fresh-and-keep-without-output.md) - 据え置きの記録のファイルが TOML でないか決まった形でないとき、fresh と keep は結果を出さず何も書かずに exit code 2 で終わる
* [見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る](./review-candidates-follow-direct-edges-of-other-propagating-relations.md) - 見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る
* [見直しの候補は fresh の result.info に下流の ID の順で並び、item にも exit code にも check の結果にも出ない](./review-candidates-reported-in-info-without-affecting-exit-code.md) - 見直しの候補は fresh の result.info に下流の ID の順で並び、item にも exit code にも check の結果にも出ない
* [再確認待ちは、refines の直接の辺だけを辿る](./stale-follows-direct-edges-of-propagating-relations.md) - 再確認待ちは、refines の直接の辺だけを辿る
* [再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる](./stale-item-lists-newer-upstreams.md) - 再確認待ちの item は、基準時刻より新しい上流を、上流と relation の組ごとに上流の ID・relation の名前・generated.at の値で持ち、上流の ID の順に並べる
* [再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる](./stale-judged-against-reference-time.md) - 再確認待ちの判定は、下流の generated.at と generated.at 以降の verified の時刻のうち最も新しいものを基準時刻にして、上流の generated.at と比べる
* [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す](./verify-appends-verified-preserving-frontmatter.md) - verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ要素を 1 つ足し、ほかの要素とキーを保って YAML として読める frontmatter を残す
* [verify は記録した item をどの終わり方でもファイルごとにコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒む](./verify-commits-recorded-items-per-file.md) - verify は記録した item をどの終わり方でもファイルごとにコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒む
* [verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む](./verify-dialogue-falls-back-with-warnings-without-viewer-or-editor.md) - verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む
* [verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む](./verify-item-argument-resolved-and-option-combinations-rejected.md) - verify は渡された item を ID の完全一致、パスの順に決め、決まらない指し方と、引数の形やオプションの併用の誤りを、何も書かずに exit code 2 で拒む
* [verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない](./verify-offers-unconfirmed-items-and-marks-confirmed.md) - verify の対話は確認済みの item を表示せず一覧からも外し、下に確認の対象が残るときだけ印を付けて枝の候補に出し、deprecated の item は出さない
* [verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く](./verify-records-only-chosen-items.md) - verify は、item を渡した実行では渡した item にだけ、対話では人が記録すると選んだ item にだけ人の確認を書く
* [verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない](./verify-shows-review-questions-before-recording.md) - verify は solution と use_case に人の確認を記録する前に、その型を指す quality の確認の問いをすべて表示し、答えをグラフに書かない
* [verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる](./verify-starts-from-root-type-and-lists-adr-and-term.md) - verify は起点の型を solution・adr・ubiquitous_term から選ばせ、adr と用語はファイル名の順の一覧から選ばせる
* [verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる](./verify-stops-on-unreadable-timestamps.md) - verify は有効な item の時刻を読めないとき、generated が無いとき、verified がリストでないときに、item を表示せず何も書かずに exit code 2 で終わる
* [verify の対話は、選んだ枝の item を上流から順に表示する](./verify-walk-shows-branch-upstream-first.md) - verify の対話は、選んだ枝の item を上流から順に表示する
* [verify の確認の対象は根から選んだ item までの経路と下流のすべてで、伝播する relation のすべてをたどり、deprecated の item を経由してしか届かない item を外す](./verify-walk-targets-path-and-downstream.md) - verify の確認の対象は根から選んだ item までの経路と下流のすべてで、伝播する relation のすべてをたどり、deprecated の item を経由してしか届かない item を外す

## テストケース（`test_case`）

* [対話のモジュールの単体のテスト](./dialogue-module-unit-tests.md) - 対話のモジュールが、候補の番号の入力だけを受け付けてほかの入力では訊き直し、入力の終わりと割り込みと端末の読み書きの失敗を区別し、ビューアとエディタの終わり方を続行・割り込み・失敗に分け、その実行中に届いた割り込みを捨てることを単体のテストで確かめる
* [fresh の受け入れテスト](./fresh-acceptance-tests.md) - fresh が再確認待ちの item を基準時刻より新しい上流とともに、generated の更新漏れ・人の確認の無い item・期限切れ・間隔の超過を節の順に失敗の item にして exit code 1 で終わり、読み飛ばしか sara check の項目の違反があるグラフと、有効な item の時刻を読めないグラフと、基準のリビジョンと比べられない実行では結果を出さずに exit code 2 で終わり、引数と出力が共通の規則に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [鮮度の契約のモジュールの単体のテスト](./freshness-contract-module-unit-tests.md) - 鮮度の契約のモジュールが、有効な item の時刻を読んで読めない値のすべてを理由とともに返し、generated.at と verified から基準時刻を決め、基準時刻より新しい上流を ID と relation の順に並べ、人の確認の無い item と期限切れと間隔の超過を契約と ID の順に返し、確認済みの item を選ぶことを単体のテストで確かめる
* [generated の更新漏れの契約のモジュールの単体のテスト](./generated-update-contract-module-unit-tests.md) - generated の更新漏れの契約のモジュールが、除く行を除いた本文と対の JSON を基準の側と比べ、改名した item の旧パスを同じ ID で探し、違うのに generated.at が時刻として同じ item を ID の順に返し、読めないものを基準の側と作業ツリーの側で分けて返すことを単体のテストで確かめる
* [git のモジュールの単体のテスト](./git-module-unit-tests.md) - git のモジュールが、基準のリビジョンと HEAD の merge-base のコミットを決め、作業ディレクトリからの相対パスで基準の側のファイルの内容と作業ツリーとの差分のパスを読み、解決できないリビジョンと merge-base の無いリビジョンと git の失敗を区別し、渡されたファイルの未コミットの変更を調べ、ファイル 1 つだけをコミットすることを単体のテストで確かめる
* [verify の受け入れテスト](./verify-acceptance-tests.md) - verify に item を渡した実行と対話が、端末からの実行でだけ、指された item の verified に人の確認を書いてそのファイルだけをコミットし、使えない識別子・未コミットの変更・読めない時刻・書き足せない形などでは何も書かずに exit code 2 で終わり、solution と use_case では記録の前に確認の問いを出し、渡されたコメントか設定のエディタで書いたコメントをコミットの本文にし、コミットに失敗したら元の内容に戻し、対話では起点の型と一覧か solution の枝から選ばせ、枝の item を最も長い経路の層の順に並べ、設定のビューアか標準出力で item を表示して、記録すると選ばれた item だけに書き、どの終わり方でもそこまでの記録をファイルごとにコミットし、引数と出力が共通の規則に従うことを、ビルドしたバイナリを疑似端末で実行する受け入れテストで確かめる
* [verify のモジュールの単体のテスト](./verify-module-unit-tests.md) - verify のモジュールが、quality の本文から確認の問いとして出す範囲を切り出し、エディタの初期の文面に item のパスと問いを # の行として載せ、コメントから受け方ごとに決まった行だけを除くことを単体のテストで確かめる
* [対話の候補を計算するモジュールの単体のテスト](./walk-module-unit-tests.md) - 対話の候補を計算するモジュールが、確認の対象が自分か下流に残る solution を ID の順に根の候補とし、型ごとの確認の対象をファイル名のバイト順に並べ、枝の 1 段の候補と、枝の確認の対象と、最も長い経路で決まるその順を計算することを単体のテストで確かめる
