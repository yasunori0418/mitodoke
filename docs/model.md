# sara モデル（docs/model.yaml）の読み方

`docs/model.yaml` は [sara](https://github.com/cledouarec/sara)が `docs/` をナレッジグラフとして
検証するための型定義で、sara の組み込みモデルを全面的に置き換える（部分マージはされない）。
この文書は YAML だけでは読み取りにくい型・ID・フィールド・関係の意味を説明する。

- [型と prefix・配置ディレクトリ・親の一覧](../dev/skills/sara-docs/SKILL.md)（「型セット」節）
- ID 規約: [フル ID は frontmatter と据え置きの記録だけに書き、散文では item にリンクで触れる](quality/full-ids-in-frontmatter-links-in-prose.md)
- ADR の規則: [ADR は 1 本に 1 つの決定を 4 節で書き、justifies は規範の形成に寄与した item へ張る](quality/adr-one-decision-four-sections-justifies-by-contribution.md)・[設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](quality/adr-decisions-recorded-and-connected.md)

## 型構成

型の一覧は `docs/model.yaml` を一次の参照先とする。mitodoke の組み込みの型は 12 型あり、各型が書くものは次のとおり。

| 型 | 書くもの |
|---|---|
| `solution` | 製品が何であるか（1 件）|
| `use_case` | 要求。利用者がどう使うか |
| `requirement` | 要件。何を満たすべきか |
| `design` | どう実現するか。テストハーネスの実装形は `test_plan` を満たす `design` として書く |
| `quality` | 品質方針・規約・プロセス横断のガバナンス。テストプロセスの外にある関心事 |
| `test_plan` | テスト計画活動の成果物（テストスコープ・スコープ外宣言・テストレベル・アプローチ・テスト容易性）|
| `infrastructure` | 開発・提供・稼働を支える技術基盤（CI/CD・リリース・開発環境・配信・ホスティング・クラウド）。開発基盤は `quality` を、稼働基盤は `design` を満たす |
| `adr` | 意思決定の記録。仕様ツリーから独立し、`justifies` で決めた item へ接続する |
| `risk` | 満たされない懸念。`requirement` か `design` を脅かす |
| `test_condition` | リスクを潰すためのテスト条件 |
| `test_case` | 具体的なテストケース（テスト資産 1 つに 1 件）|
| `ubiquitous_term` | ユビキタス言語の 1 語。relation を持たない根で、どの item ともつながない。索引は `docs/ubiquitous-language/index.md` |

`test_plan` から `test_case` へは `is_followed_by`（`test_case` が張る `follows` の逆向き）で届く。
`risk` の親に `test_plan` は無いままで、テスト計画がどのリスクを扱うかは、`test_case` から
`covers` と `mitigates` を辿って追跡する。

sara の組み込みモデルの `hardware_requirement` / `hardware_detailed_design` / `scenario` /
`system_architecture` は定義しない。sara の組み込みの `system_requirement` / `software_requirement` /
`software_detailed_design` に当たるものは汎用名の `requirement` / `design` で表す。
型名・フィールド名は適用先の製品でも使える汎用名に保ち、特定の製品の語彙を混ぜない。

## ID 形式

ID の表記・ファイル名は [フル ID は frontmatter と据え置きの記録だけに書き、散文では item にリンクで触れる](quality/full-ids-in-frontmatter-links-in-prose.md) が、
起票の手順（`sara-new`）は [sara-docs のスキル](../dev/skills/sara-docs/SKILL.md) の「ID 規約（フル UUIDv4）」節が持つ。
`model.yaml` の `id_format` はその規約をテンプレートで表したもので、全型が `{prefix}-{uuid4}` を使う。

sara 0.10.0 以降は `id_format` が採番・補完・検証を駆動する。パースできないテンプレートは
schema のロード時に拒否され、sara は組み込みモデルへ戻るため、`docs/model.yaml` が定義する型が全て unknown item
type になる。使えるプレースホルダは `{prefix}` / `{id}` / `{seq[:0N]}` / `{year}` / `{month}` /
`{day}` / `{date}` / `{uuid4}` / `{uuid7}`。

## フィールドの読み方

| 型 | フィールド | 読み方 |
|---|---|---|
| 全て | `status` | `draft` / `stable` / `deprecated` の 3 値。必須 |
| 全て | `stale_after` | 期限の時刻。`solution` では必須、ほかの型では任意。値の形は sara でなく `dev/tests/okf-frontmatter.sh` が確かめる |
| `requirement` / `design` / `ubiquitous_term` / `adr` / `risk` | `section` | 型ごとの index.md で item を載せる節。必須の enum で、取りうる値は `docs/model.yaml` が持つ。見出しの文言と節の並び順は `dev/scripts/okf-index.sh` の表が持ち、表に無い値があると生成が exit 2 で止まる。値を足すときは両方を直す。ただし `risk` の値はテストの区分と同じで、見出しと並び順は `dev/tests/test-categories.tsv` が持つ |
| `quality` | `review_question_for` | 確認の問いを持つ `quality` が、問いを当てる型。`solution` / `use_case` の任意の enum で、確認の問いでない `quality` では省く。適用先の製品は、このフィールドを持つ `quality` を足して問いを増やす |
| `quality` | `infrastructure_exempt` | `infrastructure` に `satisfies` されない理由を 1 文で書く。任意。`sara-gap` は値を持つ `quality` を未カバーから外し、情報として一覧にする（→ [infrastructure に支えられない quality は、infrastructure_exempt に理由を書いて一覧にする](quality/quality-without-infrastructure-records-reason.md)） |
| `requirement` | `risk_exempt` | `requirement` 水準の `risk` を持たない理由を 1 文で書く。任意。`sara-gap` は値を持つ `requirement` を免除として扱う |
| `infrastructure` | `dod` | 完了の定義（Definition of Done）の項目 ID のリスト。任意 |
| `adr` | `sources` | 起点となった GitHub Issue 等の出典。書き方は「OKF 互換の frontmatter」節 |
| `risk` | `likelihood` / `impact` / `level` | `high` / `medium` / `low`。採点規約と `level` の導出は [risk の level は likelihood と impact から導き、手で決めない](quality/risk-level-derived-from-likelihood-and-impact.md) |
| `risk` | `quality_characteristic` | ISO/IEC 25010:2023 の 9 つの品質特性のうち、この risk が脅かす 1 つ。必須の enum。2 つの特性にまたがるリスクは risk を分ける。値と日本語名の対応は [risk は ISO/IEC 25010:2023 の品質特性を 1 つ持ち、リスクを持たない特性は対象外の宣言を除いて列挙する](quality/risk-carries-one-quality-characteristic.md) が持つ |
| `test_condition` | `human_judgement` | 人が最終的に合否を判断する理由を 1 文で書く。任意。書かなければ機械で確かめる `test_condition` として読む。値を持つものは人が判断するものの一覧に載る（→ [人が最終的に判断する test_condition は、human_judgement に理由を書いて一覧にする](quality/human-judgement-marked-on-test-condition.md)） |
| `test_condition` | `technique` | この `test_condition` をテストケースへ展開する[テスト設計の技法](ubiquitous-language/test-design-technique.md)。`equivalence_partitioning` / `boundary_value_analysis` / `decision_table` / `state_transition` / `combinatorial` / `cfd` の任意の enum で、1 つだけ書く。`human_judgement` の有無に関わらず書ける。値を持つ `test_condition` は因子を対の JSON に書く（→ [テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く](quality/technique-declared-on-test-condition.md)） |
| `test_case` | `resource` | 対応するテスト資産の正準表記（単一値）|
| `ubiquitous_term` | `name_ja` | 日本語の正名。英語のまま使う語では省く。英語の正名は sara の組み込みフィールドの `name` に置く |
| `ubiquitous_term` | `avoid` | 執筆で使わない綴りのリスト。任意。綴りだけを書き、説明は本文に置く |

規範の置き場所と様式は
[規範は item の本文の仕様節に書き、文面の形は定めない](quality/norms-written-in-body-specification-section.md) が持つ。

`dod` の値が実在する項目かは検証されない。sara は text フィールドの中身を見ないので、
存在しない項目 ID を書いても `sara check` は通る。

`supersedes` で指された ADR は `status` が `deprecated` になる。sara はこの対応を検証しないので、
`dev/tests/adr-supersede.sh` が frontmatter から確かめる。`deprecated` は提案を棄却した ADR にも
付くため、逆向き（`deprecated` の ADR が `supersedes` で指されるか）は確かめない。

### `test_case` の `resource`

正準表記は、テスト資産の列挙が出す識別子と同じ文字列にする。形は次のとおり。

- ファイルが実在するもの: リポジトリの根からのパス（ディレクトリは末尾にスラッシュを付ける）
- ファイルで表せない資産: 形は適用先が決める

`dev/tests/test-doc-map.sh` が CASE とテスト資産を比べて 1:1 かを確かめる。テスト資産の列挙は
`dev/scripts/test-inventory.sh` が持つ。本文の `## 対象` 節は人向けの補足で、比較の対象にしない。

### `test_condition` の対の JSON

`technique` を持つ `test_condition` と同じディレクトリに、同じ slug の `<slug>.test-design.json` を置く。
JSON は `technique` と技法ごとの因子のキーを同じ階層に持ち、形は `dev/schemas/test-design.schema.json` が
定める。JSON は `test_condition` の ID を持たず、対は同じディレクトリの同じ slug だけで決まる。sara は拡張子が
`md` と `markdown` のファイルだけを item として読むので、JSON は item にならない。
孤立した JSON、JSON の欠け、`technique` の不一致、JSON として読めないファイル、Schema に合わない JSON は、
`dev/tests/test-design-pair.sh` が検出する。

## OKF 互換の frontmatter

item は Open Knowledge Format（OKF）v0.2 と互換のキーを持つ。対応はキー単位で取り、バンドル単位の
適合（`okf_version` の宣言・`log.md`・frontmatter の無い文書への frontmatter 追加）は追わない。
決定の理由は [OKF v0.2 と互換の frontmatter キーを item に足す](adr/okf-compatible-frontmatter.md) とその後続の ADR が持つ。

| キー | 対象の型 | 書き方 |
|---|---|---|
| `type` | 全て | sara の組み込みフィールドをそのまま OKF の `type` とみなす |
| `name` | 全て | OKF の `title` とみなす。`title` は書かない |
| `description` | 全て | item の 1 文の要約。新しく起こす item では必須。既存の item では、index.md を生成する `dev/scripts/okf-index.sh` が本文の最初の段落で代用する |
| `status` | 全て | `draft`（検討中。[有効な item](ubiquitous-language/active-item.md) に含む）/ `stable`（定まった）/ `deprecated`（もう有効でない。`use_case` / `requirement` / `design` では棄却した提案の記録も表す）の 3 値 |
| `generated` | 全て | `by`（actor）と `at`（時刻）の組 |
| `verified` | 全て | `generated` と同じ形の要素のリスト。任意 |
| `stale_after` | 全て | 期限の時刻。`solution` では必須、ほかの型では任意 |
| `sources` | `adr` | `id` / `resource` / `title` の組のリスト |
| `resource` | `test_case` | 対応するテスト資産の正準表記 |

`tags` は使わない。

### `generated` と `verified`

```yaml
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-07T21:04:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-08T10:00:00+09:00"
```

- actor（`by`）は、人なら `human:<GitHub ID>`、エージェントなら `claude-code/<モデル ID>` の形で書く
- 時刻（`at`）は UTC オフセット付きの ISO 8601 で書く。`Z` も UTC オフセットとして扱う
- `generated.at` は本文を最後に意味のある形で変えた時刻にする。**本文を変えたら `generated` の
  `by` と `at` を更新する**。frontmatter だけの変更や改名では更新しない。frontmatter の値を本文へ
  写しただけの変更（ステータス行の書き換えなど）でも更新しない
- 起票では `sara-new` が `generated` を付ける（`by` は環境変数 `SARA_NEW_GENERATED_BY` から取る）
- `verified` は自動では付けない。人が内容を確かめたときにだけ、`sara-verify` か手で要素を足す。`verified` は人が内容を確かめた記録で、
  要素を足せるのは人だけである。`human:` 以外の actor が `verified` に要素を足してはならない
- `human:` 以外の actor の要素が付いていた場合、基準時刻には数えるが、人の確認としては数えない

item の**基準時刻**はその item の `generated.at` と、`generated.at` 以降の `verified[].at`
（actor を問わない）のうち最も新しい時刻とする。`verified` が無い item では `generated.at` が基準時刻になる。

`generated` と `verified` は文書の鮮度と信頼を確かめる 4 つの確認に使われる。どれも結果を報告に留める。

- 再確認待ち: `refines` で指している item の `generated.at` が、自身の基準時刻より新しい item を挙げる。
  `derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` で同じ条件に当たる item は、見直しの候補として別の節に
  挙げ、必須の確認の対象にしない。`justifies` と peer の relation は対象にしない（→ [上流より古い item と generated の更新漏れは機械的に列挙する](quality/stale-items-enumerated-mechanically.md)）
- `generated` の更新漏れ: base との差分で本文（`test_condition` ではテスト設計の対の JSON を含む）が変わったのに
  `generated.at` が変わっていない item を挙げる
  （→ 同上）
- 人の確認が無い high の risk: `level` が high の risk のうち、`generated.at` 以降の `human:` の `verified` を
  持たないものを挙げる（→ [level が high の risk と、有効な solution と use_case は人が確かめた記録を持つ](quality/high-risk-verified-by-human.md)）
- 人の確認が無い `solution` と `use_case`: 有効な（`status` が `deprecated` でないもの。`draft` を含む） `solution` と `use_case` のうち、
  `generated.at` 以降の `human:` の `verified` を持たないものを挙げる（→ 同上）

再確認待ちと見直しの候補と人の確認が無い high の risk は、devShell の `sara-fresh` が列挙する。`generated` の更新漏れは、`--base <ref>` を渡した `sara-fresh` が列挙する。

見直しの候補を更新せずそのままにすると判断したら、devShell の `sara-keep` で、理由を添えた据え置きの記録を `.mitodoke/keep.toml` に書く。
記録は `item`・`upstream`・`generated_at`・`by`・`at`・`reason` を持つ表で、上流の `generated.at` が `generated_at` と同じ時刻のあいだだけ候補に当たり、
`sara-fresh` が候補に添える。据え置きの記録は `verified` ではなく、基準時刻を動かさない
（→ [据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ](requirements/keep-record-file-format.md)）。

人の確認の記録には devShell の `sara-verify` を使える。`solution` から枝を選んで上流から順に item を表示するか、`solution` から辿れない `adr` と `ubiquitous_term` を一覧から選んで表示して、記録すると決めた item の `verified` に `human:` の要素を足し、ファイルごとにコミットする。

### `stale_after`

UTC オフセット付きの ISO 8601 の時刻を書く。`solution` では必須で、ほかの型では外部ツールの版や
公開状況など、期限のある事実を含む item にだけ書き手が付ける。

時刻を過ぎた有効な item（`status` が `deprecated` でないもの。`draft` を含む）は[期限切れ](ubiquitous-language/expired.md)になる。期限切れが解けるのは、人が
`stale_after` を先の時刻に書き換えたときだけである。`solution` の `stale_after` は、`generated.at` 以降で
最も新しい `human:` の `verified` の時刻（無ければ `generated.at`）から 90 日以内に置く。期限を延ばすには、
人の確認の記録と `stale_after` の書き換えの両方が要る（→ [上流より古い item と generated の更新漏れは機械的に列挙する](quality/stale-items-enumerated-mechanically.md)）。

### `sources`

```yaml
sources:
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "<Issue のタイトル>"
```

- `resource` には Issue の URL を書く。このリポジトリの `#N` は
  `https://github.com/yasunori0418/mitodoke/issues/N`、他のリポジトリの `owner/repo#N` は
  `https://github.com/owner/repo/issues/N` にする
- `id` は `issue-N`（他のリポジトリなら `issue-<repo>-N`）の形にし、1 つの item の中で一意にする
- `title` には Issue のタイトルを書く
- layat から写した ADR は、写した時点の `sources` をそのまま持つ。多くは layat の Issue の URL と `issue-N` の形の `id` で、PR のレビューコメントを指す要素もある

### `resource`

値は「`test_case` の `resource`」節の規則に従う。OKF の `resource` は URI を想定するが、
mitodoke の値は URI ではない。根もリポジトリ根で、index.md のバンドル根（`docs/`）とは異なる。

### 検証の分担

平たいキーのうち `status` と `resource` は、`docs/model.yaml` のフィールドとして sara が確かめる。
`stale_after` も `docs/model.yaml` のフィールドだが、sara は値の形を確かめない。`stale_after` と、
sara が型を持たない入れ子のキー（`generated` / `verified` / `sources`）は、
`dev/tests/okf-frontmatter.sh` が形を確かめる。本文を変えたのに `generated` を更新していない item は、
`sara-fresh --base <ref>` が base との差分から列挙して報告する。列挙はマージを止めない。

## 関係

上流向き（upstream）の関係は子から親へ張り、逆向き（downstream）は sara が対で持つ。
どの型からどの型へ張れるかは、`docs/model.yaml` の各型の `allowed_targets` が持つ。

| 関係 | 向き | 意味 |
|---|---|---|
| `refines` | upstream | 具体化 |
| `derives_from` | upstream | 導出 |
| `satisfies` | upstream | 充足 |
| `justifies` | upstream | 決定の根拠 |
| `threatens` | upstream | 脅威 |
| `mitigates` | upstream | 緩和 |
| `covers` | upstream | 網羅 |
| `follows` | upstream | テスト計画への準拠。逆向きは `is_followed_by` |
| `depends_on` | peer | 同じ型の item どうしの依存 |
| `supersedes` | peer | `adr` から置き換えた ADR へ。文書丸ごとの失効 |
| `references` | peer | ADR ヘッダの「関連:」。改訂を伴わない参照 |

`refines` / `derives_from` / `satisfies` / `depends_on` / `justifies` は sara の組み込みモデル由来、
`supersedes` / `references` / `threatens` / `mitigates` / `covers` / `follows` は sara の組み込みモデルに無く、
`docs/model.yaml` が独自に定義した relation。どちらも `docs/model.yaml` の `relations:` に定義がある。
決定を変えるときは ADR を丸ごと書き直して `supersedes` で置き換える。

## テストプロセスとの対応

型は ISTQB CTFL v4.0.1 のテストプロセスと、[ホリスティックテスティング](https://janetgregory.ca/testing-from-a-holistic-point-of-view/)に沿う。
日本語の用語は JSTQB FL シラバス 2023V4.0.J02 から採る。グラフが持つのは規範で、出来事は持たない。
そのため、テストの実行や進捗のように出来事を扱う活動は、グラフの外に置く。

ISTQB のテストプロセスの活動は、次の型・仕組みに当たる。

| ISTQB の活動 | 型・仕組み |
|---|---|
| テスト計画 | `test_plan`、`risk`、対象外の品質特性の宣言 |
| モニタリングとコントロール | グラフの外。未カバーと鮮度の報告が材料になる |
| テスト分析 | `risk`、`test_condition`、`human_judgement`。テストベースのレビューは確認の問いと人の確認 |
| テスト設計・テスト実装 | テスト設計の技法と因子は `test_condition` の `technique` と対の JSON が持つ。テストケースとその実装は `test_case` 1 本に畳む |
| テスト実行 | グラフの外（CI のログ） |
| テスト完了 | グラフの外。教訓だけを、欠陥とフィードバックの追補で上流に戻す |

ホリスティックテスティングの段階は、次の型・仕組みに当たる。

| ホリスティックテスティングの段階 | 型・仕組み |
|---|---|
| Discovery | `solution`、`use_case`（`deprecated` を含む）、確認の問い、`stale_after` |
| Planning | `test_plan`、`risk` の品質特性、対象外の宣言 |
| Understanding | `requirement`、`design`、`risk`、`test_condition` |
| Building | 自動の `test_case` |
| Deploying・Releasing | `test_plan` に従う `test_case`。実行の記録は外 |
| Observability | 計装の `requirement`。観測の結果は外 |
| Learning | フィードバックを受けて確認の問いで読み直す `quality` の規範 |

沿わない点は次の 3 つである。

- `test_condition` の親を `risk` に限る規則は、ISTQB より厳しい独自の規則である。ISTQB はテスト条件をテストベースから導き、リスクは定義と優先順位付けで考慮する
- ループの右側は、ISTQB の Foundation Level に根拠が無い（本番環境でのテストへの言及が無い）。根拠はホリスティックテスティングだけである
- 実行・進捗・完了の記録は持たない

ISO/IEC 25010 の版の差は、沿わない点に数えない。版の扱いは [risk は ISO/IEC 25010:2023 の品質特性を 1 つ持ち、リスクを持たない特性は対象外の宣言を除いて列挙する](quality/risk-carries-one-quality-characteristic.md) が持つ。

## item の `## 出典` の読み方

item の `## 出典` は、item の内容がどこから来たかを記録している。item から現行の仕様へ辿るには
relation（`sara query`）を使う。mitodoke の item の出典は次の 3 つの形をとる。

- 根拠の決定を持つ ADR へのリンク。「根拠の決定は次の ADR が持つ。」に続けて挙げる
- 概念文書の節。削除したコンセプト文書 `docs/mitodoke-concept.ja.md` の節の見出しを「」で挙げる。原文は削除する前の [docs/mitodoke-concept.ja.md](https://github.com/yasunori0418/mitodoke/blob/6d480925b11dd4d22b052ef45f26d8b7d31e7f6f/docs/mitodoke-concept.ja.md) で読む。英語版は同じコミットの `docs/mitodoke-concept.md`
- layat から写した item。layat の同じ slug の item へ、写した時点のコミット `97ec53ae` のリンクを張る。layat での経緯は原本の出典が持つ

layat から写した ADR の本文は、layat で文書を item に分割した時点のパス（`docs/spec.md`・`docs/design.md` など）を
名指しすることがある（→ [item の出典と ADR が引く文書は、指す文書が消えても書いた時点のまま残す](adr/citations-kept-as-written.md)）。
これらの文書も、文書を item へのリンク集に縮退させたコミット（→ [概要文書は item へのリンク集に縮退させる](adr/overview-docs-as-link-index.md)）も、
mitodoke の履歴には無い。
原文は layat のリポジトリで、縮退させたコミットの親を `git show <コミット>^:<パス>` で開いて読む。どの文書をどのコミットで
縮退させたかは、[layat の docs/model.md](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/model.md) の同じ節の表が持つ。
