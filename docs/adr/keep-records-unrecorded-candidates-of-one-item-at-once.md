---
id: "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
type: adr
name: "据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く"
description: "サブコマンド keep は下流の item を 1 つ取り、当たる据え置きの記録の無い見直しの候補の上流のすべてに記録を 1 度に書き、書く候補が無ければ入力の誤りで終え、コミットはしない。"
section: commands
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
references:
  - "ADR-fc12224d-5990-4cac-bf2a-97b7d80f422b"
  - "ADR-74162ab6-e6be-46ae-be88-b7ad55d629c5"
  - "ADR-37ca0d47-53ed-4b0f-b8c5-c4d73d0e0113"
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:31:49+09:00"
---
# 据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md), [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md), [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

見直しの候補を更新せずそのままにする判断は、据え置きの記録として残す
（[据え置きの記録だけを残し、見直しの候補は実行のたびに frontmatter の時刻から導く](keep-records-hold-only-judgements-with-candidates-derived-each-run.md)）。
候補になった下流の item には、新しくなった上流が 2 つ以上あることがある。どのサブコマンドで、どの単位に記録を書くかを
決める必要がある。

## 決定

- 据え置きの記録は、サブコマンド `keep` で書く。形は `mitodoke keep <item> --reason <文> [--by <actor>]` とする
- `<item>` は下流の item の ID かファイルのパスで、1 つだけ取る
- `keep` は、渡された item の見直しの候補の上流のうち、当たる記録の無いもののすべてに、記録を 1 度に書く
- 見直しの候補が無い item と、候補の上流のすべてに当たる記録がある item では、入力の誤りとして exit code 2 で終わり、何も書かない
- `refines` の辺の再確認待ちには、記録を書かない
- `keep` はファイルを書くだけで、git のコミットはしない

見直しの候補の定義は [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](review-candidates-only-listed-for-other-propagating-relations.md) が、
記録が当たる条件は [据え置きの記録は、上流の generated.at が記録と同じ時刻のあいだだけ候補に当てる](keep-record-matches-while-upstream-generated-at-is-same-instant.md) が、
exit code の共通の規則は [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md) が持つ。

## 根拠

下流を直さなくてよいかは、下流の item を読み、新しくなった上流と見比べて判断する。下流 1 つを単位にすれば、1 度の判断を
1 度の実行で残せる。

書く候補が無いのに成功で終えると、実行した者は、判断が記録されたと受け取る。

`refines` の辺の再確認待ちは、人の確認を必須にする状態である。据え置きの記録は、その確認の代わりにならない。

## 棄却した代替案

### 書いたあと自動でコミットする

いまの git のモジュールは、追跡していない新しいファイルをコミットできない。エージェントの作業の途中に、コミットが挟まることにもなる。
