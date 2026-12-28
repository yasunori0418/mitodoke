---
id: "TC-9505d7a6-ee68-4dbf-bcb5-907bc6cb6eef"
type: test_condition
name: "generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む"
description: "generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-b66f195c-cf1f-49fc-88d9-a9837c2869ee"
  - "RISK-ebcb52c9-5184-4b17-b952-d92b097a5c54"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:18+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:23:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:17+09:00"
---

# generated.by は空の値と二重引用符・バックスラッシュ・改行を含む値だけを、new の入力と check の既存の item で同じく拒む

## 検証のテーマ

`generated.by` の値のうち、空の値と、二重引用符・バックスラッシュ・改行を含む値だけが拒まれることを
確かめる。拒む判定は、`new` の起票の入力と、`check` が既存の item を検査するときの 2 か所で同じになる。
値の書式（`human:` や `claude-code/` で始まるか）で判定が分かれないことも確かめる。空の値は長さ 0 の文字列
だけで、空白だけの値は受け付ける。改行は LF と CR の両方を指し、タブなどのほかの制御文字は受け付けて、二重引用符の中で
エスケープして書く。拒む値と 2 か所の判定は
[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../../requirements/generated-by-format.md) が定める。`generated.by` が null の item とキーが欠けた item は、空の値に数えず、
[OKF の定義に重ねて 5 つの制約を持つ](../../requirements/constraints-on-top-of-okf.md)
の違反として数えるので、この条件では扱わない。`new` が受け付けた値は、`generated.at` の値とともに二重引用符で
囲んで書くことも確かめる。書き方は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../../requirements/generated-by-source.md) が定める。

拾う失敗の向きは、[new が generated.by の出どころの優先順位か、拒む値の判定を誤る](../../risks/new-writes-wrong-provenance.md) のうち、拒むべき値を書く向きと、拒むべきでない値で起票を拒むか書式で
判定を分ける向きと、`generated` の値を二重引用符で囲まずに書く向きである。初めの向きでこの risk は採点されている。あわせて [check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](../../risks/structural-violation-passes-check.md) のうち、`check` が
既存の item の拒む値を見逃す向きを拾う。

## テスト設計

値を拒むか受け付けるかの 2 つに分かれ、それぞれのクラスから代表値を 1 つ選べば足りるので、
equivalence_partitioning を選んだ。クラスは [generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../../requirements/generated-by-format.md) の拒む値と、
[new が generated.by の出どころの優先順位か、拒む値の判定を誤る](../../risks/new-writes-wrong-provenance.md) が挙げる拒むべきでない値（スラッシュや空白を含む値）から取った。空白だけの値は、空の値を長さ 0 の文字列
だけとする要件の定めから、有効のクラスにした。改行は LF と CR を別のクラスにし、タブを含む値は、ほかの制御文字を拒まない
要件の定めから、有効のクラスにした。雛形の構文に当たる文字の列を含む値は、`new` が `generated` を雛形に埋め込んで書くので
有効のクラスに加え、書いた値を読み戻すと渡した値と同じであることを確かめる。
各クラスを、`new` の入力と、`check` が検査する既存の item の 2 つの経路に当てる。経路は valid の区別を
持たないので、因子にしていない。受け付けた値を二重引用符で囲んで書くことは、有効のクラスの `new` の起票の結果として
確かめるので、因子にしていない。
