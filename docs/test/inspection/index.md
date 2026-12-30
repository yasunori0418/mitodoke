# inspection

## テスト条件（`test_condition`）

* [check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](./check-applies-strength-per-inspection.md) - check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする
* [check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](./check-fails-each-structural-contract-violation.md) - check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない
* [check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ](./check-items-target-document-to-fix-in-contract-order.md) - check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ
* [check は、読み飛ばしたファイルか検証の前段の違反があるグラフで item 1 つで判定できる契約だけを働かせ、働かせなかった契約の名前を結果に記録する](./check-runs-single-item-contracts-on-partial-graph.md) - check は、読み飛ばしたファイルか検証の前段の違反があるグラフで item 1 つで判定できる契約だけを働かせ、働かせなかった契約の名前を結果に記録する
* [gap はすべての節で有効な item と、両端が有効な辺だけを数える](./gap-counts-only-active-items-and-edges.md) - gap はすべての節で有効な item と、両端が有効な辺だけを数える
* [gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない](./gap-excludes-design-from-uncovered.md) - gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない
* [gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う](./gap-leaves-out-exempt-items-and-ignores-empty-values.md) - gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う
* [gap は有効な risk を持たない品質特性を、設定で対象外と宣言したものを除いて enum の順に報告し、不正な宣言を拒む](./gap-quality-characteristics-reported-unless-declared-out.md) - gap は有効な risk を持たない品質特性を、設定で対象外と宣言したものを除いて enum の順に報告し、不正な宣言を拒む
* [gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない](./gap-reach-ratios-count-reached-chains.md) - gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない
* [gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す](./gap-text-shows-info-sections-and-reach.md) - gap の text 出力は、つながりの欠けのあとに空でない情報の一覧と到達率を、--json と同じ名前と値で出す
* [check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる](./inspection-time-scales-linearly-with-graph.md) - check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる
* [テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される](./inventory-line-read-as-id-kind-and-name.md) - テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される
* [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](./inventory-merges-sources-and-fails-on-duplicates.md) - テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる
* [matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す](./matrix-lists-active-links-and-unmatched-assets-and-cases.md) - matrix は、外していない資産と有効な test_case を対応の有無に依らず決まった一覧に出し、有効な test_condition と risk だけをつないで、決まった並びで --json と text に出す
* [check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる](./structural-contracts-apply-to-deprecated-items.md) - check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる
* [テスト資産の出どころは設定ファイルのあるディレクトリを基点にすべて読まれ、読めない出どころと崩れた行の誤りはすべて出どころを名指して並び、契約を働かせないグラフでは読まれない](./test-asset-sources-read-fully-or-all-errors-reported.md) - テスト資産の出どころは設定ファイルのあるディレクトリを基点にすべて読まれ、読めない出どころと崩れた行の誤りはすべて出どころを名指して並び、契約を働かせないグラフでは読まれない
* [外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](./test-case-and-asset-one-to-one.md) - 外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る

## テストケース（`test_case`）

* [check の受け入れテスト](./check-acceptance-tests.md) - check が構造の契約の違反を失敗、つながりの欠けと見直しの義務を報告の item にし、契約ごとの強さの設定に従い、読み飛ばしか検証の前段の違反があるグラフで働かせなかった契約と、基準のリビジョンが無くて検査しなかった更新漏れを記録し、直す文書かファイルを契約の順と key の順に並べ、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [つながりの欠けの契約のモジュールの単体のテスト](./connection-contract-module-unit-tests.md) - つながりの欠けの契約のモジュールが、有効な item と組み込みの型の有効な item が張った辺だけから 8 つの契約の違反を決め、免除の一覧と到達率を同じ数え方で返すことを単体のテストで確かめる
* [frontmatter の契約のモジュールの単体のテスト](./frontmatter-contract-module-unit-tests.md) - frontmatter の形、宣言の無いキー、OKF のキーの形と値、OKF に重ねる制約の 4 つの契約が、item 1 つと型の定義と現在時刻から違反を決め、決めた文と並びで返すことを単体のテストで確かめる
* [gap の受け入れテスト](./gap-acceptance-tests.md) - gap がつながりの欠けの 8 節を失敗の item にして exit code 1 で終わり、免除の一覧と到達率を exit code を変えない情報として出し、読み飛ばしか sara check の項目の違反があるグラフと不正な設定では結果を出さずに exit code 2 で終わり、コミットした model.yaml を読まず、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [テスト資産の一覧のモジュールの単体のテスト](./inventory-module-unit-tests.md) - 設定の列挙のコマンドと一覧のファイルを設定ファイルのあるディレクトリを基点にすべて読み、行を資産識別子・種別・テスト名に分けて資産ごとに出どころとともにまとめ、読めない出どころと崩れた行と種別の食い違いをすべて、出どころと行番号を名指して返すことを単体のテストで確かめる
* [item 単体の契約のモジュールの単体のテスト](./item-contract-module-unit-tests.md) - ID の置き場所、risk の level の導出、型と置き場所の一致の 3 つの契約が、item 1 つと設定と型の定義から違反を決め、決めた文と並びで返すことを単体のテストで確かめる
* [辺の契約のモジュールの単体のテスト](./link-contract-module-unit-tests.md) - supersedes の先と、test_case の covers と follows の 2 つの契約が、item の列と辺から違反を決め、決めた文と並びで返すことを単体のテストで確かめる
* [matrix の受け入れテスト](./matrix-acceptance-tests.md) - matrix がテスト資産ごとに有効な test_case・test_condition・risk の対応を出し、対応の付かないものも載せ、sara check の項目の違反では止まらず、一覧を作れないとき・重複・読み飛ばしでは exit code 2 で終わり、引数と出力が共通の規則に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [サブコマンド matrix のモジュールの単体のテスト](./matrix-module-unit-tests.md) - matrix のモジュールが、有効な test_case を設定の除外・一覧の資産・一覧に無い資産のどれか 1 つに 1 回ずつ載せ、covers と mitigates の辺の先の有効な item だけを ID の順に並べ、重複した資産をすべて誤りにすることを単体のテストで確かめる
* [テスト資産の契約のモジュールの単体のテスト](./test-asset-contract-module-unit-tests.md) - test_case とテスト資産の 1:1 と、テスト資産の重複の 2 つの契約が、item の列と除外を当てる前の一覧と設定の除外から違反を決め、資産・文書・設定ファイルを対象に、決めた文と並びで返すことを単体のテストで確かめる
* [対の JSON の契約のモジュールの単体のテスト](./test-design-contract-module-unit-tests.md) - テスト設計の対の JSON の契約が、test_condition の列と読んだ JSON の列から 5 つの違反を決め、文書か JSON のファイルを対象に、決めた文と並びで返すことを単体のテストで確かめる
* [対の JSON を読むモジュールの単体のテスト](./test-design-module-unit-tests.md) - テスト設計の対の JSON を決めたディレクトリの直下だけで探し、6 つの技法の型に読み、JSON として読めないことと Schema に合わないことを区別して返すことを単体のテストで確かめる
