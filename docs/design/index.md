# 設計（`design`）

## 製品の範囲と構成

* [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](./acceptance-test-execution.md) - テスト計画 4 本が定めた受け入れテストの実行の仕方をまとめ、受け入れテストを Rust の統合テストとして置いてビルドの check で流す仕組みと、まだ無い部分を加える範囲を決める
* [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](./check-selects-contracts-then-applies-configured-strengths.md) - check の引数と処理の順、読み飛ばしと前段の違反があるグラフで働かせる契約、強さの付け方、sara の指摘の対象、item の並び、result.info と text の行、誤りの型、sara check と合否を比べる単体のテストを決める
* [サブコマンドが共通に使うモジュールが外へ公開する関数と型](./cli-common-module-surface.md) - 設定・outturn・時刻・端末のモジュールと呼び分けの処理が外へ公開する関数と型を、引数・戻り値・誤りの区別で決める
* [設定ファイルのキーと読み込みの検証](./config-file-keys-and-validation.md) - mitodoke.yaml のトップレベルのキー、キーごとの形と拒む規則、読み込みと検証のステップの関数、設定のモジュールが外へ公開する関数と型を決める
* [つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](./connection-contracts-shared-by-check-and-gap.md) - 契約のモジュールの形と、つながりの欠けの 8 つの契約名・該当の条件・指摘の文、数える辺、免除の欄の読み方、情報の一覧と到達率、外へ公開する関数と型を決める
* [誤りの型の書き方と、入力や環境の誤りへの写し](./error-types-and-run-error-mapping.md) - 誤りの型を thiserror の derive で書き、自分の誤りの型を入れ子で持ち、入力や環境の誤りへの写しをサブコマンドに共通の 1 か所に誤りの型ごとに書く規則と、誤りの variant から共通コードへの表を決める
* [fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする](./fresh-checks-premises-then-reports-review-obligations.md) - fresh の引数と処理の順、読めない時刻で止める誤り、節の順、上流を並べる info と text の行、更新漏れを検査しなかったことの記録、外へ公開する関数と型、誤りの型と共通コードを決める
* [gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](./gap-reports-connections-and-reach.md) - gap の引数と処理の順、失敗の強さの item と exit code、result.info のキー、text 出力の節の順と行、sara check の項目の違反で止まるときの誤り、外へ公開する関数と型と共通コードを決める
* [人の識別子を取るコマンドを段の列として設定から読み、シェルを通さずに実行して出力を検査する](./human-id-command-run-as-stages-without-shell.md) - 設定の human_id_command の段を前から順に直接起動して前の段の標準出力を次の段の標準入力につなぎ、最後の段の出力から人の識別子を作る共通のモジュールの関数・型・誤りを決める
* [index は設定と読み込んだ item から index.md の内容を組み立て、違うファイルだけを書くか、--check で差分と残ったファイルを報告する](./index-files-assembled-from-config-and-loaded-items.md) - index の処理の順、生成する index.md の集合と載せる item、本文と 1 行の組み立て、ファイルとの比べ方と書き込み、--check の報告、誤りの型と文と共通コードを決める
* [matrix は一覧の重複を確かめてから、資産ごとに test_case と risk までをたどり、対応表を result.info と text に出す](./matrix-lists-assets-with-linked-items.md) - matrix の引数と処理の順、テスト資産と test_case・test_condition・risk の対応の付け方、外へ公開する関数と型、重複したテスト資産を含む誤りの文と共通コードを決める
* [組み込みの定義と設定からモデルを組み立て、model と init がファイルを書く](./model-assembly-and-generated-files.md) - 組み込みの定義の置き場所、モデルの組み立てと生成物の内容、model と init の書き方と結果、生成・model・init のモジュールが外へ公開する関数と型を決める
* [CLI のモジュールを役割で分け、依存の向きを決める](./module-roles-and-dependency-direction.md) - CLI を 1 つの crate の中の役割ごとのモジュールに分け、モジュールの間の依存の向きと、実行中に呼ぶ外部のプロセスを決める
* [new は検査を通した起票を、実行時に差し替えた雛形と sara-core の起票で書く](./new-item-written-through-sara-core-init-with-runtime-template.md) - new の引数と区切りの後のオプションの読み方、検査の順と拒む規則、置き場所の照合、generated.by の出どころ、書く内容と差し替える雛形、sara-core の起票による書き込み、誤りの型と文と共通コードを決める
* [対の JSON は、technique の値で選んだ型に読み、読めないことと Schema に合わないことを区別して返す](./paired-json-read-into-type-chosen-by-technique.md) - 対の JSON を探すディレクトリ、JSON として読んでから technique の値で選んだ型に読む手順、6 つの技法の構造体と値の型、derive だけでは受け付ける形の塞ぎ方、外へ公開する関数と型を決める
* [結果エンベロープを outturn のモジュールで組み立てる](./result-envelope-assembly.md) - outturn のモジュールが outturn の crate を使って結果エンベロープを組み立て、subject・item と警告・kind とコード・changes と dryRun と label・info への記録を決まった形にし、text 出力もその結果から英語で作る
* [見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](./review-obligation-contracts-shared-by-check-and-fresh.md) - 見直しの義務の 6 つの契約名・該当の条件・指摘の文、人の確認と基準時刻の数え方、たどる relation、更新漏れの比べ方と除く行、git の呼び方と回数、外へ公開する関数と型、誤りの型と共通コードを決める
* [sara-core を使う箇所を 1 つのモジュールに集める](./sara-core-confined-to-one-module.md) - CLI は sara-core を crate として組み込み、sara-core を呼ぶ箇所を CLI の中の 1 つのモジュールに集める
* [sara-core を呼ぶモジュールが包む関数と外へ渡す型](./sara-core-module-surface.md) - sara-core を呼ぶモジュール・frontmatter の層・読み込みを 1 つにまとめるモジュールが外へ公開する関数と型を、引数・戻り値・中で呼ぶ sara-core の関数で決める
* [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](./structural-contracts-judged-per-item-or-on-whole-graph.md) - 構造の契約の 13 個の契約名と置くファイル、契約ごとの違反の条件と指摘の英語の文、ID の走査と level の導出の手順、契約の関数の入力、外へ公開する関数と型、単体のテストの方法を決める
* [端末からの実行の判定を共通のモジュールの 1 か所に置く](./terminal-run-detection.md) - stdin と stdout の両方が端末であることで端末からの実行を判定し、その判定を共通のモジュールに置いて verify と new で同じものを使う
* [テスト資産の一覧を設定の出どころから読み、行と種別を確かめて 1 つにまとめ、誤りをすべて返す](./test-asset-inventory-read-from-configured-sources.md) - 列挙のコマンドと一覧のファイルを設定の順に 1 回ずつ読み、行の形と種別を確かめて資産ごとにまとめる手順、見つけた誤りの並びと文と共通コード、一覧のモジュールが外へ公開する関数と型を決める
* [時刻の読み書きと比較を共通のモジュールに置く](./timestamp-reading-writing-and-comparison.md) - generated.at と verified[].at の時刻を受け付ける書式、書く書式、時刻としての比べ方を共通のモジュールの 1 か所に置き、検査と new と verify と fresh が同じものを使う
* [ドキュメントグラフの読み込みを 1 つの結果にまとめる](./unified-graph-loading.md) - sara-core の読み込みと frontmatter を読む層を合わせた 1 つの読み込みの結果を作り、item の定義、読み飛ばしとモデルを読めないときの扱い、有効な item の判定をそこに置く
* [verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](./verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md) - verify の対話の画面の文、番号の行入力、入力のスレッドと signal-hook、子の終わり方、設定のキーが無いときの動作と警告、エディタの文面、終わり方ごとのコミットと exit code、公開の項目と誤りを決める
* [verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](./verify-records-one-item-and-commits-through-git.md) - verify の引数の形、item の解決、拒む条件と順、コメントのオプション、verified の書き換え方、確認の問いの取り出し、git の 2 つの呼び方、結果、公開の項目、誤りの型と共通コードを決める
* [verify の対話は、根と枝を確認の対象が残る item から選ばせ、対象を最も長い経路の層の順に並べる](./verify-walk-selects-root-and-branch-and-orders-targets.md) - verify の対話の起点の型、根と段の候補、確認済みの印、確認の対象の範囲、最も長い経路で決める層、deprecated の除外と、それを計算する入出力の無いモジュールの公開の項目を決める
