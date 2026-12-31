---
id: "CASE-e64bc134-467b-4197-84e9-a789d470f928"
type: test_case
name: "new のサブコマンドのモジュールの単体のテスト"
description: "new のサブコマンドが、区切りの後のオプションを型のフィールドと relation に照らして書く値にし、使えない値と省いた必須のフィールドを拒み、generated.by の出どころを選び、値を字のまま雛形に埋め込み、書けなかった起票で作ったディレクトリを残さないことを、ステップごとの単体のテストで確かめる"
resource: "src/new.rs"
status: stable
covers:
  - "TC-3d327cc4-ebf7-45de-8297-23ed7702956d"
  - "TC-4de3cf88-d7c7-43f7-8a23-bfa4641dc2b2"
  - "TC-758d6dc5-d9ea-4bad-8147-6a2870b50b37"
  - "TC-03c93006-cbd9-4aee-a441-a21d9851f990"
  - "TC-24ab4707-d565-4a31-b886-52af07ae491e"
  - "TC-9505d7a6-ee68-4dbf-bcb5-907bc6cb6eef"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T19:48:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:05+09:00"
---

# new のサブコマンドのモジュールの単体のテスト

## 確かめること

`src/new.rs` の単体のテストは、区切りの後のオプションを読んで書く値にするステップ、`generated.by` の出どころを選ぶステップ、
雛形に値を埋め込むステップ、書けなかった起票の後始末を確かめる。次の test_condition の、引数と値で区別できるクラスを確かめる。

- [new は区切りの後のオプションで frontmatter の値と relation を受け取り、型の名前の別の綴りを受け、name を省けば slug を name にして、検査に違反しない frontmatter を書く](new-accepts-arguments-and-field-options.md)
- [new は区切りの後の型に無いオプションと使えない値、区切りの前の 2 回の --by を拒み、区切りの前の --json だけで誤りの出し方を決める](new-rejects-unusable-field-options.md)
- [new は使えない slug と既にある出力先を拒み、成功した起票は置き場所と slug から決まるファイルのほかに何も残さない](new-refuses-invalid-slug-and-existing-output.md)
- [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒み、持たない型ではそれらを省ける](new-rejects-missing-section-stale-after-quality-characteristic.md)
- [new は generated.by の出どころを引数、環境変数、端末からの実行に限る人の識別子の順に指定があるかで選び、選んだ出どころから値を得られなければ起票を拒む](new-generated-by-source-precedence.md)
- [generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む](generated-by-rejects-only-empty-quote-backslash-newline.md)

| ステップ | 確かめる入力と結果 |
|---|---|
| オプションの読み方 | `--opt value` と `--opt=value` が同じ値になる。二重引用符・バックスラッシュ・雛形の構文の文字の列を含む値を字のまま受ける。型に無いオプション、予約したキー（`--type`・`--verified`・区切りの前のオプションなど）、下線の綴り、短いオプション、`-` で始まらない引数を拒む |
| 値の検査 | 2 回のオプション、値の欠け、長さ 0 の値、制御文字（U+2028・U+2029・U+FEFF・U+FFFE・U+FFFF を含む）を含む値、選択肢に無い値、時刻でない値を拒む |
| 必須のフィールド | 省いた必須のフィールドは、モデルの仮の値があればその値を書き、無ければ拒む。必須のリストは仮の値があれば要素 1 つの列にする |
| リストと relation | 値を 1 つ以上受け、繰り返しで足し、`--id` を受ける。値の欠け、空の要素、選択肢に無い要素、ID の形でない relation の値、2 回の `--id` を 1 つずつ拒む。item を指すリストの、ID の形でない値も拒む |
| slug | 英小文字・数字・ハイフンだけからなり、ハイフンで始まらず、`index` でない slug だけを受け付ける。末尾のハイフンと `index` で始まるほかの値は受け付ける |
| `generated.by` の出どころ | `--by`、環境変数の順に指定があるかで選び、選んだ出どころの空の値と、二重引用符・バックスラッシュ・LF・CR を含む値を拒む。使えない値はどちらの出どころでも拒む。UTF-8 でない環境変数の値を拒む。空白だけの値とタブ・U+0001・U+007F を含む値は受け付ける。雛形の構文の文字の列を含む値は受け付ける |
| 雛形への埋め込み | `generated` と見出しを埋め込み、値の中のテンプレートの構文の `{` をすべて字として書く。`--by` の制御文字は escape してから埋め込む |
| 後始末 | 書けなかった起票と sara-core が拒んだ起票（ID の形でない `--id`）では、作ったディレクトリを残さない。途中のディレクトリを作れなかった起票でも残さない。書いたファイルへの 2 度目の起票は既にあることの誤りになる |

## 範囲

exit code、エンベロープ、置き場所の照合、端末からの実行は [new の受け入れテスト](new-acceptance-tests.md) が持つ。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
