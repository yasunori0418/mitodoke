---
id: "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
type: infrastructure
name: "トレーサビリティ検証基盤（sara によるドキュメントグラフの機械検証）"
description: "docs/ を sara のナレッジグラフとして扱い、紐付けの一貫性を CI の sara job と契約テストで機械検証する基盤"
status: stable
satisfies:
  - "QA-6bf957d9-17d9-4660-92b7-ebd6eeb71a8c"
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
  - "QA-bf975ac7-1e84-4f75-9fe7-8d6154d69ba1"
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
  - "QA-aa70fff6-3e0a-4163-bf4c-97f1730f7496"
  - "QA-cddaeec3-b9f7-458a-815a-6a14213557ed"
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
  - "QA-05493ea1-6af7-43b6-97bc-051bbb6fd8d1"
  - "QA-3952eb05-440f-4287-925c-62dd136b6b89"
  - "QA-3996a09e-f103-4b91-94b3-82764f97aa0c"
  - "QA-96fe5f3e-37bb-4094-bcf8-b9eeddbcf45b"
  - "QA-4a623664-650d-4a08-800f-691f4ea6ff91"
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
  - "QA-d9cf5fcb-6363-49eb-9511-48b233c0c978"
  - "QA-ae2f173b-e4b1-412b-8b1f-bcdc38b46170"
  - "QA-d40ee9e1-0c84-415c-bd3b-ea3c590d4f97"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-03T00:20:26+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:16:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:47:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:25:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T16:12:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:12+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:49+09:00"
---

# トレーサビリティ検証基盤（sara によるドキュメントグラフの機械検証）

## 構成

`docs/` を [sara](https://github.com/cledouarec/sara)（Rust 製 CLI。個人 NUR 経由で flake の
devShell へ入れる）のナレッジグラフとして扱い、要件・設計・リスク・テストの紐付けが一貫しているかを
機械検証する。要件とリスクの紐付けの一貫性管理が主目的で、「仕様とテストの全体像把握」を支える。

| 部品 | 役割 |
|---|---|
| `docs/model.yaml` | カスタムスキーマ。12 型と relation を定義し、sara の組み込みモデルを全面置換する |
| `sara.toml` | リポジトリ設定 |
| `sara` job | `.github/workflows/check.yml` 内の 1 job。`sara check` で broken reference / duplicate ID / cycles を検出し、同じ job で契約テストを実行し、`sara-fresh` と `sara-gap` で実物のグラフの一覧を出し、`index.md` が生成結果と食い違えば warning で知らせる（job は失敗にしない） |
| `sara-new` | `dev/scripts/sara-new.sh` を包む devShell のコマンド。`sara new` で採番し、`<slug>.md` へ配置して `generated` を足す |
| `sara-gap` | `dev/scripts/sara-gap.sh` を包む devShell のコマンド。グラフの未カバー（要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を含む）と到達率、人が最終的に判断するテスト条件の一覧、`infrastructure_exempt` を持つ `quality` の一覧を 12 節で出す。結果は報告に留める |
| `sara-fresh` | `dev/scripts/sara-fresh.sh` を包む devShell のコマンド。`refines` の上流の `generated.at` が自身の基準時刻より新しい再確認待ちの item、`--base <ref>` との差分で本文（`test_condition` では対の JSON を含む）が変わったのに `generated.at` が変わっていない item、`generated.at` 以降の `human:` の `verified` を持たない item（high の risk、`solution`、`use_case`）、`stale_after` の期限切れと間隔の超過を列挙し、`refines` のほかの relation の上流が新しい item を見直しの候補として別の節に出す。見直しの候補は exit code に影響しない。上流のいまの `generated.at` に対する据え置きの記録があれば、候補に添える。結果は報告に留める |
| `sara-keep` | `dev/scripts/sara-keep.sh` を包む devShell のコマンド。item 1 つの見直しの候補のうち、当たる記録の無い上流のすべてに、更新せずそのままにする判断を理由とともに記録し、リポジトリの根の `.mitodoke/keep.toml` に、下流と上流の組ごとの表として書く。記録した者は `SARA_NEW_GENERATED_BY` から取り、`human:` で始まる値は拒む。コミットはしない |
| `sara-verify` | `dev/scripts/sara-verify.sh` を包む devShell の対話のコマンド。はじめに起点の型（`solution`・`adr`・`ubiquitous_term`）を選ぶ。`solution` では子の item を `fzf` で 1 段ずつ選び、根からの経路と選んだ item の下流を、上流から順に `leaf` で表示する。`solution` から辿れない `adr` と `ubiquitous_term` では、型の一覧から選んだ item を表示する。確認の対象は、`generated.at` 以降の `human:` の `verified` を持たない item と、`sara-fresh` が再確認待ちとして挙げる item（`refines` の上流の `generated.at` が自身の基準時刻より新しい item）である。見直しの候補は対象にしない。人が記録すると決めた item の `verified` に `human:` の要素を足し、ファイルごとにコミットする。端末でないときは動かない |
| `dev/tests/sara-gap.sh` | `sara-gap` が出す 12 節（未カバーと到達率を含む）の契約、および exit code を検証する。判定は fixture 基準で、実グラフのどの item が未カバーかは見ない（件数が動き続けるため契約にできない）|
| `dev/tests/sara-fresh.sh` | `sara-fresh` の 7 節の列挙、据え置きの記録の当て方と決まった形でない記録の拒否、exit code の契約を検証する。グラフはテストが一時ディレクトリに作り、実物の `docs/model.yaml` を重ねる。`--base` の節は、対の JSON の数え方を含めて、一時ディレクトリに `git init` したリポジトリで確かめる |
| `dev/tests/sara-verify.sh` | `sara-verify` の起点の型、枝を選ぶ候補、対象の列挙と順序、`verified` の書き込み、確認の問いの表示、コミット、拒否の契約を検証する。一時ディレクトリに `git init` したリポジトリで動き、`fzf`・`leaf`・`EDITOR`・端末の判定をスタブへ差し替える |
| `dev/tests/sara-keep.sh` | `sara-keep` が書く記録の形、当たる記録とほかの item の記録を残す書き直し、拒否の契約を検証する。一時ディレクトリに `git init` したリポジトリで動く |
| `dev/tests/sara-new.sh` | `sara-new` の起票契約（採番・ファイル名規約の適用）を検証する。fixture は実物の `docs/model.yaml` を重ねて使う |
| `dev/tests/adr-supersede.sh` | `supersedes` が指す ADR が `status: deprecated` かを frontmatter から検証する |
| `dev/tests/okf-frontmatter.sh` | OKF 互換の入れ子キー（`generated` / `verified` / `sources`）と `stale_after` の形を frontmatter から検証する |
| `dev/tests/okf-index.sh` | `dev/scripts/okf-index.sh` が生成する `index.md` の形と、`--check` が食い違いを検出することを、fixture で検証する。コミットした `index.md` と生成結果の一致は見ない（`sara` job の step が warning で知らせる） |
| `dev/tests/link-text.sh` | リンク文字列の裸のタグと、リンク直後の name の繰り返しを検出する。文書とコードにある許可外の場所のフル ID と 8 文字省略形も検出する |
| `dev/tests/test-design-pair.sh` | `technique` を持つ `test_condition` と、同じ slug の対の JSON について、孤立した JSON、JSON の欠け、`technique` の不一致、JSON として読めないファイル、Schema に合わない JSON を検出する。Schema への適合は `check-jsonschema` で確かめる。一時ディレクトリに組み立てたグラフで検査を自己検証してから、実物の `docs/` を検査する |
| `dev/tests/test-doc-map.sh` | テスト資産 ⇔ CASE の 1:1 対応を検証する。区分と除外の正本は `dev/tests/` のデータファイルが持つ。テスト資産と CASE がどちらも 0 件のときは、対応の検査を飛ばして区分表と除外リストだけを確かめる |
| `dev/tests/risk-matrix.sh` | risk の `level` が、すべての採点の軸の値の組から導出表で導いた値と一致するかを検証する。導出表の正本は `dev/tests/risk-matrix.tsv` で、軸の名前をその 1 行目から読む。3 軸の表のフィクスチャで検査を自己検証してから、実物の `docs/risks` を検査する |
| `dev/tests/term-avoid.sh` | 用語 item の `avoid` にある綴りが docs・README・AGENTS.md の散文に無いことを検証する |
| `dev/scripts/test-doc-matrix.sh` | テスト資産 ⇔ CASE ⇔ TC ⇔ RISK の対応表を Markdown で生成する（CI に載せていない）|

`sara` job が実行する契約テストは、上の表の `dev/tests/` のうち「CI に載せていない」と書いていない
もの。契約テストを同じ job へ載せるのは、テストが「人が思い出したときだけ動く」状態を避けるため。
「CI に載せていない」と書いた `dev/scripts/test-doc-matrix.sh` は、CASE が在り、`dev/scripts/test-inventory.sh` が
Rust のテスト資産を列挙するので exit 0 で終わるが、まだ CI に載せていない。CI に載せるのは epic #220 である。

`sara` job は実物のグラフにも `sara-fresh` を実行し、一覧をログと job のサマリーへ出す。
pull_request の base ブランチを `--base` に渡す。merge-base を引けるよう、
この job の checkout は全履歴を取る。挙がった item は読み直しが要ることを示すだけで破損を意味しないため、
一覧に item が挙がっても（exit 1）job は落とさず、実行に失敗したとき（exit 2 以上）か見出しが欠けたときだけ落とす
（→ [上流より古い item と generated の更新漏れは機械的に列挙する](../quality/stale-items-enumerated-mechanically.md)）。

`sara` job は実物のグラフに `sara-gap` も実行し、未カバーと到達率をログと job のサマリーへ出す。
未カバーが残っていても（exit 1）job は落とさず、実行に失敗したとき（exit 2 以上）か見出しが欠けたときだけ落とす。
PR ごとに未カバーの増減を見えるようにし、0 本にした節が後で増えたときに気づけるようにするため。

`sara` job は `check.yml` で `check` job（`nix flake check`）と並ぶが、paths-filter を持たず、
`check` job と同じ条件（pull_request）で毎回実行する。
`sara` job は sara 専用の devShell（`dev#sara`）で実行する。

## 支える規範と部品

この基盤が支える規範のうち、次の規範は、支える部品を挙げる。ほかの規範は、構成の表とほかの節で扱う。部品が確かめない部分はレビューで守る。表の注記は、レビューで守る部分の例である。

| 規範 | 支える部品 |
|---|---|
| [設計判断は ADR に記録し、改訂の書き戻しと item への接続を同じ変更の中で完了させる](../quality/adr-decisions-recorded-and-connected.md) | `dev/tests/adr-supersede.sh`、接続の無い ADR を拒む `sara check`。後継が揃っているかはレビューで守る |
| [人が最終的に判断する test_condition は、human_judgement に理由を書いて一覧にする](../quality/human-judgement-marked-on-test-condition.md) | `sara-gap` の節 11 |
| [テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く](../quality/technique-declared-on-test-condition.md) | `technique` の値を `docs/model.yaml` の enum に限る `sara check`、`dev/tests/test-design-pair.sh`。JSON の中の名前同士の照合はレビューで守る |
| [risk は ISO/IEC 25010:2023 の品質特性を 1 つ持ち、リスクを持たない特性は対象外の宣言を除いて列挙する](../quality/risk-carries-one-quality-characteristic.md) | `docs/model.yaml` の enum、`sara-gap` の節 10、対象外の宣言の TSV |
| [solution の確認の問い](../quality/review-questions-for-solution.md) | 記録の前に問いを出す `sara-verify` |
| [use_case の確認の問い](../quality/review-questions-for-use-case.md) | 記録の前に問いを出す `sara-verify` |
| [用語の正名は用語 item が固定し、執筆はそれに従う](../quality/glossary-fixes-canonical-terms.md) | `dev/tests/term-avoid.sh` |
| [規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ](../quality/normative-items-placement-and-authoring.md) | `dev/scripts/okf-index.sh`、`sara-new` の採番 |
| [risk はまず requirement に張り、設計を差し替えると消える懸念だけを design に張る](../quality/risk-attaches-to-requirement-by-default.md) | `sara-gap` の節 1 と節 6。`design` に張ってよいかの判定はレビューで守る |
| [mitodoke の文書は mitodoke 自身で管理する](../quality/own-docs-managed-by-mitodoke.md) | `sara.toml`、`docs/` のグラフ、CI の `sara` job |

## ID 規約

→ [フル ID は frontmatter と据え置きの記録だけに書き、散文では item にリンクで触れる](../quality/full-ids-in-frontmatter-links-in-prose.md)

## 検証の強度

**`strict_mode = true` の非必須の確認**。確認自体は strict で、接続漏れを含む全 warning が
error となり `sara check` は exit 1 を返す（→ [sara check を strict モードで回す](../adr/sara-check-strict-mode.md)）。
合格条件は「warning 0 件」に一本化されている。件数などの閾値による条件を持たないのは、
他 PR とのマージ順依存を避けるためでもある。

一方で main の required status check には登録しない。
これは移行中の暫定措置ではなく「**検出は機械・判断は人**」という分担を保つための恒久判断で、
接続漏れの修正が自明でないケース（item 新設を伴う等）を CI が赤いままレビューで扱える余地を
残す。

## 出典

[model.yaml で組み込みモデルを全面置換し、汎用の型名を使う](../adr/model-yaml-full-replacement.md)、
[組み込みの型を 12 型にし、すべて必須にする](../adr/twelve-builtin-types-all-required.md)、[ADR も UUID で採番する](../adr/adr-numbered-by-uuid.md)、
[親を持たない型を solution・adr・ubiquitous_term に限る](../adr/roots-limited-to-solution-adr-term.md)、[sara check を strict モードで回す](../adr/sara-check-strict-mode.md)、
[risk の親に test_plan を含めない](../adr/risk-parent-excludes-test-plan.md)、
[infrastructure を技術基盤として再定義し root から外す](../adr/infrastructure-redefined-non-root.md)、[infrastructure 型を改名しない](../adr/infrastructure-name-kept.md)、
[design の satisfies 対象に test_plan を含める](../adr/design-satisfies-test-plan.md)、[ADR の justifies の対象を requirement・design・infrastructure・quality・test_plan にする](../adr/adr-justifies-requirement-design-infrastructure-quality-test-plan.md)、
[item にできない外部の出典は relation にせず、OKF の sources に URL で書く](../adr/external-sources-in-okf-sources.md)、
[status を OKF の 3 値にし、deprecated でない item を有効な item とする](../adr/status-three-okf-values-with-draft-counted-as-active.md)、[adr の status_note を持たない](../adr/adr-status-note-removed.md)、
[ADR の改訂は、狭める・広げる変更と読み替えも含めて丸ごとの置き換えで表す](../adr/adr-revised-by-whole-replacement-including-narrowing-and-readings.md)、
[構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、テスト設計の対の JSON を含めて列挙を閉じる](../adr/default-strength-with-closed-lists-including-test-design-pair.md)、
[フル ID を frontmatter の id と relation だけに書き、散文では item にリンクで触れる](../adr/ids-written-only-in-frontmatter.md)、
[フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](../adr/full-ids-written-only-in-frontmatter-and-keep-records.md)、
[frontmatter の外のフル ID と省略形は起票の機械化と契約テストで防ぐ](../adr/frontmatter-only-ids-checked-by-contract-test.md)、
[verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](../adr/interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)。

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/infrastructure/traceability-verification.md) を下敷きに、mitodoke の構成に合わせて書き起こした。
設計は [layat の epic の grilling セッション](https://github.com/yasunori0418/layat/issues/203) で確定した。
