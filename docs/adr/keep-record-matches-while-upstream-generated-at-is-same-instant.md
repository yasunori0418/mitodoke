---
id: "ADR-37ca0d47-53ed-4b0f-b8c5-c4d73d0e0113"
type: adr
name: "据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる"
description: "記録が持つ上流の generated.at といまの上流の generated.at を時刻として比べ、等しいときだけ記録を候補に当て、当たらない記録は読むときに無視して自動では消さない。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
references:
  - "ADR-fc12224d-5990-4cac-bf2a-97b7d80f422b"
  - "ADR-ebb5a01a-8a40-4661-b253-7862b8b00afd"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:18:07+09:00"
---
# 据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md), [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

据え置きの記録は、判断したときの上流の `generated.at` を持つ
（[据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md)）。上流の本文はそのあとも変わりうる。
記録を、どの候補に、いつまで当てるかを決める必要がある。

## 決定

- 記録の下流と上流の組が候補の辺と同じで、記録が持つ上流の `generated.at` と、いまの上流の `generated.at` が等しいとき、記録がその候補に当たるとする
- 2 つの値は、文字列でなく時刻として比べる。記録には、上流の `generated.at` を書かれたままの値で残す
- 当たらなくなった記録と、消えた item や外れた辺の記録は、読むときに無視し、自動では消さない

## 根拠

据え置きの判断は、そのときの上流の本文を読んで下したものである。上流の本文がもう一度変われば、前の判断がいまの本文にも
当てはまるとは限らない。`generated.at` が同じあいだだけ当てれば、上流が変わった候補は、記録の無い候補に戻る。

時刻として比べるのは、時刻の比べ方の決定（[時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md)）と同じである。

## 棄却した代替案

### 文字列の一致で比べる

同じ時刻を別の UTC オフセットで書き直した上流で、記録が外れる。

### `fresh` が読むときに、当たらない記録を自動で消す

読むだけのサブコマンドが、ファイルを書くことになる。
