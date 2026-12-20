---
id: "ADR-f39c2593-07c0-4ed2-8c08-9bec7d105635"
type: adr
name: "new は引数の置き場所を、設定ファイルのあるディレクトリからの相対パスとして読む"
description: "mitodoke new は置き場所の引数を、作業ディレクトリでなく設定ファイルのあるディレクトリからの相対パスとして読み、設定の型ごとの置き場所と同じ基点で比べる。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-a69171a6-7587-4d92-8fce-1cf84d62b36f"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
references:
  - "ADR-b0e9c097-4a1e-41c0-880b-732b4d99fa83"
  - "ADR-c737be5b-39b9-4cf8-86e6-0d6d8a2312a6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:08+09:00"
---
# new は引数の置き場所を、設定ファイルのあるディレクトリからの相対パスとして読む

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は置き場所を引数で受け取り、型ごとの置き場所と比べる](new-takes-location-argument.md), [型ごとの置き場所は組み込みの 10 型に必須にして既定を持たず、テスト系の型の置き場所と規則に反するパスと入れ子を拒む](type-locations-required-without-defaults-and-not-nested.md), [new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../requirements/new-location-check.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

`mitodoke new` は置き場所を引数で受け取り、設定の型ごとの置き場所と比べると決めている。型ごとの置き場所は、設定ファイルの
あるディレクトリからの相対パスで書く。引数の置き場所を何からの相対パスとして読むかは決めていなかった。`--config` で別の
ディレクトリの設定ファイルを指すと、作業ディレクトリと設定ファイルのあるディレクトリが分かれる。

## 決定

`mitodoke new` は、置き場所の引数を、設定ファイルのあるディレクトリからの相対パスとして読む。item を書く出力先も、同じ
ディレクトリを基点にして決める。

要件 [new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../requirements/new-location-check.md) に書く。

## 根拠

設定の型ごとの置き場所と同じ基点で読めば、比べる前に基点を変換する処理が要らない。作業ディレクトリが設定ファイルのある
ディレクトリの外にあっても、置き場所を同じ規則で読める。

## 棄却した代替案

### 作業ディレクトリからの相対パスとして読む

`--config` を使う実行で、比べる前に基点を変換する処理が要る。作業ディレクトリが設定ファイルのあるディレクトリの外に
あると、変換できない。
