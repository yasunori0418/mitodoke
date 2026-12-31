---
id: "ADR-a98e9f22-f145-482e-8838-0ee5e2218482"
type: adr
name: "frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む"
description: "frontmatter を YAML として読む層を 1 つ持ち、作業ツリーでは sara-core が返した item と読み飛ばしたファイルだけを読んで 1 つの読み込みの結果にし、generated の更新漏れの検査は git が返した基準の側の文書も同じ層で読む。"
section: product-scope
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
supersedes:
  - "ADR-25065d13-0bf8-468f-833c-10eab8f00c93"
references:
  - "ADR-c878c66c-7514-408a-be81-9cfbff159738"
  - "ADR-7622d793-a5fa-4fdf-bab7-554e90ccae14"
  - "ADR-6148aa84-0ec8-4109-80cf-ff48493173c0"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:48+09:00"
---
# frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む

- ステータス: stable
- 日付: 2026-12-30
- 関連: [item は sara-core の読み込みが返したファイルとし、mitodoke は自分で走査しない](items-are-files-returned-by-sara-core-loader.md), [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md), [更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける](renamed-item-found-by-same-id.md), GitHub Issue #218
- 起点: issue #218 の task A2 の実行中（2026-12-30）に確定。frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる ADR を書き直した

## 背景

OKF のキー（`generated`・`verified`・`stale_after`・`sources`）と、宣言の無いキーは、sara-core が返す item
（`Item`）に入らない。mitodoke はこれらを検査し、`generated` と `verified` を書く。

sara-core の `patch_frontmatter` は、文書の文字列と変更を受けて、変えるキーの entry だけを書き換えた文字列を
返す。ほかの行・コメント・引用符を残し、入れ子の `verified` も entry ごと置き換えて書ける。

generated の更新漏れの検査は、基準のリビジョンの側にある文書の `id` と `generated.at` も読む。基準の側の文書は、git が内容を返すもので、
sara-core が返す item のファイルでも、読み飛ばしたファイルでもない。

## 決定

frontmatter を YAML として読む層を 1 つ持つ。この層が作業ツリーで読むのは、sara-core が返した item のファイルと、読み飛ばした
ファイルだけにする。

generated の更新漏れの検査は、git が返した基準の側の文書の frontmatter も、この層で読む。読んだ結果は比べるためだけに使い、item の
集合に加えない。

この層は、`generated` と `verified` を書くための entry の文字列を作る。frontmatter の書き込みは sara-core の
`patch_frontmatter` で行い、この層はファイルを書かない。

どのサブコマンドも、sara-core の読み込みの結果と、この層の結果を合わせた、1 つの読み込みの結果を使う。
frontmatter を別の読み方で読む箇所を作らない。

## 根拠

sara-core の `Item` に入らないキーを読むには、mitodoke が frontmatter を自分で読むしかない。書く側は、
sara-core の `patch_frontmatter` が変えるキーのほかの行とコメントを残して書けるので、mitodoke は entry の文字列
を作るだけで済む。

読む層を 1 つにし、作業ツリーで読むファイルを sara-core が返したものと読み飛ばしたものに限れば、item の集合は
sara-core の読み込みと同じままになる。読み飛ばしたファイルも読むので、なぜ読めないかを示せる。基準の側の文書は item の集合に
加えないので、読んでもこの一致は崩れない。

どのサブコマンドも同じ読み込みの結果を使えば、サブコマンドの間で、同じ item の読み方が食い違わない。基準の側も同じ層で読めば、
比べる 2 つの側で、同じ frontmatter の読み方が食い違わない。

## 棄却した代替案

### mitodoke が自分で `docs/` を走査して frontmatter を読み、sara-core には item を渡すだけにする

走査と読み方を mitodoke が 1 か所で決められるが、sara の CLI と item の集合が食い違いうる。

### frontmatter のモジュールが YAML を自分で書き戻す

変えるキーのほかの行とコメントを残して書き戻す仕組みを mitodoke が持つことになる。sara-core の
`patch_frontmatter` は、変えるキーの entry だけを書き換えてほかの行・コメント・引用符を残し、入れ子の
`verified` も書けることを実験で確かめた。同じ仕組みを 2 つ持つ理由が無い。
