---
id: "TC-df297039-f33f-42fd-a6f6-c64162997101"
type: test_condition
name: "init が作るのは初期の mitodoke.yaml と、設定が型ごとに持つ置き場所のディレクトリだけである"
description: "init が作るのは初期の mitodoke.yaml と、設定が型ごとに持つ置き場所のディレクトリだけである"
status: stable
mitigates:
  - "RISK-e25dd3d2-11ce-4468-b7cd-c084d04fdcf1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:25:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:51+09:00"
---

# init が作るのは初期の mitodoke.yaml と、設定が型ごとに持つ置き場所のディレクトリだけである

## 検証のテーマ

`init` が作るファイルとディレクトリが、初期の `mitodoke.yaml` と、設定が型ごとに持つ置き場所のディレクトリ
だけであることを確かめる。
[init は初期の mitodoke.yaml と型ごとの置き場所のディレクトリを作り、既存の mitodoke.yaml を上書きしない](../../requirements/init-creates-config-and-directories.md)
が、作るものをこの 2 つにし、mitodoke の文書管理の規範を適用先の製品へ複製しないと定める。

拾う失敗の向きは
[init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する](../../risks/init-overwrites-existing-config.md)
の、mitodoke の文書管理の規範を適用先の製品へ複製する向きである。作るものを閉じた集合で書くので、規範を
複製しないことは、`init` の後に増えたファイルとディレクトリの一覧を期待の集合と照らして機械で確かめられる。
