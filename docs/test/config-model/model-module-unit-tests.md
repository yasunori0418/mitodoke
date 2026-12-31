---
id: "CASE-9d1f7d5f-2669-4221-a4c3-6c4f6726f9a7"
type: test_case
name: "model のサブコマンドのモジュールの単体のテスト"
description: "model のサブコマンドが、生成物を今のファイルと比べて無いファイルと違うファイルだけを書くはずの変更にし、--check では書かずに差分の item にすることを、ステップごとの単体のテストで確かめる"
resource: "src/model.rs"
status: stable
covers:
  - "TC-169b038c-39aa-4c11-ac57-4fa57d30a2ea"
  - "TC-eef58254-2a45-47c8-bd7f-7ce5faefa64e"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T22:21:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:53:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:45+09:00"
---

# model のサブコマンドのモジュールの単体のテスト

## 確かめること

`src/model.rs` の単体のテストは、生成物を今のファイルと比べて書くはずの変更を決めるステップと、変更を書くか差分の item にする
ステップを確かめる。
[model は --check が無いとき、生成した内容と違うファイルだけを書き、同じ内容のファイルを item にしない](model-writes-only-differing-files.md)
と [model の --check は、コミットした model.yaml か sara.toml が設定から生成し直した結果と違えば、そのファイルを failed の item にして exit code 1 で終わり、どちらも同じなら exit code 0 で終わる](model-check-detects-drift.md)
の、ファイルごとの変更の決め方を確かめる。

| ステップ | 確かめる入力と結果 |
|---|---|
| 変更の決め方 | 無いファイルは `add`、違うファイルは `modify`、同じファイルは変更にしない。比較はバイト列で行い、末尾の改行だけが違う内容と UTF-8 でない内容も `modify` にする。読めないファイル（ディレクトリ）は誤りになる |
| 書き方 | `--check` では書かずに `outdated_file` の item にし、`--check` が無ければ書いて `file` の item にする |

## 範囲

exit code、エンベロープ、text 出力は `model` の受け入れテストが持つ。テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
