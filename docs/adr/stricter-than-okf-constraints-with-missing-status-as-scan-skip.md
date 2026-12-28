---
id: "ADR-5d4e9ad2-5bff-4458-b350-28362cfc63de"
type: adr
name: "OKF より厳しい 5 つの制約を引き継ぎ、status の欠けは構造の契約でなく読み飛ばしとして扱う"
description: "OKF v0.2 に重ねた 5 つの制約を引き継ぎ、status の欠けは読み飛ばしとして check が常に失敗にし、description の欠けは mitodoke new が起票で拒み、generated.at 以降の verified だけを人の確認に数える規則は違反の条件を持たない数え方にする。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
supersedes:
  - "ADR-21e51aa5-fdad-4aad-b52d-23bb22fd2961"
references:
  - "ADR-207b5e06-79c2-405f-a88e-6cac7392f926"
  - "ADR-bab72f31-7cb1-47a3-bb2d-7876757d86fb"
  - "ADR-8d944bb2-632e-471c-9cf0-f1b7e8e1f679"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:03+09:00"
---
# OKF より厳しい 5 つの制約を引き継ぎ、status の欠けは構造の契約でなく読み飛ばしとして扱う

- ステータス: stable
- 日付: 2026-12-25
- 関連: [generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md), [OKF v0.2 と互換の frontmatter キーを item に足す](okf-compatible-frontmatter.md), [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定。OKF より厳しい 5 つの制約を引き継ぎ、description は起票で拒み、verified の数え方は違反の条件にしない ADR を書き直した

## 背景

mitodoke は、OKF v0.2 の frontmatter に次の 5 つの必須化と制約を重ねている。

- `verified` はリストでなければ違反にする。OKF は、1 つの mapping を 1 要素のリストとして扱うことを、読み手の
  義務にしている
- `generated` をすべての item で必須にし、`generated.at` に未来の時刻を書くことを禁じる。OKF では `generated` は任意
- 新しく起こす item では `description` を必須にする。OKF では推奨
- `status` をすべての型で必須にする。OKF では任意で、無ければ `stable`
- 人の確認として数えるのは、`generated.at` 以降の `verified` だけにする。OKF は `verified` と `generated.at` を独立に扱う

このうち `status` の必須は、構造の契約として検査すると決めていた。しかし sara-core は、`status` のキーが無い item も、
値が空の文字列か一覧に無い値の item も読み飛ばす。読み飛ばしたファイルは item にならないので、構造の契約はこの欠けに
届かない。読み飛ばしの扱いは [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](scan-skips-fail-check-and-block-graph-commands.md) が決めている。

## 決定

5 つの制約をすべて引き継ぐ。

- `verified` はリストに限る。1 つの mapping は構造の契約の違反にする
- `generated` はすべての item で必須にし、`generated.at` の未来の時刻を禁じる。構造の契約として検査する。どの項目の
  違反に数えるかは [1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる](violations-counted-per-contract-except-okf-key-shapes.md) が決める
- `description` の欠けは、`mitodoke new` が `description` の無い起票を拒むことで検査する。`mitodoke check` は、既存の item の
  `description` の欠けを違反にしない
- `status` はすべての型で必須にする。`status` の欠けは構造の契約で検査せず、読み飛ばしとして `check` が常に失敗にする。
  強さの設定の対象にしない
- 人の確認は、`generated.at` 以降の `verified` だけを数える。これは違反の条件を持たない数え方の規則で、`generated.at` より前の
  `verified` の要素があっても違反にしない

mitodoke は、1 つの mapping を 1 要素のリストとして扱う OKF v0.2 の読み手の義務には沿わない。

## 根拠

`status` の欠けは、読み飛ばしの規則だけで必ず失敗になる。読み込みを変えずに済み、`check` と sara の CLI が見る item の集合も
同じになる。

`verified` を最初からリストだけに限るのは、利用者の判断による。1 つの mapping のときだけ 1 要素のリストとして扱うと、
データの扱いのためにプログラムが複雑に分岐する。それを避け、形を 1 つにして単純に保つ。

ほかの 4 つは、mitodoke の判定に欠かせない。

- `generated` が無い item や、時刻が未来の item があると、再確認待ちを判定できない
- 人の確認を `generated.at` 以降に限らないと、本文を変えたあとも古い確認が数えられてしまう
- `status` は「supersedes の先が deprecated か」の検査と、index.md の節に使う
- `description` は index.md の一覧に使う

`description` の欠けを起票のときに拒めば、新しく起こした item かどうかを、ある時点の文書から見分ける必要が無くなる。

`generated.at` より前の `verified` の要素は、本文を変える前の確認の記録である。いまの本文を確かめた記録にならないので人の
確認には数えないが、記録として残っていることは誤りではない。

受け入れた代償は、1 つの mapping の `verified` を書いた文書が、OKF の読み手としては正しくても、mitodoke では違反になる
ことである。

## 棄却した代替案

### 必須のキーが無い item を仮の値で補って読み、グラフに入れる

sara の CLI は同じファイルを読み飛ばすので、`check` と `sara check` で item の集合が食い違う。`status` の空の文字列と一覧に
無い値は、この方法でも読み飛ばしのまま残る。

### check が基準のリビジョンと比べ、新しく加えた item の description の欠けを違反にする

ある時点の文書だけでは、新しく加えた item かどうかを見分けられず、基準のリビジョンとの比較が要る。起票のときに拒めば、
起こす item が新しいことが分かっている。

### 1 つの mapping の verified を 1 要素のリストとして受け付け、ほかの 4 つは引き継ぐ

OKF が読み手の義務としている読み方だけを合わせる案。1 つの mapping のときだけ別に扱うと、プログラムが複雑に分岐する。

### OKF に重ねた必須化と制約をすべて外し、OKF に合わせる

`generated` が無い item で再確認待ちを判定できず、古い確認が数えられ、supersedes の検査と index.md の節と一覧が成り立たなく
なる。
