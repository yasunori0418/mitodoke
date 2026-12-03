# inspection

## テスト条件（`test_condition`）

* [check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](./check-applies-strength-per-inspection.md) - check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする
* [check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](./check-fails-each-structural-contract-violation.md) - check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない
* [gap はすべての節で有効な item と、両端が有効な辺だけを数える](./gap-counts-only-active-items-and-edges.md) - gap はすべての節で有効な item と、両端が有効な辺だけを数える
* [gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない](./gap-excludes-design-from-uncovered.md) - gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない
* [check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる](./inspection-time-scales-linearly-with-graph.md) - check と fresh は git と設定のコマンドを文書の数に依らない回数だけ呼び、検査の時間は item の数にほぼ比例して伸びる
* [テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される](./inventory-line-read-as-id-kind-and-name.md) - テスト資産の一覧の各行は、資産識別子・種別・テスト名のタブ区切りとして読まれ、手順書とテストチャーターの種別がほかの資産と区別される
* [テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](./inventory-merges-sources-and-fails-on-duplicates.md) - テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる
* [check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる](./structural-contracts-apply-to-deprecated-items.md) - check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる
* [外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](./test-case-and-asset-one-to-one.md) - 外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る

## テストケース（`test_case`）
