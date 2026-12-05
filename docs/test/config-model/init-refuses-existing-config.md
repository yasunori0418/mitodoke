---
id: "TC-996f2265-7f54-4a55-9835-d869677d8511"
type: test_condition
name: "init は mitodoke.yaml がすでにあるとき、その内容を変えずに拒む"
description: "init は mitodoke.yaml がすでにあるとき、その内容を変えずに拒む"
status: stable
mitigates:
  - "RISK-e25dd3d2-11ce-4468-b7cd-c084d04fdcf1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:25:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:47+09:00"
---

# init は mitodoke.yaml がすでにあるとき、その内容を変えずに拒む

## 検証のテーマ

`mitodoke.yaml` がすでにあるときに、`init` が上書きせずに拒み、`mitodoke.yaml` の内容が実行の前と同じで
あることを確かめる。
[init は初期の mitodoke.yaml と型ごとの置き場所のディレクトリを作り、既存の mitodoke.yaml を上書きしない](../../requirements/init-creates-config-and-directories.md)
が、すでにある `mitodoke.yaml` を上書きせずに拒むと定める。

拾う失敗の向きは
[init が既存の mitodoke.yaml を上書きするか、規範を適用先へ複製する](../../risks/init-overwrites-existing-config.md)
の、すでにある `mitodoke.yaml` を拒まずに初期の内容で上書きする向きである。この risk はこの向きで採点されて
いる。上書きは `init` が成功で終わるので、exit code だけでなく、実行の後の `mitodoke.yaml` の内容を実行の前と
照らす。確かめ方は、既存のファイルを上書きせずに落ちることを確かめる `dev/tests/sara-new.sh` の確かめ方を
写せる。
