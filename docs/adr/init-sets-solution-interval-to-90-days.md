---
id: "ADR-08714a6d-aa8c-40df-8d09-553879930a59"
type: adr
name: "init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする"
description: "init が作る設定ファイルは、型ごとの stale_after の間隔として solution に 90 日を書く。"
section: verification
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
references:
  - "ADR-518a3910-4e6e-4e41-9ece-f6f4ea7b1700"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:52:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:54+09:00"
---
# init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする

- ステータス: stable
- 日付: 2026-12-04
- 関連: [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md), [init は初期の mitodoke.yaml だけを作る](init-creates-nothing-but-config-file.md), [stale_after を持たない item は、期限切れと間隔の超過のどちらでも検査しない](items-without-stale-after-skip-expiry-checks.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md)
で、`solution` の `stale_after` の間隔を 90 日とし、型と日数の組を開発用の表に書いて、CLI の設定ファイルが
できたら移すと決めた。間隔の無い型は、間隔の超過を検査しない。

設定ファイルは型ごとの `stale_after` の間隔（日数）を持つことになる。`mitodoke init` が作る初期の設定ファイルに、
どの型の間隔を書くかは決めていなかった。

## 決定

`mitodoke init` が作る設定ファイルは、`solution` の `stale_after` の間隔を 90 日にする。

設定ファイルの中のキーの名前は、ほかの設定と同じく要件には書かない。間隔の規範は
[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../requirements/fresh-reports-unverified-validation-and-expiry.md)
が定める。

## 根拠

- 見直しの間隔は製品の事情で変わるので、製品の固定の値にせず、設定ファイルに置く。初期の設定ファイルに書いておけば、製品は値を書き換えるだけで変えられる
- 初期の値を 90 日にすれば、開発用の表に書いた `solution` の間隔をそのまま設定ファイルへ移せる

## 棄却した代替案

### solution の 90 日を製品の固定の値にして、設定に置かない

見直しの間隔は製品の事情で変わる。[solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md)
も、設定ファイルへ移すと決めているので採らなかった。
