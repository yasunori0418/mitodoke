---
id: "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
type: adr
name: "item に生成者・確認の記録・期限のフィールドを持たせる"
description: "生成者と時刻の generated を必須にし、確認の記録 verified と期限 stale_after の形を決め、入れ子キーの形を契約テストで確かめる"
section: frontmatter-fields
status: deprecated
sources:
  - id: "issue-80"
    resource: "https://github.com/yasunori0418/mitodoke/issues/80"
    title: "cli-upstream: 0 テストプロセスとホリスティックテスティングに、モデルと概念文書を適合させる"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-9a646576-31bd-4cea-996d-54993ff2b8fa"
  - "ADR-6d21ed34-a320-44ff-a8e4-ff57a6e76dff"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-22T17:07:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:28:37+09:00"
---
# item に生成者・確認の記録・期限のフィールドを持たせる

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `generated` を全ての item で必須にする → [OKF より厳しい 5 つの制約を引き継ぎ、description は起票で拒み、verified の数え方は違反の条件にしない](stricter-than-okf-constraints-and-inspection-points.md)
> - `generated` を `by` と `at` の組にする → [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md) と [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md)
> - actor を `human:<GitHub ID>` か `claude-code/<モデル ID>` の形で書く → 自由な文字列にする決定に変えて [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)
> - `at` を UTC オフセット付きの ISO 8601 で書く → [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md)
> - `generated.at` を本文の変更でだけ動かし、本文を変えたら `generated` を更新する → [generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md)
> - 起票で `generated` を付け、actor を環境変数から取る（製品の `new`）→ 環境変数を `MITODOKE_GENERATED_BY` とし、引数と人の識別子からも取る決定に変えて [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)
> - 起票で `sara-new` が `generated` を付け、actor を `SARA_NEW_GENERATED_BY` から取る（写した script）→ [写した script が動いている間は、sara-new が SARA_NEW_GENERATED_BY から generated を付け、okf-frontmatter.sh が OKF のキーの形を確かめる](copied-scripts-attach-and-check-generated-while-running.md)
> - `verified` を `generated` と同じ形の要素のリストにする → [OKF より厳しい 5 つの制約を引き継ぎ、description は起票で拒み、verified の数え方は違反の条件にしない](stricter-than-okf-constraints-and-inspection-points.md) と [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md)
> - `verified` を自動では付けず、人が確かめたときだけ手で足す → 端末で人が入力したときに `verify` が書く決定に変えて [verify は、端末で人が確認を入力したときだけ確認の記録を書く](verify-records-human-only-from-terminal.md)
> - `stale_after` を UTC オフセット付きの ISO 8601 の時刻にする → [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md)
> - `stale_after` を、期限のある事実を含む item に書き手が付け、型が必須にする item に付ける → [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md) と [組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する](builtin-fields-exclude-status-stale-after-and-section.md)
> - 入れ子のキーの形を確かめる（製品）→ [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md)
> - 入れ子のキーの形を `okf-frontmatter.sh` が確かめ、平たいキーを `docs/model.yaml` のフィールドにする（写した script）→ [写した script が動いている間は、sara-new が SARA_NEW_GENERATED_BY から generated を付け、okf-frontmatter.sh が OKF のキーの形を確かめる](copied-scripts-attach-and-check-generated-while-running.md)。製品で平たいキーをモデルのフィールドにする点は [組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する](builtin-fields-exclude-status-stale-after-and-section.md)
> - `generated.at` と git の履歴が合っているかを確かめない → [generated の更新漏れの検査は、merge-base との差分で、frontmatter の外の行とテスト設計の対の JSON を本文に数える](generated-update-check-body-is-non-frontmatter-lines-and-paired-json.md)
> - どの item に `verified` と `stale_after` を必須にするかは別の ADR が決める → `verified` は [level が high の risk と、有効な solution と use_case に人の verified を求める](human-verified-required-for-high-risk-and-upper-layers.md)、`stale_after` は [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md)

- ステータス: deprecated
- 日付: 2026-11-22
- 関連: [item に生成者・確認の記録・期限を持たせる](generated-verified-stale-after.md), [level が high の risk と、有効な solution と use_case に人の verified を求める](human-verified-required-for-high-risk-and-upper-layers.md), GitHub Issue #80, `docs/model.md`, `dev/tests/okf-frontmatter.sh`
- 起点: issue #80 の grilling（2026-11-22）で確定。item に生成者・確認の記録・期限を持たせる ADR を書き直した

## 背景

item を誰がいつ書いたか、人が内容を確かめたか、いつまで有効な事実かは、frontmatter から読めない。
git の履歴には書いた時刻が残るが、frontmatter だけを直したコミットや改名のコミットも同じ履歴に並ぶので、
本文を最後に変えた時刻を取り出すには手間がかかる。

OKF には、生成者と時刻の `generated`、確認の記録の `verified`、期限の `stale_after` がある。
すでに [OKF v0.2 と互換の frontmatter キーを item に足す](okf-compatible-frontmatter.md) と決めている。

## 決定

`generated` を全ての item で必須にし、`verified` と `stale_after` の形を決める。どの item に `verified` と
`stale_after` を必須にするかは、型や item の重さを決める別の ADR が決める。

- `generated` は `by`（actor）と `at`（時刻）の組にする。actor は人なら `human:<GitHub ID>`、
  エージェントなら `claude-code/<モデル ID>` の形で書く。`at` は UTC オフセット付きの ISO 8601 で書く
- `generated.at` は、本文を最後に意味のある形で変えた時刻にする。git の履歴と比べられる値に
  するため、frontmatter だけの変更や改名では動かさない。本文を変えたら `generated` を更新する
- 起票では `sara-new` が `generated` を付ける。actor は環境変数 `SARA_NEW_GENERATED_BY` から取る
- `verified` は `generated` と同じ形の要素のリストにする。自動では付けず、人が内容を確かめたときに
  だけ手で足す
- `stale_after` は UTC オフセット付きの ISO 8601 の時刻にする。期限のある事実（外部ツールの版や
  公開状況など）を含む item に書き手が付けるほか、型が必須にする item に付ける
- 入れ子のキー（`generated` / `verified` / `sources`）の形は `dev/tests/okf-frontmatter.sh` が
  確かめる。平たいキーは `docs/model.yaml` のフィールドにして sara に確かめさせる
- `generated.at` と git の履歴が合っているかは、この決定では確かめない

## 根拠

`generated` が全ての item にあれば、どの item が古いかを frontmatter だけで比べられる。actor を
人とエージェントで書き分けると、エージェントが書いたまま人が確かめていない item を絞り込める。
`at` を本文の変更に結び付けるのは、frontmatter の機械的な書き換えで時刻が一斉に動くと、鮮度の
比較に使えなくなるためである。

`verified` を自動で付けると、確かめていない item にも確認の記録が付き、記録の意味が無くなる。
`stale_after` を全ての item に求めると、期限の無い規範に架空の期限を書くことになる。必須にするか
どうかを型や item の重さごとに決めれば、必要な item にだけ記録と期限を求められる。

sara は入れ子のキーに型を持たないので、形を確かめる処理は契約テストに置くしかない。本文の変更と
`generated` の更新が揃っているかは、規約で守る。

## 棄却した代替案

### `generated` を git の履歴から毎回導く

frontmatter だけを読む OKF の読み手には届かない。履歴から導く処理は、埋め戻しと、後続の epic で履歴と比べる
仕組みに使う。

### `verified` をレビューの承認から自動で付ける

レビューは差分を見るもので、item の内容全体を確かめたことにはならない。
