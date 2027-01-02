---
id: "ADR-c85c0904-78d8-4b49-8997-9402a965ab13"
type: adr
name: "フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる"
description: "フル ID は frontmatter の id と relation リストと据え置きの記録だけに書き、H1 は name だけ、省略形は使わない。本文の散文では item に Markdown リンクで触れ、リンクの直後に name を繰り返さない。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
  - "REQ-21b7d950-c68d-452e-9c3e-bc23b2498886"
supersedes:
  - "ADR-71df7cf4-e940-4705-84e2-1a41c1670eb2"
references:
  - "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:18:45+09:00"
---
# フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる ADR を書き直した

## 背景

item の ID は frontmatter の `id:` が持ち、グラフの検証はファイル名も H1 見出しも見ない。H1 見出しや
散文に ID を書かなくても、グラフの検証と問い合わせの結果は変わらない。

H1 見出しや散文にフル UUID があると、本文を開いて最初に目に入るのが乱数になり、文の途中も長い
UUID で途切れる。

リンクの直後に同じ name を鉤括弧や丸括弧で続けると、読み手は同じ語を二度読むことになる。

据え置きの記録は、下流の item と上流の item の組を、文書の外の 1 つのファイルに残す
（[据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md)）。
記録がどの item を指すかを書く手段が要る。

## 決定

フル ID（`<PREFIX>-<フル UUIDv4>`）を書くのは、frontmatter の `id:` と relation リスト、据え置きの記録だけにする。

- 据え置きの記録は、下流の item と上流の item をフル ID で指す
- item 本文の H1 見出しは `# <name>` とし、ID を書かない。8 文字の省略形は使わない
- 散文で item に触れるときは、`[item の name や自然な語句](相対パス)` の Markdown リンクにする。
  リンク文字列にも ID を書かない
- 散文では、リンクの直後に同じ name を鉤括弧や丸括弧で繰り返さない。繰り返しは契約テストが検出する

## 根拠

散文にフル ID を書くと読みづらい。item どうしの参照関係は frontmatter の relation が担保するので、
散文のフル ID は過剰である。Markdown リンクなら、読み手は item を名前で読める。H1 見出しが name
だけなら、本文の先頭で item の主張をそのまま読める。

据え置きの記録は機械が読み書きするもので、散文ではない。ID で指せば、item のファイルを改名しても記録は同じ item を指す。

ID を書く場所を絞っても、item は frontmatter の `id:` で特定できる。ID を grep すれば `id:` と
relation と据え置きの記録に当たり、問い合わせに渡しても同じ item に当たる。省略形に戻さないのは、グラフの検証が
見るのは正式な ID の一意性だけで、省略形を保つにはグラフの外の層を自前で保守し続けることになるため。

リンクの直後の繰り返しは二度読みになる。文字列の形で機械的に判定できるので、レビューの目に頼らず
契約テストに任せる。

リンクは item の改名で切れうる。ID を散文に書かない読みやすさのために、この代償は受け入れる。

## 棄却した代替案

### フル ID を書く場所の決まりを文書の中だけの話と読み、据え置きの記録を例外に挙げない

書く場所を frontmatter の `id` と relation だけにすると決めたまま、ほかのファイルにもフル ID を書くと、決定の文が偽になる。

### H1 見出しに ID を残す

本文の先頭で ID が分かるが、同じ ID は数行上の frontmatter にある。起票で生成する見出しも、
見出しから ID を読む仕組みも無いので、書き続ける手間に見合わない。
