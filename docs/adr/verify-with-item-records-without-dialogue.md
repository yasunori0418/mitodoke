---
id: "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
type: adr
name: "verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する"
description: "mitodoke verify に item を渡した実行は、ビューアも入力待ちも持たず、拒む条件を確かめ、solution と use_case なら確認の問いを stderr に出してから、1 本の人の確認を記録してコミットし、結果だけを stdout に出す。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-05ab6fb0-899b-46e7-a853-82ed1b6857ff"
  - "ADR-e4acde59-4291-468b-970e-7ff38f93032f"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:24:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:39+09:00"
---
# verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md), [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](verify-stops-when-judgement-timestamps-unreadable.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
は、`mitodoke verify <item>` を、対話を持たずに 1 本を記録する実行とした。`verify <item>` は `--json` を持ち、
`--json` の stdout にはエンベロープだけを出す。一方で、`solution` と `use_case` では、記録する前に確認の問いを
表示すると決めている。何をどの順に行い、どこに何を出すかを決める必要があった。

## 決定

`mitodoke verify <item>` は、ビューアも入力待ちも持たず、次の順に 1 本を記録する。

1. 端末からの実行であることを確かめる
2. 人の識別子を取る
3. `<item>` が指す item を決める
4. 拒む条件を確かめる。`<item>` が `deprecated` であること、そのファイルに未コミットの変更があること、`verified` が
   書き足せない形であること、グラフの有効な item の時刻を読めないことのどれかに当たれば、何も書かずに
   exit code 2 で終わる。時刻を読めない item で止める範囲は
   [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](verify-stops-when-judgement-timestamps-unreadable.md)
   が決める
5. `solution` と `use_case` なら、確認の問いを stderr に出す
6. `verified` に記録する
7. 記録したファイルをコミットする
8. 結果（text か、`--json` のエンベロープ）を stdout に出す

確認済みの item も記録できる。コミットに失敗したときの扱いは、この ADR では決めない。

## 根拠

- 入力待ちを持たなければ、stdout には結果だけが出て、`--json` の出力がエンベロープだけになる
- 確認の問いを stderr に出せば、`--json` の実行でも人が問いを読める
- 確認済みの item を拒まないので、人が確認し直した item を、もう一度記録できる
- `deprecated` の item は有効な item ではないので、人の確認を記録しない

次の 2 点は、この形の弱い点として受け入れる。

- 打ち間違えた ID やパスが別の item を指すと、その item にそのまま記録する
- 確認の問いは出すだけで、人が読んだことを確かめる入力が無い

## 棄却した代替案

### 対話の 1 本と同じ流れにする

ビューアで表示し、記録するかを選ばせる案。`verify <item> --json` でも、stdout に対話が混ざる。
