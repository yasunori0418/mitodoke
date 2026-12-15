---
id: "ADR-0de73501-5322-4585-aa32-775cbc00106a"
type: adr
name: "受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る"
description: "UTC オフセット付きの ISO 8601 として受け付ける時刻を、YYYY-MM-DDTHH:MM:SS に任意の小数の秒と Z か ±hh:mm が続く形に限り、秒の無い形・基本形式・空白の区切り・小文字の区切りを受け付けない。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
  - id: "issue-215-plan"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215#issuecomment-7691943209"
    title: "#215 の計画 cli-common-modules の決定（2026-12-14）"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
references:
  - "ADR-ebb5a01a-8a40-4661-b253-7862b8b00afd"
  - "ADR-f58391de-5a8f-4817-b7cd-d629a77b58c2"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-14T18:45:02+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:37+09:00"
---
# 受け付ける時刻の書式を、秒までの拡張形式に Z か ±hh:mm が付く形に限る

- ステータス: stable
- 日付: 2026-12-14
- 関連: [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md), [UTC オフセットがゼロのときも、時刻を +00:00 の数値のオフセットで書く](zero-utc-offset-written-as-plus-zero.md), [時刻の読み書きと比較を共通のモジュールに置く](../design/timestamp-reading-writing-and-comparison.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

受け付ける時刻は、UTC オフセット付きの ISO 8601 とし、小数の秒と `Z` も受け付けると決めている。この文は、
秒を省いた形や区切りの無い基本形式を含むかを決めていない。時刻を読む crate の読み取りは、空白の区切りや小文字の
`t` と `z` のような形も受け付ける。どの形を受け付けるかは決まっていなかった。

## 決定

UTC オフセット付きの ISO 8601 のうち、受け付ける形を `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm`
が続く形に限る。年は 4 桁に限り、小数の秒の桁数は限らない。`-00:00` は受け付けて `+00:00` と同じ時刻として
扱う。

空白の区切り、小文字の `t` と `z`、`+0900`、秒の無い形、区切りの無い基本形式、前後の空白は受け付けない。形が
違うことと、形は合うが存在しない日時であることは、別の誤りとして区別する。

## 根拠

受け付ける形を文書で 1 つに書けば、要件の「UTC オフセット付きの ISO 8601」がどの形を指すかを crate の読み取りの
癖に依らずに説明できる。書く形（秒までにオフセットを付けた形）と、小数の秒と `Z` はこの形に入る。

形が違うことと存在しない日時を区別すれば、どちらの誤りかを利用者に示せる。

## 棄却した代替案

### 時刻を読む crate の RFC 3339 の読み取りのまま受け付ける

受け付ける書式が crate の読み取りの癖で決まり、要件の「UTC オフセット付きの ISO 8601」より広いか狭いかを文書で
説明できない。
