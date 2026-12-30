---
id: "ADR-25065d13-0bf8-468f-833c-10eab8f00c93"
type: adr
name: "frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる"
description: "frontmatter を YAML として読む層を 1 つ持ち、sara-core が返した item と読み飛ばしたファイルだけを読んで書き込みの entry の文字列を作り、どのサブコマンドもこの 2 つを合わせた 1 つの読み込みの結果を使う。"
section: product-scope
status: deprecated
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
supersedes:
  - "ADR-0f884c6d-5be5-4b57-8ae1-473fbfed76d9"
  - "ADR-62978a60-3840-447c-8fef-382f78b98320"
references:
  - "ADR-c878c66c-7514-408a-be81-9cfbff159738"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-12T17:12:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:39+09:00"
---
# frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - この層は、sara-core が返した item のファイルと、読み飛ばしたファイルだけを読む → 作業ツリーに限り、更新漏れの検査は基準の側の文書も同じ層で読む決定に変えて [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)
> - そのほかの決定のすべて（entry の文字列を作ること、ファイルを書かないこと、1 つの読み込みの結果を使うこと、別の読み方で読む箇所を作らないこと） → [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)

- ステータス: deprecated
- 日付: 2026-12-12
- 関連: [frontmatter を読む層を 1 つ持ち、読み込みを 1 つにまとめる](single-frontmatter-layer-and-unified-loading.md), [item は sara-core の読み込みが返したファイルとし、mitodoke は自分で走査しない](items-are-files-returned-by-sara-core-loader.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-12）で確定。frontmatter を読む層を 1 つ持ち、読み込みを 1 つにまとめる ADR を書き直した

## 背景

OKF のキー（`generated`・`verified`・`stale_after`・`sources`）と、宣言の無いキーは、sara-core が返す item
（`Item`）に入らない。mitodoke はこれらを検査し、`generated` と `verified` を書く。

sara-core の `patch_frontmatter` は、文書の文字列と変更を受けて、変えるキーの entry だけを書き換えた文字列を
返す。ほかの行・コメント・引用符を残し、入れ子の `verified` も entry ごと置き換えて書ける。

## 決定

frontmatter を YAML として読む層を 1 つ持つ。この層は、sara-core が返した item のファイルと、読み飛ばした
ファイルだけを読む。

この層は、`generated` と `verified` を書くための entry の文字列を作る。frontmatter の書き込みは sara-core の
`patch_frontmatter` で行い、この層はファイルを書かない。

どのサブコマンドも、sara-core の読み込みの結果と、この層の結果を合わせた、1 つの読み込みの結果を使う。
frontmatter を別の読み方で読む箇所を作らない。

## 根拠

sara-core の `Item` に入らないキーを読むには、mitodoke が frontmatter を自分で読むしかない。書く側は、
sara-core の `patch_frontmatter` が変えるキーのほかの行とコメントを残して書けるので、mitodoke は entry の文字列
を作るだけで済む。

読む層を 1 つにし、読むファイルを sara-core が返したものと読み飛ばしたものに限れば、item の集合は
sara-core の読み込みと同じままになる。読み飛ばしたファイルも読むので、なぜ読めないかを示せる。

どのサブコマンドも同じ読み込みの結果を使えば、サブコマンドの間で、同じ item の読み方が食い違わない。

## 棄却した代替案

### mitodoke が自分で `docs/` を走査して frontmatter を読み、sara-core には item を渡すだけにする

走査と読み方を mitodoke が 1 か所で決められるが、sara の CLI と item の集合が食い違いうる。

### frontmatter のモジュールが YAML を自分で書き戻す

変えるキーのほかの行とコメントを残して書き戻す仕組みを mitodoke が持つことになる。sara-core の
`patch_frontmatter` は、変えるキーの entry だけを書き換えてほかの行・コメント・引用符を残し、入れ子の
`verified` も書けることを実験で確かめた。同じ仕組みを 2 つ持つ理由が無い。
