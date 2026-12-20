---
id: "RISK-e25dd3d2-11ce-4468-b7cd-c084d04fdcf1"
type: risk
name: "init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する"
description: "init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する"
likelihood: low
impact: high
level: medium
quality_characteristic: reliability
section: config-model
status: stable
threatens:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-17T21:51:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:58:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:34:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:14+09:00"
---
# init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する

## リスク

[init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない](../requirements/init-creates-config-file-only.md)
が破れる懸念である。失敗の向きは次の 2 つある。

- すでにある `mitodoke.yaml` を、拒まずに初期の内容で上書きする
- mitodoke の文書管理の規範を、適用先の製品へ複製する

最も重い向きは、既存の `mitodoke.yaml` を上書きする向きで、この risk はこの向きで採点する。上書きは
`init` が成功で終わるので、利用者が設定の中身を開くまで誤りは表に出ない。複製された規範は、適用先の製品が
mitodoke の規範を自分のものと取り違える原因になるが、ファイルを消せば戻せるので軽い向きである。

## 実現性

likelihood は low とした。変わりやすさは低い。規則はファイルがあるかの 1 つの分岐で、`init` だけが使う。
見逃しやすさも低い。`init` の受け入れテストが、書く先にファイル・ディレクトリ・シンボリックリンクがあるときに拒み、
その種類と内容を変えないことと、作るものが設定ファイルだけであることを確かめている。

impact は high とした。上書きは利用者の環境の実データを壊し、`mitodoke.yaml` がコミット前の変更を持って
いれば、再実行では回復できない。
