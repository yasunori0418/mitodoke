---
name: sara-docs
description: sara ドキュメントグラフの基盤知識・規約スキル。次のコンテキストが現れたら作業前に必ず読み込む — ① sara.toml と docs/model.yaml を持つリポジトリで docs/ 配下の item（YAML frontmatter に id / type / relation を持つ Markdown）を作成・編集・削除しようとしている。② REQ- / DSG- / RISK- / TC- / CASE- / TP- / QA- / INF- / UC- / SOL- / ADR- / UBQ- 形式の ID、または threatens / mitigates / covers / follows / derives_from / satisfies / refines / justifies といった relation が依頼・ファイル・エラーに現れた。③ sara / sara-new / sara-gap / sara-fresh / sara-keep / sara-verify コマンドを実行しようとしている、または sara check の orphan・broken reference エラーを直そうとしている。④ 要求・要件・設計・リスク・テスト条件・テストケース・ADR を「item として起こして」と依頼された。工程スキル（テスト計画・テスト分析など）が前提とする型・relation・ID・規範の置き場所の規約の一次の参照先。sara を使わないリポジトリの Markdown ドキュメント一般は対象外。
license: MIT
---

# sara-docs: sara ドキュメントグラフの基盤規約

sara（Requirements Knowledge Graph CLI）で管理する `docs/` の読み書きに共通する規約を
1 箇所に集めた基盤スキル。工程スキル（テスト計画・テスト分析など）はこの規約を前提にし、
ここと矛盾する出力をしない。

## 前提

- **sara は必須**。このスキルの対象リポジトリは `sara.toml` + `docs/model.yaml` を持ち、
  `sara check` が通ることを常時の不変条件とする（strict 有効なら orphan も error）。
  item を書き込んだら必ず `sara check` を回して green を確認してから完了とする。
- **1 ファイル 1 item**。工程単位の固定文書（`test-plan.md` のような 1 本もの）は作らない。
  全体像は文書ではなく `sara query` / `sara report matrix` で辿る。
- モデルは次の型セットに固定する（model.yaml がこの構造であることを前提にする）。

## 型セット

| 型 | prefix | ディレクトリ | 親（upstream relation）|
|---|---|---|---|
| solution | `SOL` | `docs/solution/` | なし（根）|
| use_case | `UC` | `docs/use-cases/` | solution（`refines`）|
| requirement | `REQ` | `docs/requirements/` | use_case（`derives_from`）|
| design | `DSG` | `docs/design/` | requirement / test_plan（`satisfies`）|
| quality | `QA` | `docs/quality/` | solution（`derives_from`）|
| test_plan | `TP` | `docs/test-plan/` | solution（`derives_from`）|
| infrastructure | `INF` | `docs/infrastructure/` | quality / design（`satisfies`）|
| adr | `ADR` | `docs/adr/` | なし（分離型。`justifies` で 1 本以上接続）|
| risk | `RISK` | `docs/risks/` | requirement / design（`threatens`）|
| test_condition | `TC` | `docs/test/…` | risk（`mitigates`）|
| test_case | `CASE` | `docs/test/…` | test_condition（`covers`）/ test_plan（`follows`）|
| ubiquitous_term | `UBQ` | `docs/ubiquitous-language/` | なし（relation を持たない根）|

テスト系 item（TC / CASE）を `docs/test/` 配下でどう区分けするか（サブディレクトリの
切り方）と、CASE の `resource`（テスト資産の正準表記）の規則はプロジェクト規約
（AGENTS.md 等）に委ねる。

親を持たない根は solution と adr と ubiquitous_term のみ。ubiquitous_term を除く
他の型は upstream relation を 1 本以上張る
（接続漏れは strict check の orphan error になる）。frontmatter は手書きせず
**`sara-new` で生成する**（`sara new` を包んで採番とファイル名規約の適用まで行う。
relation・型別フィールドはオプションで渡す。手順は
[references/sara-cli.md](references/sara-cli.md)）。型・フィールドの正本は各リポジトリの
`docs/model.yaml`（`sara schema` で確認できる）。

### OKF 互換のキー（`description` と `generated`）

- `sara-new` は `--` 以降に `--description`（item の 1 文の要約）が無いと起票を拒否する（exit 2）
- `sara-new` は frontmatter に `generated`（`by` と `at`）を付ける。`by` は環境変数
  `SARA_NEW_GENERATED_BY` から取り、未設定なら起票を拒否する（exit 2）。人なら
  `human:<GitHub ID>`、エージェントなら `claude-code/<モデル ID>` を設定してから呼ぶ
- **本文を変えたら `generated` の `by` と `at` を更新する**（`at` は UTC オフセット付きの
  ISO 8601。`date --iso-8601=seconds` の値）。frontmatter だけの変更や改名では更新しない
- 他のキー（`status` / `verified` / `stale_after` / `sources` / `resource`）の書き方は
  各リポジトリの `docs/model.yaml` のフィールド定義とそのコメントに従う

用語（ubiquitous_term）の引き方・執筆での使い方・起こし方は
[references/ubiquitous-language.md](references/ubiquitous-language.md)。

## forward の張り方（規範）

item は**上流から下流へ、親が先に在る順**で起こす。テスト系の系統なら:

1. REQ / DSG（仕様・設計）が在る
2. それを脅かす risk を起こし `threatens` を張る
3. risk を潰すテーマとして test_condition を起こし `mitigates` を張る
4. テーマを検証する実体として test_case を起こし `covers` を張る。従う計画へは `follows` で test_plan へ張る

relation は**起こした側（下流）の frontmatter に宣言する**（`sara check` の JSON も
宣言辺だけを持つ）。前工程の item が無いまま下流を起こさない — 無ければ前工程の実行を
提案して停止するのが工程スキルの原則。既存資産から下流を先に起こす逆算は規範外の
移行専用手順で、[references/reverse-import.md](references/reverse-import.md) に隔離する。

## ID 規約（フル UUIDv4）

- ID とファイル名の形式・フル ID を書く場所・散文での item への触れ方・ADR の採番は
  [フル ID は frontmatter と据え置きの記録だけに書き、散文では item にリンクで触れる](../../../docs/quality/full-ids-in-frontmatter-links-in-prose.md)。
- 起票は ADR を含め **`sara-new` コマンド**。採番とファイル名規約の適用、`sara new` の
  呼び出しまでを一手で済ませ、`id:` / `file:` の 2 行を返す。連番を手で振らない
  （並列レーンでの採番衝突を構造的に避けるため）。手順は
  [references/sara-cli.md](references/sara-cli.md)。
- ADR の規則のうち、粒度・本文の構成・`justifies` の選定基準は
  [ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](../../../docs/quality/adr-one-decision-four-sections-justifies-by-contribution.md)、
  ステータス・出典・起こす前の重なりの確認・改訂に当たる変更と `supersedes`・`deprecated`・採番は
  [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../../../docs/quality/adr-decisions-recorded-and-connected.md)。
- ADR を起こす前に重なりを確かめる手順と、既存の ADR を置き換える手順（後継の起票・`supersedes`・deprecated・
  リンクの張り替え・`generated`・確かめるコマンド）は [references/adr.md](references/adr.md)。

## risk の評価と優先度の導出

- threatens の張り先は [risk はまず requirement に張り、設計を差し替えると消える懸念だけを design に張る](../../../docs/quality/risk-attaches-to-requirement-by-default.md)。
- 採点の軸（likelihood・impact と、製品が足した軸）の採点と、`level` と test_condition の優先度の導出は
  [risk の level は likelihood と impact から導き、手で決めない](../../../docs/quality/risk-level-derived-from-likelihood-and-impact.md)。

## 規範の置き場所

規範は item の本文の `## 仕様` 節に置き、frontmatter に規範文を書かない。規則は
[規範は item の本文の仕様節に書き、文面の形は定めない](../../../docs/quality/norms-written-in-body-specification-section.md)。

## 機械的検出の使い分け

- **`sara check`** — グラフの整合（broken reference・duplicate ID・cycle・orphan）。
  書き込みのたびに回す。green が完了条件。
- **`sara-gap`** — valid なグラフの**未カバーと到達率**を 12 節で出す。工程の着手点リストとして使う
  （`unthreatened` = リスク識別の未着手（`threatens` も `risk_exempt` も無い `requirement`）、
  `unmitigated` = テスト分析の未着手、`uncovered` = テスト実装の未着手、
  `unfollowed` = `test_plan` への `follows` が無い `test_case`、
  `unsatisfied_quality` = `infrastructure` に `satisfies` されておらず `infrastructure_exempt` も無い `quality`、
  `exempt` = `risk_exempt` を持つ `requirement`（情報）、
  `reach` = `requirement`・`test_plan`・`quality` の到達率、
  `use_case_without_requirement` = 有効な `requirement` を 1 本も持たない有効な `use_case`、
  `requirement_under_deprecated_use_case` = 親の `use_case` がすべて `deprecated` の有効な `requirement`、
  `quality_characteristic_without_risk` = 有効な `risk` を 1 本も持たず、対象外にもしていない品質特性、
  `human_judgement` = `human_judgement` を持つ有効な `test_condition`（情報）、
  `exempt_quality` = `infrastructure_exempt` を持つ有効な `quality`（情報））。
  「有効な」は `status` が `deprecated` でないことを指し、`draft` を含む。
  exit 0 = 情報の節（`exempt`・`human_judgement`・`exempt_quality`）以外がすべて空で、到達率がすべて 1 / 1 = それ以外 / 2 = check 失敗。
- **`sara-fresh`**: valid なグラフから、`generated`・`verified`・`stale_after` で見て確かめ直しが要る item を 7 節で出す
  （`stale` = `refines` の上流の `generated.at` が自身の基準時刻より新しい item、
  `generated_not_updated` = `--base <ref>` を渡したときだけ出す節で、ref との merge-base から本文が変わったのに `generated.at` が変わっていない item、
  `unverified_high_risk` = `generated.at` 以降の `human:` の `verified` を持たない high の `risk`、
  `unverified_validation` = `generated.at` 以降の `human:` の `verified` を持たない `solution` と `use_case`、
  `expired` = `stale_after` が現在時刻より前の item、
  `stale_after_beyond_interval` = 間隔を決めた型の item のうち、`stale_after` が起点から間隔の日数より先のもの、
  `review_candidates` = `refines` のほかの relation の上流の `generated.at` が自身の基準時刻より新しい item（情報））。
  上流の item を書き換えた後に、下流で読み直す item を探すのに使う。結果は報告に留め、`verified` は自動で付けない。
  exit 0 = 情報の節（`review_candidates`）以外がどれも空 / 1 = それ以外 / 2 = check 失敗か frontmatter を読めない item がある、据え置きの記録のファイルが決まった形でない、`SARA_FRESH_NOW` を時刻として読めない、または `--base` の ref を解決できないか merge-base が無い。
- **`sara-keep`**: 見直しの候補を更新せずそのままにする判断を、据え置きの記録として書く。`sara-keep <item> --reason <文>` で、
  その item の候補のうち当たる記録の無い上流のすべてに 1 度に書く。`<item>` はフル ID かファイルのパス。書き先は
  `.mitodoke/keep.toml` で、`sara-fresh` が候補に添える。上流がもう一度変わると、記録は当たらなくなる。
  記録した者は `SARA_NEW_GENERATED_BY` から取り、`human:` で始まる値は拒む。コミットはしない。
  exit 0 = 書いた / 2 = 引数か記録した者の誤り、`sara-fresh` の失敗、書く候補の無い item（何も書かない）。
- **`sara-verify`**: 人の確認を記録する対話のコマンド。起点の型（`solution`・`adr`・`ubiquitous_term`）を選ぶ。
  `solution` では枝を選んで上流から順に、`adr` と `ubiquitous_term` では一覧から選んだ item を表示し、人が記録すると決めた item の
  `verified` に `human:` の要素を足して、ファイルごとにコミットする。人が端末で使うもので、エージェントは実行しない
  （stdin と stdout が端末でないと exit 2）。
- **`dev/tests/test-design-pair.sh`**: `technique` を持つ `test_condition` と、同じ slug の対の JSON
  （`<slug>.test-design.json`）の構造の契約を確かめる。孤立した JSON、JSON の欠け、`technique` の不一致、
  JSON として読めないファイル、Schema（`dev/schemas/test-design.schema.json`）に合わない JSON のどれかがあれば exit 1 を返す。
  `technique` を持つ `test_condition` か対の JSON を起こしたときと書き換えたときに回す。

CLI の詳しい使い方（`sara-new` による起票手順を含む）は
[references/sara-cli.md](references/sara-cli.md)。

### 見直しの候補を据え置く手順

上流の item を変えた作業の中で、次を行う。

1. `sara-fresh` の `review_candidates` から、変えた上流を指していて、その上流に据え置きの記録が無い下流を拾い、本文を読む
2. 直すと判断した下流は、その作業の中で直し、`generated` を更新する
3. 直さないと判断した下流は、その作業の中で `sara-keep` を、直さない理由を添えて実行する
4. 記録のファイル `.mitodoke/keep.toml` を、上流の変更と同じ PR に含める

`sara-keep` は、その item の当たる記録の無い候補の上流のすべてに同じ理由を書く。変えた上流のほかにも候補の上流があれば、
それらも読んでから実行する。
