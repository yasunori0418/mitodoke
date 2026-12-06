---
id: "ADR-45ec90f9-db2d-4e2b-9e82-79c53da9a073"
type: adr
name: "フル ID を frontmatter の id と relation だけに書き、散文では item にリンクで触れる"
description: "フル ID は frontmatter の id と relation リストだけに書き、H1 は name だけ、省略形は使わない。散文と specification・origin の文字列では item に Markdown リンクで触れ、リンクの直後に name を繰り返さない。"
section: ids-and-filenames
status: deprecated
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した"
justifies:
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
supersedes:
  - "ADR-12bab183-d9d7-4210-a45b-c4e6568f297b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:35:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:11:02+09:00"
---
# フル ID を frontmatter の id と relation だけに書き、散文では item にリンクで触れる

> **廃止（2026-12-06）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - フル ID を書くのは frontmatter の `id:` と relation リストだけにする → [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md)
> - H1 は `# <name>` とし、8 文字の省略形は使わない → [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md)
> - 散文では item に Markdown リンクで触れ、リンク文字列にも ID を書かない → [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md)
> - `specification` / `specification_ja` / `origin` の文字列の中でもリンクにする → 後継なし（撤回。frontmatter にこれらの文字列を持たなくなった。[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)、[ADR の起点は本文の起点の行にだけ書き、frontmatter に持たない](adr-origin-written-only-in-body-line.md)）
> - リンクの直後に同じ name を繰り返さず、契約テストが検出する → [フル ID を frontmatter の id と relation だけに書き、本文では item にリンクで触れる](ids-written-only-in-frontmatter-links-in-body.md)

- ステータス: deprecated
- 日付: 2026-11-30
- 関連: [フル ID は frontmatter だけに書き、item にはリンクで触れる](full-ids-in-frontmatter-only.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した

## 背景

item の ID は frontmatter の `id:` が持ち、グラフの検証はファイル名も H1 見出しも見ない。H1 見出しや
散文に ID を書かなくても、グラフの検証と問い合わせの結果は変わらない。

H1 見出しや散文にフル UUID があると、本文を開いて最初に目に入るのが乱数になり、文の途中も長い
UUID で途切れる。`specification` / `specification_ja` / `origin` は YAML の文字列だが、人はここも
文章として読む。

リンクの直後に同じ name を鉤括弧や丸括弧で続けると、読み手は同じ語を二度読むことになる。

## 決定

フル ID（`<PREFIX>-<フル UUIDv4>`）を書くのは、frontmatter の `id:` と relation リストだけにする。

- item 本文の H1 見出しは `# <name>` とし、ID を書かない。8 文字の省略形は使わない
- 散文で item に触れるときは、`[item の name や自然な語句](相対パス)` の Markdown リンクにする。
  リンク文字列にも ID を書かない
- `specification` / `specification_ja` / `origin` の文字列の中で item に触れるときも、
  `[item の name](item のディレクトリからの相対パス)` の Markdown リンクにする
- 散文では、リンクの直後に同じ name を鉤括弧や丸括弧で繰り返さない。繰り返しは契約テストが検出する

## 根拠

散文にフル ID を書くと読みづらい。item どうしの参照関係は frontmatter の relation が担保するので、
散文のフル ID は過剰である。Markdown リンクなら、読み手は item を名前で読める。H1 見出しが name
だけなら、本文の先頭で item の主張をそのまま読める。

`specification` / `specification_ja` / `origin` も同じ形にすれば、書き方が 1 つで済む。

ID を書く場所を絞っても、item は frontmatter の `id:` で特定できる。ID を grep すれば `id:` と
relation に当たり、問い合わせに渡しても同じ item に当たる。省略形に戻さないのは、グラフの検証が
見るのは正式な ID の一意性だけで、省略形を保つにはグラフの外の層を自前で保守し続けることになるため。

リンクの直後の繰り返しは二度読みになる。文字列の形で機械的に判定できるので、レビューの目に頼らず
契約テストに任せる。

リンクは item の改名で切れうる。ID を散文に書かない読みやすさのために、この代償は受け入れる。

## 棄却した代替案

### H1 見出しに ID を残す

本文の先頭で ID が分かるが、同じ ID は数行上の frontmatter にある。起票で生成する見出しも、
見出しから ID を読む仕組みも無いので、書き続ける手間に見合わない。

### `specification` だけ slug のコードスパンをリンク文字列にする

規範文を英語だけで書けるが、リンクの書き方が 2 通りになる。slug から name を引く手間も読み手に残る。
