---
id: "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
type: requirement
name: "据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ"
description: "据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml に下流と上流の組ごとの表を 1 つずつ並べて持ち、上流の generated.at が同じ時刻のあいだだけ候補に当て、決まった形でないファイルは入力の誤りにする。"
section: inspection
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:30:03+09:00"
---
# 据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ

## 仕様

見直しの候補を更新せずそのままにする判断の記録を、据え置きの記録と呼ぶ。据え置きの記録は、設定ファイルのあるディレクトリの
`.mitodoke/keep.toml` の 1 つに、TOML で持つ。git で管理する。置き場所を変える設定のキーは持たない。

### ファイルの形

記録 1 件を、表の配列 `records` の表 1 つにして、平らに並べる。

| キー | 値 |
|---|---|
| `item` | 下流の item のフル ID |
| `upstream` | 上流の item のフル ID |
| `generated_at` | 判断したときの上流の `generated.at`。書かれたままの値を残す |
| `by` | 記録した者 |
| `at` | 記録した時刻。実行した環境のローカルの UTC オフセットを付けた秒までの形（例 `2026-11-23T13:45:23+09:00`）で書く |
| `reason` | 理由の文 |

- 下流と上流の組 1 つに、記録は 1 つだけにする。同じ上流を 2 つの relation で指すときも 1 つにする
- 表は下流の ID の順に、同じ下流の中は上流の ID の順に並べる。順は ID の文字のコードポイントの順とし、表のあいだに空行を入れない
- `generated_at` と `at` は、TOML の日時の型でなく文字列で持つ

### 候補への当て方

- 記録の下流と上流の組が候補の辺と同じで、記録の `generated_at` といまの上流の `generated.at` が等しいとき、記録がその候補に当たるとする
- 2 つの値は、文字列でなく時刻として比べる
- 当たらなくなった記録と、消えた item や外れた辺への記録は、読むときに無視し、自動では消さない
- 据え置きの記録は `verified` ではなく、基準時刻を動かさない

### 決まった形でないファイル

次のどれかに当たるファイルは、決まった形でないとする。`fresh` と `keep` は、入力の誤りとして exit code 2 で終わる。

- TOML として読めない。1 つの表の中で同じキーが重なるファイルも含む
- `records` が表の配列でない
- 要素に、`item`・`upstream`・`generated_at`・`by`・`at`・`reason` のどれかが無い
- 要素の `item`・`upstream`・`by`・`reason` が、空か文字列でない
- 要素の `reason` が空白だけである
- 要素の `generated_at`・`at` が、文字列でないか時刻として読めない
- 同じ下流と上流の組が 2 度ある
- 定めていないキーがある。`records` が無いファイルでも同じ

消えた item や外れた辺への記録も、形は確かめる。

次のファイルは受け付ける。

- ファイルが無いとき、空のとき、コメントだけのとき、`records` が無いとき、`records = []` のときは、記録が 0 件とする
- インラインの表の配列で書いた `records` は、`[[records]]` と同じに読む

## 出典

根拠の決定は次の ADR が持つ。

- [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](../adr/keep-records-in-one-toml-file-sorted-by-item-and-upstream.md)
- [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](../adr/keep-record-matches-while-upstream-generated-at-is-same-instant.md)
- [据え置きの記録を読めないとき、fresh と keep は入力の誤りで終える](../adr/malformed-keep-record-stops-fresh-and-keep.md)
- [フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](../adr/full-ids-written-only-in-frontmatter-and-keep-records.md)
- [keep は、渡された item の記録のうち、まだ当たっているものを残し、当たらないものを落として、上流ごとに 1 つだけにする](../adr/keep-preserves-matching-records-and-drops-unmatched-ones.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
