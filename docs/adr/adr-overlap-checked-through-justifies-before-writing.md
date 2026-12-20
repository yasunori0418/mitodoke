---
id: "ADR-056659fa-098b-4957-9f88-e2b1e0a21c36"
type: adr
name: "ADR を起こす前に、同じ item を justifies している有効な ADR を確かめ、置き換えか独立かを決める"
description: "ADR を起こす前に、張る予定の item を既に justifies している有効な ADR の決定を読み比べ、1 つでも変えるなら置き換え、変えないなら独立した ADR として起こす。この規範は改訂の規範を持つ quality の item に置く。"
section: authoring
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
references:
  - "ADR-a5d227fb-d2fe-4c39-9386-3b862c4c2614"
  - "ADR-8d622d33-d655-4ed1-83df-f6b60b3874ef"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:02:00+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:05+09:00"
---
# ADR を起こす前に、同じ item を justifies している有効な ADR を確かめ、置き換えか独立かを決める

- ステータス: stable
- 日付: 2026-12-20
- 関連: [ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](adr-revised-by-whole-replacement-including-narrowing-and-readings.md), [ADR は単独で覆せる決定ごとに 1 本にする](adr-one-overturnable-decision-each.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定

## 背景

1 つの item を複数の ADR が `justifies` で決めている。後から起こした ADR が前の ADR の決定を狭め、広げ、
読み替えていても、起こす人が前の ADR を見ていなければ `supersedes` が張られない。そのまま 2 本が有効に残り、
食い違う決定を述べる。

## 決定

ADR を起こす前に、その ADR が `justifies` で張る item を既に `justifies` している有効な ADR を挙げ、
決定を読み比べる。有効な ADR は `deprecated` でないもので、`draft` を含む。

- 既存の ADR の決定を 1 つでも変えるなら、その ADR の置き換えとして起こす
- 変えないなら、独立した ADR として起こす

この規範は新しい quality の item にせず、改訂の規範を持つ
[設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) の「改訂は丸ごとの置き換えで表す」節に置く。

## 根拠

`justifies` は ADR から item への辺なので、同じ item を指す ADR は frontmatter から機械的に挙げられる。
主題の語で探すより、重なりの候補を漏らしにくい。

機械検証は、`supersedes` の先が `deprecated` であることしか見ない。張るべき `supersedes` が無いことは
検出できないので、起こす時点で人が決定を読み比べて確かめる。

## 棄却した代替案

### 重なりの確認の規範を新しい quality の item として起こす

改訂の規範が 2 本に分かれ、解こうとしている重なりを規範の側に作る。

### 改訂の規範の後継の ADR と 1 本にまとめる

重なりの確認は、改訂の定義とは別に覆せる決定である。1 本にまとめると、単独で覆せる決定ごとに 1 本にする
粒度に反する。
