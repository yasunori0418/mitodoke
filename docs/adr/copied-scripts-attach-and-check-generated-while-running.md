---
id: "ADR-c5bef9d5-4ad5-40be-b65e-cae7f97b795a"
type: adr
name: "写した script が動いている間は、sara-new が SARA_NEW_GENERATED_BY から generated を付け、okf-frontmatter.sh が OKF のキーの形を確かめる"
description: "写した shell script で自身の文書を管理している間は、sara-new が環境変数 SARA_NEW_GENERATED_BY から generated を付けて空の値と二重引用符・バックスラッシュ・改行（LF）を含む値を拒み、dev/tests/okf-frontmatter.sh が入れ子の OKF のキーと stale_after の形を確かめ、平たいキーは手書きの docs/model.yaml のフィールドにする。"
section: migration-records
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-d1f2d28b-31d4-42b6-a10c-7467a8a7b395"
  - "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
  - "ADR-85654ec4-ea92-4a1b-a8eb-0cfeacc5a179"
  - "ADR-e0faef6d-5dd6-46a9-a8d8-42d63003ce99"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:47:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:20+09:00"
---
# 写した script が動いている間は、sara-new が SARA_NEW_GENERATED_BY から generated を付け、okf-frontmatter.sh が OKF のキーの形を確かめる

- ステータス: stable
- 日付: 2026-12-20
- 関連: [写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md), [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md), [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md), [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md), GitHub Issue #303, `dev/scripts/sara-new.sh`, `dev/tests/okf-frontmatter.sh`, `docs/model.yaml`
- 起点: issue #303 の計画（2026-12-20）で確定。item に生成者・確認の記録・期限のフィールドを持たせる ADR の「決定」節のうち、写した script の挙動の決定を書き直した

## 背景

[写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md)
と決めているので、CLI が置き換えるまでは、写した script が item の `generated` を付け、OKF のキーの形を確かめる。

製品の `generated.by` の取り方と値の規則、OKF のキーの検査は、次の ADR が決める。

- [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)
- [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)
- [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md)

写した script はこれらと別の環境変数と別の検査を持つので、script の側の挙動を別に決める必要がある。

## 決定

この決定は、写した shell script で mitodoke 自身の文書を管理している間だけ有効とする。CLI が script を
置き換えたら、この ADR を置き換える。

- 起票では `sara-new` が `generated` を付け、`by` を環境変数 `SARA_NEW_GENERATED_BY` から取る。未設定か空の値と、
  二重引用符・バックスラッシュ・改行（LF）を含む値では起票を拒む（exit 2）
- 入れ子のキー（`generated`・`verified`・`sources`）と `stale_after` の形は `dev/tests/okf-frontmatter.sh` が
  確かめる
- 平たいキーは手書きの `docs/model.yaml` のフィールドにして、`sara check` に確かめさせる

## 根拠

sara は入れ子のキーに型を持たないので、形を確かめる処理は契約テストに置くしかない。平たいキーはモデルの
フィールドとして宣言すれば、sara が確かめる。

## 棄却した代替案

元の ADR に、この決定と比べた別案は無い。
