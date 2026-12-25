# config-model

## テスト条件（`test_condition`）

* [生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる](./builtin-definitions-unchanged-by-config.md) - 生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる
* [設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む](./config-keys-and-values-validated.md) - 設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む
* [組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く](./contract-scope-for-custom-types.md) - 組み込みの名前を条件に持つ契約は組み込みの型の item だけに働き、型と置き場所の一致を含むそれ以外の契約は独自の型の item にも働く
* [mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](./custom-definitions-in-model-yaml-syntax.md) - mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む
* [生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ](./custom-types-get-status-and-stale-after-fields.md) - 生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ
* [model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ](./generated-model-holds-builtin-and-language-definitions.md) - model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ
* [生成した model.yaml は、型ごとの section に設定の値だけを許す](./generated-model-section-values-follow-config.md) - 生成した model.yaml は、型ごとの section に設定の値だけを許す
* [生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ](./generated-sara-toml-holds-model-scan-scope-and-validation.md) - 生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ
* [グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む](./graph-commands-read-model-built-from-config-not-committed-model-yaml.md) - グラフを読むサブコマンドは、コミットした model.yaml を読まず、設定から組み立てたモデルを読む
* [init が作るのは初期の mitodoke.yaml だけである](./init-creates-nothing-but-config-file.md) - init が作るのは初期の mitodoke.yaml だけである
* [init は書く先に何かがすでにあるとき、その内容を変えずに拒む](./init-refuses-existing-config.md) - init は書く先に何かがすでにあるとき、その内容を変えずに拒む
* [model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる](./model-check-detects-drift.md) - model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる
* [model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない](./model-writes-only-differing-files.md) - model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない
* [設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる](./risk-matrix-config-validated.md) - 設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる
* [生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](./section-values-follow-test-categories.md) - 生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される

## テストケース（`test_case`）

* [check のモジュールの単体のテスト](./check-module-unit-tests.md) - 既定の強さのもとで、生成した sara.toml の設定で sara-core の検証を呼んだ合否と、check の sara check の 8 つの契約の合否が、満たす集合・破る集合・warning だけを持つ集合で同じになることを単体のテストで確かめる
* [モデルの生成のモジュールの単体のテスト](./generate-module-unit-tests.md) - 設定を読んでから、組み込みの定義と合わせたモデルを組み立て、sara-core に読ませて確かめ、sara.toml の内容と走査の範囲を作るまでのステップを、ステップごとの単体のテストで確かめる
* [init の受け入れテスト](./init-acceptance-tests.md) - init が設定ファイルだけを作り、すでにあるファイル・ディレクトリ・シンボリックリンクを変えずに拒み、--config のパスに書き、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [model の受け入れテスト](./model-acceptance-tests.md) - model が違うファイルだけを書き、--check で差分のあるファイルを failed の item にして exit code 1 で終わり、不正な設定と無い設定ファイルを exit code 2 で拒み、引数と出力が共通の規則と実行環境の言語に依らない英語に従うことを、ビルドしたバイナリを実行する受け入れテストで確かめる
* [model のサブコマンドのモジュールの単体のテスト](./model-module-unit-tests.md) - model のサブコマンドが、生成物を今のファイルと比べて無いファイルと違うファイルだけを書くはずの変更にし、--check では書かずに差分の item にすることを、ステップごとの単体のテストで確かめる
