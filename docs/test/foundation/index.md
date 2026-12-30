# foundation

## テスト条件（`test_condition`）

* [設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない](./config-read-from-working-directory.md) - 設定ファイルは、--config を省いた実行では作業ディレクトリからだけ読まれ、上のディレクトリは探されない
* [どのサブコマンドの --json も、exit code 2 でなければ results\[\] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes\[\] を出し、exit code 2 なら results\[\] を空にして誤りをトップレベルの errors\[\] に置く](./envelope-shape-by-subcommand-kind.md) - どのサブコマンドの --json も、exit code 2 でなければ results[] を subject.name が documents の 1 つの要素にまとめてサブコマンドの種類に合う dryRun と changes[] を出し、exit code 2 なら results[] を空にして誤りをトップレベルの errors[] に置く
* [指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる](./finding-code-and-status-follow-strength.md) - 指摘のコードの接頭辞、item の status、指摘の置き場所は、その指摘が exit code を 0 でなくするかで揃って決まり、契約名は強さに依らず同じになる
* [人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる](./human-record-only-from-terminal.md) - 人の確認と human: の generated.by は、標準入力と標準出力の両方が端末である実行でだけ書かれる
* [エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する](./implicit-inputs-recorded-in-info.md) - エンベロープは作業ディレクトリを workingDirectory に出し、読んだ設定ファイルの絶対パスと実際に使った暗黙の入力の値だけを info に記録する
* [exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す](./input-error-diagnostic-names-its-cause.md) - exit code 2 で終わるときの診断の文は、原因のオプション・環境変数・ファイルのパス・ref を名指す
* [文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](./item-key-and-label.md) - 文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる
* [check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない](./items-are-loader-returned-files.md) - check は sara-core が item として返したファイルだけを item として数え、frontmatter の無い文書を item にしない
* [gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ](./report-items-ordered-by-id.md) - gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ
* [sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する](./sara-dependent-results-match-expectations.md) - sara の挙動に依る入力の fixture に対して、mitodoke の結果と exit code は固定した期待と一致する
* [どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる](./subcommand-common-interface.md) - どのサブコマンドも --json と --help を受け付けて exit code を共通の規則のとおりに使い、index と model の --check は差分があれば exit code 1 で終わる
* [既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る](./text-output-in-english.md) - 既定の text 出力の見出しと診断の文は実行環境の言語の設定に依らず英語で出て、item の name と description は書かれた言語のまま出る
* [時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified\[\].at を違反にする](./timestamp-accepted-formats.md) - 時刻の読み取りは UTC オフセット付きの ISO 8601 を小数の秒と Z も含めて受け付け、現在時刻より先の generated.at と verified[].at を違反にする
* [時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす](./timestamp-compared-as-instant.md) - 時刻は文字列ではなく時刻として比べられ、UTC オフセットの違う時刻の順序を誤らず、表記だけが違う同じ時刻を同じとみなす
* [new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く](./timestamp-written-in-local-offset.md) - new と verify は、実行した環境のローカルの UTC オフセットを付けた秒までの同じ形で時刻を書く
* [ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](./unreadable-input-stops-processing.md) - ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない

## テストケース（`test_case`）

* [サブコマンドに共通の引数の読み取りの受け入れテスト](./cli-acceptance-tests.md) - 呼び分けの処理が、使い方の表示と引数の誤りを先に現れたほうで決め、引数の誤りを原因を名指す診断か --json のエンベロープで exit code 2 で終え、使い方と診断に色を付けないことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [サブコマンドに共通の部分のモジュールの単体のテスト](./cli-module-unit-tests.md) - サブコマンドに共通の部分のモジュールが、各モジュールの誤りを共通コードと原因を名指す文を持つ exit code 2 の誤りへ写し、引数の誤りに原因のトークンか引数の名前を添えることを単体のテストで確かめる
* [設定のモジュールの単体のテスト](./config-module-unit-tests.md) - 設定のモジュールが、--config で指したファイルか作業ディレクトリの設定ファイルだけを選んで上のディレクトリを探さず、リンクを解決しない絶対パスと相対パスを作り、設定を読んで知らないキー・規則に反する値・組み込みの定義を変える設定をステップごとに拒むことを単体のテストで確かめる
* [識別子のコマンドを実行するモジュールの単体のテスト](./human-id-module-unit-tests.md) - 識別子のコマンドを実行するモジュールが、段をシェルを通さずにつないで実行し、最後でない段の SIGPIPE を失敗に数えずに失敗した段を名指し、出力の末尾の改行を 1 つ除いて空・複数行・引用符・バックスラッシュの出力を拒むことを単体のテストで確かめる
* [読み込みを 1 つにまとめるモジュールの単体のテスト](./load-module-unit-tests.md) - 読み込みを 1 つにまとめるモジュールが、読み飛ばし・モデルを解釈できないこと・モデルの install の失敗・sara check の項目の違反を区別して返し、読み飛ばしのすべてを 1 つの誤りにまとめ、deprecated の文書を有効な item にしないことを単体のテストで確かめる
* [outturn のモジュールの単体のテスト](./outturn-module-unit-tests.md) - outturn のモジュールが、サブコマンドの種類と exit code 2 かどうかからエンベロープの外形を決め、指摘の強さからコードの接頭辞・item の status・置き場所を揃えて決め、汎用の text 出力と診断の文を作ることを単体のテストで確かめる
* [端末からの実行を判定するモジュールの単体のテスト](./terminal-module-unit-tests.md) - 端末からの実行を判定するモジュールが、標準入力と標準出力の両方が端末のときだけ端末からの実行とすることを単体のテストで確かめる
* [時刻のモジュールの単体のテスト](./time-module-unit-tests.md) - 時刻のモジュールが、受け付ける形だけを読んで形の違いと存在しない日時を区別し、時刻を時刻として比べ、日数を足し、渡された UTC オフセットで秒までの形を書くことを単体のテストで確かめる
