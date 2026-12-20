---
id: "ADR-abd37043-5968-422d-8bc3-bc7becd0e489"
type: adr
name: "new は引数の置き場所を畳んでから型の置き場所と要素ごとに比べ、畳んだ形を file: に出す"
description: "mitodoke new は置き場所の引数から . の要素と重なった / と末尾の / を除いて畳み、型の置き場所と要素ごとに同じときだけ合うとし、.. を含むパス・絶対パス・サブディレクトリを拒み、file: と --json には畳んだ形を出す。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-a69171a6-7587-4d92-8fce-1cf84d62b36f"
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
references:
  - "ADR-b0e9c097-4a1e-41c0-880b-732b4d99fa83"
  - "ADR-8cd8acb2-112a-4e04-94ef-f06eb08f60c5"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:06+09:00"
---
# new は引数の置き場所を畳んでから型の置き場所と要素ごとに比べ、畳んだ形を file: に出す

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は置き場所を引数で受け取り、型ごとの置き場所と比べる](new-takes-location-argument.md), [設定ファイルの絶対パスはリンクを解決せずに作る](config-file-absolute-path-built-without-resolving-links.md), [new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../requirements/new-location-check.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

`mitodoke new` は置き場所を型ごとの置き場所と比べ、合わなければ起票を拒むと決めている。「合う」の条件は決めていなかった。
シェルの補完は置き場所の末尾に `/` を付け、利用者は `./` を前に付けることがある。設定ファイルの絶対パスは、シンボリック
リンクを解決せずに作ると決めている。起票に成功したときに出す `file:` の値に、引数の綴りと畳んだ形のどちらを出すかも
決めていなかった。

## 決定

`mitodoke new` は、引数の置き場所を畳んでから型ごとの置き場所と比べる。

- 置き場所を、`.` の要素と重なった `/` と末尾の `/` を除いた形に畳み、型ごとの置き場所と要素ごとに同じときだけ「合う」とする
- `..` を含むパスと絶対パスは拒む。型ごとの置き場所の下のサブディレクトリも拒む
- シンボリックリンクは解決せず、大文字と小文字は区別する
- test_condition と test_case は、畳んだ形が `docs/test/<区分>` で、区分が設定にあるときだけ「合う」とする
- `file:` には、畳んだ形の `<置き場所>/<slug>.md` を出す。`--json` の結果に出すパスと同じ値にする

要件 [new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../requirements/new-location-check.md) と [new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../requirements/new-prints-id-and-file.md) に書く。

## 根拠

表記の揺れを畳んでから比べれば、補完や `./` の付いた引数でも、同じディレクトリを指す起票を受け付けられる。畳んだ形を
出せば、text の出力と `--json` の結果が同じパスになる。シンボリックリンクを解決しなければ、まだ無いディレクトリも同じ
規則で比べられ、設定ファイルのパスの扱いとも揃う。

## 棄却した代替案

### 文字が同じときだけ合うとする

シェルの補完が付ける末尾の `/` や `./` で、起票を拒むことになる。

### シンボリックリンクを解決して比べる

まだ無いディレクトリを解決できない。設定ファイルのパスを解決しないと決めた
[設定ファイルの絶対パスはリンクを解決せずに作る](config-file-absolute-path-built-without-resolving-links.md) と扱いが分かれる。
