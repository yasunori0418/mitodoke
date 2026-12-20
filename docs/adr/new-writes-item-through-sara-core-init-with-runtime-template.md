---
id: "ADR-7487ca4d-c1de-4240-b17c-a48cbb04323a"
type: adr
name: "new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く"
description: "mitodoke new は入力の検査を済ませてから、type を除く値をすべて二重引用符で囲む frontmatter と generated と name の見出しだけの本文を出す型ごとの雛形を実行時に差し替え、採番・ID の重複の拒否・リストと relation の書き出し・読めることの確かめ・ファイルの作成を sara-core の起票に任せる。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-9cae52e3-5233-476c-9a3f-8b23cc7b9dab"
  - "ADR-99e8f2a9-0efa-4ea2-a9c0-3e41c3284fef"
  - "ADR-b43b260e-c3cb-4509-9da3-dbf6d2b39e51"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:30+09:00"
---
# new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる](new-numbers-ids-by-type-id-format-with-existing-items-graph.md), [new は frontmatter の type のほかの値をすべて二重引用符で囲んで書く](new-writes-values-double-quoted-except-type.md), [new が書く item の本文は `# <name>` の 1 行だけにする](new-writes-only-name-heading-as-body.md), [成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに何も残さない](new-leaves-only-written-item-file.md), [sara-core を呼ぶモジュールが包む関数と外へ渡す型](../design/sara-core-module-surface.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

sara-core は、item を起票してファイルに書く処理（起票）を持つ。起票は、型の ID の書式に従う採番、ID の形と重複の確かめ、
リストのフィールドと relation の書き出し、書く内容を読めることの確かめ、新しいファイルの排他の作成を行う。frontmatter と本文は
型ごとの雛形から描き、雛形は実行時に差し替えられる。

既定の雛形は、選択肢から選ぶ値と日時を引用符で囲まず、`generated` を書かず、英語の見出しと仮の文を本文に持つ。起票は、
選択肢に無い値を先頭の値に置き換え、型に無いフィールドを捨て、frontmatter の無い既存のファイルに frontmatter を書き加え、
失敗しても作ったディレクトリを残す。`mitodoke new` は、値を二重引用符で囲み、`generated` を書き、本文を `# <name>` の
1 行にすると決めている。

## 決定

`mitodoke new` は、sara-core の起票と、実行時に差し替えた型ごとの雛形で item のファイルを書く。

- 雛形は、`type` を除く値をすべて二重引用符で囲む frontmatter、`generated` の 2 行、`# <name>` だけの本文を出す
- 入力の検査（型に無いオプション、選択肢に無い値、時刻、制御文字、必須で仮の値の無いフィールドの欠け、`description` の欠け、
  既にある出力先）は、`new` が済ませてから起票を呼ぶ
- 採番、ID の重複の拒否、リストのフィールドと relation の書き出し、書く内容を読めることの確かめは、sara-core の起票が行う
- 無い親のディレクトリは `new` が先に作り、起票が失敗したら消す
- 雛形に値を埋めるときは、雛形の構文に当たる文字の列を必ず置き換え、テストで守る

承知した弱みは次の 3 つである。

- 既にある出力先を確かめてから書くまでの間にファイルが現れると、frontmatter の無いファイルには frontmatter を書き加える
- 値の置き換えを漏らすと、sara-core が異常終了する
- sara-core の frontmatter の雛形の写しを `mitodoke` が持つ。雛形の差し替えは、1 つのプロセスで 1 回だけできる

## 根拠

sara の起票と同じ処理を使えば、採番、ID の重複の拒否、リストのフィールドと relation の書き出しを、sara と同じ規則で
`mitodoke` でもできる。既定の雛形と異なる書き方（値の引用、`generated`、本文）は雛形の差し替えで、起票の置き換えと
書き加えの振る舞いは書く前の検査で避ける。

## 棄却した代替案

### 自前で書くまま、リストと relation の書き出しと ID の重複の確かめを加える

item のファイルを `mitodoke` が組み立てて 1 回で書く形に、足りない処理を加える案である。sara-core の起票と同じ処理を
もう 1 つ持つことになる。

### sara-core の frontmatter の生成だけを使う

選択肢の値と日時を引用符で囲めず、`type` のほかの値をすべて二重引用符で囲む決定を戻すことになる。
