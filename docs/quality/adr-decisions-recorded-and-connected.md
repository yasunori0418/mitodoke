---
id: "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
type: quality
name: "設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
depends_on:
  - "QA-6bf957d9-17d9-4660-92b7-ebd6eeb71a8c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:27:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:09:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:53:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:23:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:00+09:00"
---
# 設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる

## 仕様

設計判断を伴う変更は、その判断を ADR として記録する。

決定を記録しない、あるいは記録したが後続の改訂で一部だけが古くなった ADR を有効なまま残す状態は、
その ADR だけを読んだ人に「上書きされた内容」を最新仕様と誤読させる。本 item はその防止を規範として
固定する。

すべての ADR は、それが決めた item に `justifies` で 1 本以上接続する。

**「同じ変更の中で」**を条件に含めるのが要点になる。`deprecated` と `supersedes` も item への接続も、
後回しにしてよい形にすると守られなくなる。接続先の item が無いことは接続を空にする理由にならず、item を先に
起こすか、決定が定まっていないものとして ADR の粒度を解き直すかのどちらかになる。

接続を空のまま残さない規範は、**空を埋め忘れとして機械判定できる状態**を保つためにある。
接続の非空性は [ドキュメントグラフのトレーサビリティは機械的に検証する](document-graph-mechanically-verified.md) の機械検証が見つけ、`deprecated` と `supersedes` の対応は
`dev/tests/adr-supersede.sh` が見つける。どちらも frontmatter しか見ないので、置き換えで deprecated にする ADR の全決定に
後継が揃っているかは視野の外にあり、そこは人手のレビューで守る（判定の条件は下の
「deprecated にできる条件」節が持つ）。

ADR の粒度・本文の構成・統合と分割の手順・`justifies` の選定基準は本 item の規範に含めず、
[ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](adr-one-decision-four-sections-justifies-by-contribution.md) が持つ。
接続可能な型の一覧も本 item の規範に含めず、`docs/model.yaml` が持つ。
ステータス・出典・置き換え・採番の手引きは次の節に示す。

### ステータス

| ステータス | 意味 |
|---|---|
| `draft` | 検討中で、まだ決定していない |
| `stable` | 決定として有効 |
| `deprecated` | 後継の ADR に置き換えられた ADR と、提案を棄却した ADR |

`deprecated` の ADR には 2 種類ある。`supersedes` で指されていれば後継に置き換わった ADR で、
指されていなければ提案を棄却した記録になる。

### 出典（sources）

起点になった Issue など、item にできない外部の出典は frontmatter の `sources` に書く。
要素は `id` / `resource` / `title` の組にする。

- `resource` には出典の URL を書く
- `id` は 1 本の ADR の中で一意にする
- `title` には、URL を開かなくても出典の見当がつく文字列を書く

### 改訂は丸ごとの置き換えで表す

既存の ADR の決定を 1 つでも変えるときは、その ADR を部分的に書き換えず、**丸ごと新しい ADR として
書き直し、古い ADR を `deprecated` にする**。節単位の部分改訂を表す関係や、古い ADR への改訂注記は使わない。
部分改訂を積み重ねると、古い ADR のどこが生きているかを読者が注記から再構成しなければならなくなるため。

決定を狭める・広げる変更と、前の決定を「…と読む」と読み替える記述も、決定を変える改訂に当たる。
改訂として扱わないと、古い ADR だけを読んだ人が、もう有効でない範囲や読み方を最新の決定と受け取るため。

- `supersedes` は文書丸ごとの失効だけを表す。後継の ADR から置き換えた ADR へ張る
- `supersedes` で指された ADR は `deprecated` にする。この対応は frontmatter だけで機械的に確かめる
- 改訂を伴わない参照は `references` で表す。`supersedes` とは併用しない

#### 起こす前に重なりを確かめる

ADR を起こす前に、その ADR が `justifies` で張る item を既に `justifies` している有効な ADR（`deprecated` でないもの。
`draft` を含む）を挙げ、決定を読み比べる。

- 既存の ADR の決定を 1 つでも変えるなら、その ADR の置き換えとして起こす
- 変えないなら独立した ADR として起こし、関係する ADR は `references` で指す

確かめずに起こすと、前の決定を変えたことに気づかないまま、`supersedes` の無い改訂ができる。

#### deprecated にできる条件

古い ADR を置き換えて `deprecated` にできるのは、**古い ADR の全決定に後継が揃ったとき**だけ。後継は、
新しく起こした ADR か、別の有効な ADR に既にある決定のどちらでもよい。

後継が要るのは、いまも有効な決定である。完了した一回限りの作業を定めた決定と、撤回した決定には
後継が要らない。その決定は、冒頭に置く後継の一覧に「後継なし」と理由を添えて書く。

1 本の古い ADR を複数の新しい ADR へ分けて書き直す途中では、新しい ADR の本文の「- 起点:」の行に元の
ADR と節を書くにとどめ、`supersedes` はまだ張らない。最後の決定に後継が揃い、古い ADR を `deprecated` にする変更の
中で、全ての後継から `supersedes` をまとめて張る。

#### deprecated にした ADR に残すもの

置き換えで `deprecated` にした ADR は、本文も既存の注記も原文のまま残す。変えるのは、下の例外を除いて次の 3 つだけ。

- 本文のステータス行
- frontmatter の `status`
- 冒頭に置く後継の一覧（どの決定がどの ADR に移ったかを示すバナー）

例外として、後継から `supersedes` を張ると、`deprecated` の ADR の `references` をたどって後継へ戻る循環ができる
ときは、`deprecated` の ADR から、循環を作る `references` を外す。残すと、グラフの検査が循環として拒むため。
`deprecated` にする ADR が後継を直接指す場合も、以前から `deprecated` の ADR など、ほかの ADR を経由する場合も
含む。外すのは循環を断つのに要る行だけで、ほかの `references` は残す。

`justifies` も外さない。要件や設計の item の出典が古い ADR を指していても、その参照は経緯として
そのまま有効になる。

frontmatter の `generated` も変えない。後継の一覧は本文に加えるが、決定の記録としての本文は変わらないため。

#### 改訂に当たらない付け替え

次の 2 つは、有効な ADR の決定を変えないので改訂に当たらず、その ADR を書き直さずに行ってよい。

- 古い ADR の決定の全部か一部を既に持つ有効な ADR に、後継として `supersedes` を加える。加えた ADR の
  `references` に古い ADR があれば外す。張る時期は、古い ADR を `deprecated` にする変更の中とする
- `deprecated` にした ADR を指す有効な文書の本文のリンクと `references` を、その決定を引き継いだ後継へ
  張り替える

`deprecated` の文書の本文と `references` は張り替えない。`references` から外すことがあるのは、上の
「deprecated にした ADR に残すもの」の例外に当たるときだけである。

### 採番

ADR も他の item と同じく UUID で採番する。連番は並列の作業で同じ番号を取り合い、マージ後に
採り直しが要る。UUID ならこの衝突が構造的に起きない。

## 出典

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/quality/adr-decisions-recorded-and-connected.md) を写し、製品の形態に依らない文面に
直したもの。layat での運用の経緯は、原本の出典が持つ。
