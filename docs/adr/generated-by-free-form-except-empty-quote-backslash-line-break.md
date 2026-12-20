---
id: "ADR-85654ec4-ea92-4a1b-a8eb-0cfeacc5a179"
type: adr
name: "generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む"
description: "generated.by の値は書式を限らない自由な文字列とし、空の値と二重引用符・バックスラッシュ・改行（LF と CR）を含む値だけを拒み、タブなどのほかの制御文字は受け付けて二重引用符の中でエスケープして書き、値を判定には使わない。"
section: commands
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
supersedes:
  - "ADR-2ef9fd58-2f13-4af7-9175-f17697f8cb2f"
  - "ADR-03800e65-3958-4b66-9f62-d6914acdb5c5"
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:35:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:39+09:00"
---
# generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む

- ステータス: stable
- 日付: 2026-12-20
- 関連: [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md), [generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](empty-generated-by-is-zero-length-only.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。generated.by は自由な文字列にする ADR と、generated.by で拒む改行は LF と CR を指し、ほかの制御文字は受け付けてエスケープして書く ADR と、item に生成者・確認の記録・期限のフィールドを持たせる ADR の「決定」節のうち actor の書き方の決定を書き直した

## 背景

[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)
は `generated.by` の取り方を決めるが、値の書式は決めない。

OKF v0.2 の actor には、`human:` や `process:` のような接頭辞の書き方がある。一方、人の確認の判定に使うのは
`verified` の `human:` だけで、`generated.by` の値は判定に使わない。

値は frontmatter に二重引用符で囲んで書く。そのまま書くと YAML として壊れる文字があるので、拒む文字と
エスケープして書く文字を分ける必要がある。

## 決定

`generated.by` は自由な文字列にする。`mitodoke` は `generated.by` の値を判定に使わない。

- 拒むのは、空の値と、`"`・`\`・改行を含む値だけにする。改行は LF と CR の両方を指す
- タブなどのほかの制御文字は受け付け、二重引用符の中でエスケープして書く。`mitodoke new` の `--` の後の
  オプションの値で制御文字を拒む規則は、`generated.by` には当てない
- エージェントの書き方（`claude-code/<モデル ID>` など）は README の例にとどめる

空の値が何を指すかは [generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](empty-generated-by-is-zero-length-only.md) が決める。

受け付ける値と拒む値の規範は [generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md) が定める。

## 根拠

`mitodoke` は `generated.by` の値を判定に使わないので、形を限っても判定は何も変わらない。エージェントの名前の
付け方は使うツールごとに違うので、README の例で示せば足りる。

CR は LF と同じく行を分けるので、改行として拒む。ほかの制御文字を拒まなければ、起票の入力と `check` による
既存の item の検査に、要件のとおりの同じ規則を当てられる。

## 棄却した代替案

### `<種類>:<名前>` の形に限る

`human:<id>` や `agent:claude-code/<モデル ID>` のような形に限る案。形を限っても判定は変わらないうえ、今ある値を
書き換えることになる。

### `generated.by` でも制御文字を拒む

起票の入力と、`check` による既存の item の検査の規則が変わる。
