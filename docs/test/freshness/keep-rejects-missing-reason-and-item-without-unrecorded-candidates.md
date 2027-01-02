---
id: "TC-05412e8f-5a55-4ec0-93d3-abe1ed5d3570"
type: test_condition
name: "keep は、理由が無いときと、当たる記録の無い見直しの候補が無い item では、何も書かずに exit code 2 で終わる"
description: "keep は、理由が無いときと、当たる記録の無い見直しの候補が無い item では、何も書かずに exit code 2 で終わる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-5114590f-1567-4729-a5e4-dd8bd44bb07f"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
---
# keep は、理由が無いときと、当たる記録の無い見直しの候補が無い item では、何も書かずに exit code 2 で終わる

## 検証のテーマ

`keep` が、理由が無いときと、当たる記録の無い見直しの候補が無い item を渡されたときに、何も書かずに exit code 2 で終わることを確かめる。
有効な item の時刻を読めないときも、渡した item と関わりの有無に依らず、同じに終わることを確かめる。規則は
[keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する](../../requirements/keep-records-review-candidates-with-reason.md)
が定める。

拾う失敗の向きは
[keep が、候補でない上流や誤った actor や理由の無い記録を書くか、当たる記録を失わせる](../../risks/keep-writes-wrong-or-unattributed-record.md)
の次の 2 つである。

- 2 つめのうち、`refines` の上流に書く向き
- 3 つめ: 理由の無い記録を書くか、書く候補の無い item で誤りにせずに終わるか、時刻を読めない有効な item があるのに止まらない

読み飛ばしたファイルと `sara check` の項目の違反で `keep` が止まることは
[ファイルの読み飛ばしとモデルを読めないことは強さの設定に依らず読み込みの前提として扱われ、sara check の項目の違反は gap・fresh・verify を止め、欠けたグラフのまま検査も書き込みも進まない](../foundation/unreadable-input-stops-processing.md)
が確かめる。

## テスト設計

技法は同値分割にする。拒むかは、理由、渡した item、item の指し方、グラフにある item の時刻のそれぞれで決まり、どれか 1 つが無効なら拒む。無効の class は、ほかの
因子を有効の class にして 1 つずつ確かめる。

- 理由: 改行とタブを含む文と、二重引用符とバックスラッシュを含む文は受け付け、書いた `reason` を TOML として読むと渡した文と同じになることを確かめる。
  2 つの文字を並べた class では、文字ごとに test_case を選ぶ。空白だけの理由には、空の文字列も
  含める
- 渡した item: 候補が無い item には、新しい上流を持たないものと、`refines` の上流だけが新しい再確認待ちのものと、`deprecated` のものを分けて
  選ぶ。候補の上流のすべてに当たる記録がある item では、いまある記録が変わらないことを確かめる。
  候補が無い item と、すべてに当たる記録がある item では、渡した item の当たらなくなった記録もファイルに置き、落とされないことを
  確かめる
- グラフにある item の時刻: 読めない形の class は
  [fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
  と同じ 5 つにする。読めない時刻は、渡した item と、渡した item と関わりの無い item の
  それぞれに持たせる。`deprecated` の item が持つときは止まらない
- item の指し方: `verify <item>` と同じに決まる。ID の一部は、完全に一致しないので見つからない

どの無効の class でも、記録のファイルが実行の前と同じ状態で残ることを、ファイルが無い場合とある場合で確かめる。
当たる記録がある item の class は、ファイルがある場合だけで確かめる。
