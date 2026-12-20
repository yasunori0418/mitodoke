# ADR を起こす前の重なりの確認と、置き換えの手順

この文書は手順だけを持つ。規範は次の 2 本が持ち、食い違ったら規範が正しい。

- [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../../../../docs/quality/adr-decisions-recorded-and-connected.md)
  （以下「改訂の規範」）
- [ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](../../../../docs/quality/adr-one-decision-four-sections-justifies-by-contribution.md)
  （以下「粒度の規範」）

起票のコマンドの使い方は [sara-cli.md](sara-cli.md)、`generated` を更新する規則は [SKILL.md](../SKILL.md) の
「OKF 互換のキー」節が持つ。

## 1. 起こす前に確かめる

根拠: 改訂の規範の小節「起こす前に重なりを確かめる」。

1. 新しい ADR が `justifies` で張る予定の item を挙げる（粒度の規範の「`justifies` の選定基準」）
2. item ごとに、それを既に `justifies` している有効な ADR を挙げる

   ```bash
   rg -l -F '<item のフル ID>' docs/adr | xargs -r rg --files-without-match '^status: deprecated$' | sort
   ```

   - `draft` も有効な item に数えるので、`stable` に絞らず `deprecated` を除く
   - `xargs` の `-r` を外さない。1 本も当たらないときに、`rg` がカレントを丸ごと検索する
3. 挙げた ADR の「## 決定」節を読み、新しい決定と比べる。主題の語から探すときは
   `rg -n '<主題の語>' docs/adr/index.md` を使う（deprecated の ADR は末尾の節に分かれている）

あわせて、決定の節に書こうとしている内容を次の 2 点で見直す。

- ほかの ADR・要件・用語の item が既に持つ定義や規則は、書き写さずにリンクする（粒度の規範の「本文の構成」）
- 完了すれば効力を失う作業の指示（移行、改名、一度きりの書き直し）は、決定の節ではなく Issue に書く
  （[決定は adr に、作業は Issue に記録する](../../../../docs/adr/decisions-in-adr-work-in-issues.md)）

## 2. 置き換えか独立かを決める

根拠: 改訂の規範の「改訂は丸ごとの置き換えで表す」節と、粒度の規範の「粒度: 1 本に 1 つの決定」。

- 既存の ADR の決定を 1 つでも変えるなら、置き換える（3 章）。決定を狭める・広げる変更と、前の決定を
  「…と読む」と読み替える記述も、変更に数える
- 変えないなら、独立した ADR として起こす。関連する ADR には本文の「- 関連:」の行でリンクし、
  frontmatter の `references` で指す
- 迷ったら、粒度の規範の判定の問いを、新しい決定と古い決定の組に当てる

## 3. 置き換える

### 3-1. 古い ADR の決定を棚卸しする

粒度の規範の「統合と分割の手順」の 1〜3 に従って決定を数え、決定ごとに後継を決めた表を作る。

- 決定節の箇条書きのほかに、「細目は〜が持つ」のような置き場所の文と、棄却した代替案の節に書いた決定も
  1 つに数える（先例: `adr-supersedes-and-deprecated-status` の後継の一覧）
- 後継は、新しく起こす ADR か、別の有効な ADR に既にある決定のどちらかにする
- 「後継なし」にできる理由は、改訂の規範の「deprecated にできる条件」が挙げるものだけ。ほかの理由を作らない

### 3-2. 後継を起票する

```bash
ls docs/adr/<slug>.md   # 無いことを確かめる
sara-new adr <slug> docs/adr -- --name "<name>" --description "<要約>" \
  --section <値> --status stable \
  --justifies "<item のフル ID>" --supersedes "<古い ADR のフル ID>" --references "<ADR のフル ID>"
```

- `--supersedes` は、3-3 の時期に当たるときだけ渡す。`--references` は、指す ADR があるときだけ渡す
- `section` は古い ADR と同じ値を基本にする
- `justifies` は、古い ADR の `justifies` から、その決定に対応する item だけを引き継ぐ（「統合と分割の手順」の 4）
- 本文は「- ステータス:」「- 日付:」「- 関連:」「- 起点:」の 4 行と、背景・決定・根拠・棄却した代替案の 4 節にする
- 起点の行は「<作業>（<日付>）で確定。<古い ADR の name> ADR を書き直した」の形にする
  （先例: `written-files-kept-when-verify-viewer-or-model-write-fails`）
- `sources` には今回の起点の Issue を書く。古い ADR の `sources` は写さない

### 3-3. `supersedes` を張る

根拠: 改訂の規範の「deprecated にできる条件」と、小節「改訂に当たらない付け替え」。

- 時期: 古い ADR を deprecated にするコミットの中で、全ての後継からまとめて張る。複数の ADR へ分けて
  書き直す途中では張らず、新しい ADR の起点の行に元の ADR と節を書く
- 範囲: 後継が既存の有効な ADR のときも、その frontmatter に `supersedes` を加える。古い ADR の決定の
  全部を持つ ADR でも、一部だけを持つ ADR でも同じ（先例: `adr-issues-to-sources` の後継）
- 加えた ADR の `references` に古い ADR の ID があれば外す。空になったらキーごと消す
- 既存の ADR へ手で加えるときは、`justifies` → `supersedes` → `references` → `generated` の順に並べ、
  ID を二重引用符で囲む

`dev/tests/adr-supersede.sh` は、`supersedes` の先が deprecated であることだけを見る。全決定に後継が
揃っているかは、3-1 の表で確かめる。

### 3-4. 古い ADR を deprecated にする

根拠: 改訂の規範の「deprecated にした ADR に残すもの」。変えるのは、下の例外を除いて次の 3 つだけ。

- frontmatter の `status: deprecated`
- 本文の `- ステータス: deprecated`
- H1 の直後に置く後継の一覧

例外: `supersedes` を張る既存の ADR（3-3）の ID が古い ADR の `references` にあれば、その 1 行を外す。空になったらキーごと消す。
残すと `sara check` が `Circular reference detected` で失敗する。直接指していなくても同じ失敗が出たら、次のようにする。

1. 失敗の行に並ぶ ID から、後継へ戻る経路を挙げる。経路は 2 つ以上あることがある
2. 経路の上の deprecated の ADR（前から deprecated のものを含む）から、循環を断つのに要る `references` の行だけを外す。
   外す先へのリンクが、その ADR の本文に残っていることを確かめる
3. 有効な ADR の行を外さないと断てないときは、止まって報告する

後継の一覧は次の形で書く。日付は deprecated にした日にする。

```markdown
# <古い ADR の name>

> **廃止（YYYY-MM-DD）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - <決定の要約> → [<後継の name>](<後継の slug>.md)
> - <決定の要約> → <変えた点>決定に変えて [<後継の name>](<後継の slug>.md)
> - <決定の要約> → 後継なし（<理由>）

- ステータス: deprecated
```

- 3-1 の表の決定を全部載せる。決定が 1 つだけの ADR は `> - 全体 → [<後継の name>](<後継の slug>.md)` でよい
- リンク文字列は後継の `name` と一字一句同じにする

### 3-5. リンクと `references` の ID を張り替える

根拠: 改訂の規範の小節「改訂に当たらない付け替え」。

1. 古い ADR を指す箇所を全部挙げる

   ```bash
   rg -n '<古い slug>\.md' docs dev AGENTS.md README.md README.ja.md
   rg -n -F '<古い ADR のフル ID>' docs
   rg -n -F '<古い ADR の name>' docs dev AGENTS.md README.md README.ja.md   # リンクの無い名指しも挙がる
   ```

2. 張り替えない箇所を除く。`status: deprecated` の item（今回 deprecated にした ADR と、前から deprecated の
   item）、後継が持つ `supersedes` の ID と起点の行の名指し、生成物の `docs/adr/index.md` が当たる
3. 残りを、その文が触れている決定を引き継いだ後継へ張り替える
   - 本文のリンクは、パスとリンク文字列の両方を替える。リンクの前後に後継の `name` を繰り返さない
   - frontmatter の `references` は、古い ID を後継の ID に差し替える。既に後継の ID があれば、古い ID を消すだけにする
   - 古い ADR の決定そのものに触れている文など、張り替えると意味が変わる箇所は、張り替えずに止まって報告する

### 3-6. `generated` を更新するかを決める

根拠: 一般の規則は SKILL.md の「OKF 互換のキー」節。deprecated にした ADR は例外で、改訂の規範の
「deprecated にした ADR に残すもの」に従う。

| 変えたもの | `generated` |
|---|---|
| 新しく起こした ADR | `sara-new` が付ける |
| 本文のリンクを張り替えた有効な item | `by` と `at` を更新する |
| frontmatter だけを変えた item（`supersedes` の追加、`references` の差し替え） | 更新しない |
| deprecated にした ADR | 後継の一覧を本文に加えても更新しない |

`verified` は、どの場合も加えも消しもしない。

### 3-7. index.md を作り直す

`docs/adr/index.md` は手で直さず、生成し直す。独立した ADR を起こしたときも同じ。

```bash
nix develop '.?dir=dev#sara' -c dev/scripts/okf-index.sh
```

## 4. 検査する

新しいファイルを `git add` してから、`nix develop '.?dir=dev#sara'` のシェルで次を実行する。

```bash
sara check
dev/tests/adr-supersede.sh
dev/tests/link-text.sh
dev/tests/okf-frontmatter.sh
dev/scripts/okf-index.sh --check
sara-fresh --base main
```

- `sara-fresh` のほかは、どれも exit code 0 になること
- `sara-fresh` は節 2（`generated_not_updated`）が空であること。`stale` などほかの節には人の確認を待つ item が残ってよい。
  stack の途中のブランチでは、`--base` に直前のブランチを渡す
- 置き換えたときは 3-5 の `rg` を実行し直し、張り替えない箇所のほかに古い ADR を指す箇所が残っていないこと
