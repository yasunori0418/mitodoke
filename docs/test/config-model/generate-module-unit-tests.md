---
id: "CASE-772ef01b-4873-48a9-9473-15f99be85921"
type: test_case
name: "モデルの生成のモジュールの単体のテスト"
description: "設定を読んでから、組み込みの定義と合わせたモデルを組み立て、sara-core に読ませて確かめ、sara.toml の内容と走査の範囲を作るまでのステップを、ステップごとの単体のテストで確かめる"
resource: "src/generate.rs"
status: stable
covers:
  - "TC-bcefa567-8a6b-4f8c-98c6-444093978abc"
  - "TC-bffe3b9b-5973-4e14-9082-2fba78d332b0"
  - "TC-14b0f252-ea40-470e-9713-326b9a13d7d2"
  - "TC-e5c3a717-eea9-4ac9-8841-391f266dad1d"
  - "TC-d8d38df4-c3fa-4ca9-8bde-5f64d989b507"
  - "TC-ee39d592-f224-4e25-94f8-ee5540ad6076"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-26T01:23:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:53:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:29:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:20:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:38+09:00"
---

# モデルの生成のモジュールの単体のテスト

## 確かめること

`src/generate.rs` の単体のテストは、設定を読んでから生成物の内容を作るまでのステップ（組み立て・sara-core での確かめ・sara.toml の
内容・走査の範囲）と、それらをつなぐ関数を、ステップごとに確かめる。次の test_condition の、生成物の内容で区別できるクラスを確かめる。

- [model が生成する model.yaml は、組み込みの 12 型と 11 の relation を要件の表のとおりの張り元と張り先で持ち、design を連鎖の必須の中継点にせず、設定で選んだ言語ごとの用語の名前のフィールドを持つ](generated-model-holds-builtin-and-language-definitions.md)
- [生成した model.yaml は、型ごとの section に設定の値だけを許す](generated-model-section-values-follow-config.md)
- [生成した sara.toml は model.yaml の場所・走査の範囲・検証の設定を持つ](generated-sara-toml-holds-model-scan-scope-and-validation.md) の、`model_schema`・`repositories.paths` と、ほかの設定を持たないこと
- [生成したモデルの組み込みの型・relation・フィールドは設定によらず同じになり、組み込みの定義を変える設定は exit code 2 で拒まれる](builtin-definitions-unchanged-by-config.md) の、設定によらず同じになること
- [mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](custom-definitions-in-model-yaml-syntax.md) の、受け付けた定義が生成物に入ることと、sara-core が拒む書き方
- [生成した model.yaml は、独自の型に必須の status と任意の stale_after のフィールドを持つ](custom-types-get-status-and-stale-after-fields.md)

| ステップ | 確かめる入力と結果 |
|---|---|
| 組み立て | 12 型を決まった順に持ち、relation の張り元と張り先が要件の表のとおりで、relation は 22 個（primary は上流 8・peer 3、逆は下流 8・peer 3）になる。生成するフィールドの型・表示名・既定の値が model.yaml の書き方になる。独自の定義を足しても組み込みの型の属性・フィールド・張り先と組み込みの relation は変わらず、追加は `id` の一致する型だけに入る。追加したフィールド（`!enum` と `!list text` のタグとエイリアスで書いたものを含む）と張り先、独自の型と relation が足され、`section`・`status`・`stale_after` が生成される（`solution` の `stale_after` だけ必須）。独自の型の定義がフィールドを持つとき、持たないとき、`fields` が null のとき、定義か `fields` にタグが付いているときのどれでも、必須の `status` と任意の `stale_after` が生成される。独自の型の `fields`・`parent_types`・`allowed_targets` の null と、`placeholder` のタグの無い null は、キーが無いときと同じになる。`name_<言語>` は言語を選んだときだけ、選んだ順に生成される。`section` は必須のフィールドで、値は型ごとに設定の値だけになり、値を持たない型は `section` を持たず、risk の値は区分の一覧になる |
| sara-core での確かめ | 独自の型の定義に引用符か `!!str` を付けて書いた数値・真偽値・null のような文字と、YAML のライブラリが文字列として読む値（`yes`、`007`、`1e400`、日付など）が、同じ定義を sara-core に直接読ませた結果と同じ値になる。値の無いタグで書いた `direction: !upstream` と `field_type: !date` を受け付ける。先頭のコメントを付け、sara-core の書き方にし、アンカーを残さない。sara-core が拒む定義（モデルに無い親の型、列でない `fields`、知らない `field_type`）は `invalid config file <path>: custom: <理由>` の誤りになる |
| sara.toml | `model_schema`・`repositories.paths`・`validation.strict_mode` の 3 つだけを持つ |
| 走査の範囲 | 置き場所と `docs/test` の共通の親になり、名前の先頭が同じ兄弟を親にせず、共通の親が設定ファイルのディレクトリなら `.` になる |
| つなぎ方 | 設定の誤りは設定の誤りのまま返り、独自の定義の誤りは設定ファイルを名指し、同じ設定から同じ内容ができる。グラフを読むサブコマンドへ渡す準備は、`model` と同じ設定と model.yaml の内容を返し、走査の根を設定ファイルのディレクトリからの絶対パスにして、まだ無い根を読み込みへ渡す列に入れない |

## 範囲

この test_case が確かめるのは、生成物の内容までである。ファイルへの書き込み、`--check`、exit code は `model` の受け入れテストが持つ。
`sara check` と `check` の合否が揃うことは、[check のモジュールの単体のテスト](check-module-unit-tests.md) が確かめる。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
