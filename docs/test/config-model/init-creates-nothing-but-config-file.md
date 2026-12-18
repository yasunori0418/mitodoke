---
id: "TC-df297039-f33f-42fd-a6f6-c64162997101"
type: test_condition
name: "init が作るのは初期の mitodoke.yaml だけである"
description: "init が作るのは初期の mitodoke.yaml だけである"
status: stable
mitigates:
  - "RISK-e25dd3d2-11ce-4468-b7cd-c084d04fdcf1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T14:25:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:58:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:38:07+09:00"
---

# init が作るのは初期の mitodoke.yaml だけである

## 検証のテーマ

`init` が作るファイルとディレクトリが、初期の `mitodoke.yaml` だけであることを確かめる。`--config` を付けたときは、増えるのが
そのパスのファイルだけで、作業ディレクトリに `mitodoke.yaml` ができないことも確かめる。そのパスの親のディレクトリが無いときは、何も作られないことも確かめる。
[init は初期の mitodoke.yaml だけを作り、既存のものを上書きしない](../../requirements/init-creates-config-file-only.md)
が、作るものを初期の `mitodoke.yaml` だけにし、型ごとの置き場所のディレクトリを作らず、mitodoke の文書管理の規範を
適用先の製品へ複製しないと定める。

拾う失敗の向きは
[init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する](../../risks/init-overwrites-existing-config.md)
の、mitodoke の文書管理の規範を適用先の製品へ複製する向きである。作るものを閉じた集合で書くので、規範を
複製しないことは、`init` の後に増えたファイルとディレクトリの一覧を期待の集合と照らして機械で確かめられる。
