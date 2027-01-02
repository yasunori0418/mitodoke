---
id: "TC-26254408-d5e8-4f61-bf19-6407cc47cc1c"
type: test_condition
name: "設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む"
description: "設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T10:25:17+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:35:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:02+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:35+09:00"
---

# 設定は定めたキーとその形だけを受け付け、知らないキーと規則に反する値を exit code 2 で拒む

## 検証のテーマ

設定ファイルが、定めたキーとその形の値だけを持つときに受け付けられ、定めていないキー、必須のキーの欠け、規則に反する値を
持つときに、ファイルを書かずに exit code 2 で拒まれることを確かめる。
[設定ファイルは YAML の mitodoke.yaml とする](../../requirements/config-file-format.md) が、定めていない項目を持つ設定と中身が
空の設定ファイルを不正な設定とし、省ける項目の空の値を省いたときと同じに扱うと定める。
[item の置き場所は、設定に持つ型ごとの置き場所と一致しなければならない](../../requirements/type-locations-in-config.md)、
[テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../../requirements/test-categories-from-config.md)、
[用語の別言語の名前のフィールドは設定で選んだ言語から生成する](../../requirements/term-name-languages.md)、
[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)、
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../../requirements/model-and-sara-toml-generated-from-config.md)、
[組み込みの定義は設定で削除も変更もできない](../../requirements/builtin-definitions-immutable.md)、
[人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../../requirements/human-id-command.md)、
[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md)、
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)、
[テスト資産の一覧は設定のコマンドとファイルから読み、併用した一覧の重複は失敗とする](../../requirements/test-asset-inventory-sources.md)、
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../../requirements/interactive-verification-walk.md) が、置き場所・区分の一覧の
有無・言語の値・間隔・section・独自の型のフィールドの名前・識別子のコマンドの段・対象外の品質特性の宣言・検査の強さ・更新漏れの
比較で除く行の先頭の文字列・テスト資産の出どころと除外・ビューアとエディタのコマンドの規則を定める。

拾う失敗の向きは [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md) の、キーの綴りの誤りや規則に反する値を受け付け、
誤った前提で検査や生成をする向きである。区分の一覧の形は
[生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される](section-values-follow-test-categories.md)、
導出表は [設定の導出表は、likelihood と impact を含む risk のフィールドの軸を持ち、low・medium・high の値の組のすべてをちょうど 1 回ずつ level に対応させるときだけ受け付けられる](risk-matrix-config-validated.md)、
独自の定義の書き方と伝播の宣言は
[mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](custom-definitions-in-model-yaml-syntax.md)、
組み込みの定義の変更は
[生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる](builtin-definitions-unchanged-by-config.md)、
対象外の品質特性の宣言の、9 つの値に無い特性・空の理由・同じ特性の重なりは
[gap は有効な risk を持たない品質特性を、設定で対象外と宣言したものを除いて enum の順に報告し、不正な宣言を拒む](../inspection/gap-quality-characteristics-reported-unless-declared-out.md)
が確かめるので、ここでは扱わない。

## テスト設計

技法は同値分割にした。確かめたいのはキーごとの受け付けと拒否で、キーごとの規則は互いに独立したクラスに分かれ、クラスの
組み合わせで結果が変わらない。因子「キーの有無と全体の形」の有効のクラス 3 つは同時に成り立たないので、1 つずつ別の
設定で受け付けを確かめる。ほかの因子の有効のクラスは、省けるキーをすべて持つ設定にまとめる。無効のクラスは 1 つずつ、
それ以外を有効にした設定で確かめる。理由を 2 つ以上まとめた無効のクラスは、理由ごとに test_case を選び、間隔の
「0 以下の値」は 0 を必ず含める。

文字列の欄（置き場所のパスと題、区分、言語、section の値と見出し、導出表の軸と行の値、伝播を宣言する relation、キーに書く型の
名前、識別子のコマンドの段の `command` と `args`、対象外の品質特性の宣言の特性と理由、検査の強さの契約名と強さ、列挙のコマンドの
段の `command` と `args`、ビューアとエディタの `command` と `args`、一覧のファイルのパス、テスト資産の除外の `resource` と `reason`、更新漏れの比較で除く行の先頭の文字列）の値の型は、欄ごとに test_case を選ぶ。導出表・区分の一覧・伝播の宣言も、値の型だけはここで確かめる。無効のクラスでは、
診断の文が YAML の読んだ種類（数値・真偽値・null）を名指し、引用符で囲むよう案内することも確かめる。引用符の無い数値は、64 ビットに
収まる値、64 ビットに収まらず 128 ビットに収まる整数、128 ビットにも収まらない整数を 1 つずつ選ぶ。2 つ目の整数の診断の文は、
種類の代わりに、YAML のライブラリが読めない理由を名指す。導出表の行の値のように、文字列として読めてもほかの規則で拒まれる欄が
あるので、有効のクラスは、設定全体の受け付けでなく、キーごとの規則を当てる前の値が書かれた文字と同じであることで確かめる。
独自の定義の中の文字列の欄は [mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](custom-definitions-in-model-yaml-syntax.md)
が確かめる。

検査の強さの「契約名に強さを書く」のクラスでは、構造の契約、つながりの欠け、見直しの義務の契約名を 1 つ以上ずつ選び、既定と違う強さと、既定と
同じ強さの両方を書く。「まだ実装していない検査の名前」のクラスは、当たる名前が無い間は展開しない。同じ契約名の重なりは、因子「キーの有無と全体の形」の「YAML のキーが重なる」のクラスで選ぶ。受け付けた
強さで `check` の結果が変わることは
[check は指摘ごとに、その検査の強さの設定か既定の強さで失敗か報告かを決め、単体の gap と fresh は該当をすべて失敗にする](../../test/inspection/check-applies-strength-per-inspection.md)
が確かめる。

更新漏れの比較で除く行の先頭の文字列は、受け付けと拒否だけをここで確かめる。受け付けた文字列の当て方は
[generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる](../freshness/generated-update-judged-by-body-and-instant.md)
が確かめる。

`viewer_command` と `editor_command` は規則が同じなので 1 つの因子にまとめ、class ごとに 2 つのキーのそれぞれで test_case を
選ぶ。キーを省いたときの対話の動作は
[verify の対話はビューアとエディタの設定が無くても警告を 1 回ずつ出して記録でき、item を渡した実行はエディタの設定が要るときだけ拒む](../freshness/verify-dialogue-falls-back-with-warnings-without-viewer-or-editor.md)
が確かめる。

同じ列挙のコマンドか同じ一覧のファイルを 2 回書いた設定は、受け付けることだけをここで確かめる。その資産が重複になることは
[テスト資産の一覧はすべての出どころを合わせて外した資産を除いた 1 つの一覧になり、同じ資産識別子が 2 か所以上の出どころから出れば失敗になる](../inspection/inventory-merges-sources-and-fails-on-duplicates.md)
が確かめる。

因子は上の要件の各項から取った。無効のクラスの設定は、不正な設定として、ファイルを書かずに exit code 2 で拒まれ、診断の文が
違反したキーを名指すことを確かめる。YAML として読めないファイルには名指せるキーが無いので、設定ファイルのパスと読めない理由を
名指すことを確かめる。中身が不正なときも、読んだ設定ファイルのパスをトップレベルの `info` の `configFile` に
記録することを確かめる。設定の誤りは最初に見つけた 1 つだけが報告されるので、無効のクラスを 2 つ持つ設定で、
報告が 1 つになることも確かめる。
