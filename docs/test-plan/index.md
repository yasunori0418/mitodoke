# テスト計画（`test_plan`）

* [CLI の受け入れは、写した契約テストで確かめる](./acceptance-by-copied-contract-tests.md) - mitodoke の CLI の受け入れは、写した契約テストで、result.info の下の JSON のキー・exit code・起票の id: と file: の 2 行を写した fixture と同じ期待で確かめ、要件と食い違う 1 つの期待だけを読み替える。
* [outturn への適合は受け入れテストで --json の出力のサンプルを schema に照らして確かめる](./outturn-conformance-by-schema-check.md) - outturn への適合を受け入れテストの範囲に入れ、mitodoke の --json の出力のサンプルを outturn の flake の lib.mkSchemaCheck で確かめ、item の id の導出は確かめない。
* [sara の挙動に依る検査は、mitodoke の結果を期待にして受け入れテストで確かめる](./sara-dependent-inspections-checked-by-mitodoke-results.md) - sara の挙動の回帰を別のレベルにせず、sara の挙動に依る検査は、sara の挙動を確かめた実験の入力を受け入れテストの fixture にして mitodoke の結果を期待にし、sara-core 自体が何を返すかは確かめない。
* [mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](./test-levels-and-scope.md) - mitodoke 自身のテストを 7 つの区分に分けて単体のテストと受け入れテストの 2 つのレベルで確かめ、受け入れテストは fixture だけに依って、写した契約テストの期待 141 行のうち 110 行を引き継ぐ。
