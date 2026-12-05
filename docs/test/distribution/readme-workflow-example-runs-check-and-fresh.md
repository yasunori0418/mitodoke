---
id: "TC-a6116ee7-0ba1-4309-b223-5ce13252cffe"
type: test_condition
name: "README の workflow の例は Nix で mitodoke を入れて check を実行し、pull request では基準のリビジョンに対する fresh も実行する"
description: "README の workflow の例は Nix で mitodoke を入れて check を実行し、pull request では基準のリビジョンに対する fresh も実行する"
technique: decision_table
status: stable
mitigates:
  - "RISK-2dac132a-a227-45b8-94f7-21c3492c0f8d"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:00:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:10+09:00"
---

# README の workflow の例は Nix で mitodoke を入れて check を実行し、pull request では基準のリビジョンに対する fresh も実行する

## 検証のテーマ

README の GitHub Actions の workflow の例が、[CI 連携は CLI と workflow の例で提供する](../../requirements/ci-integration-form.md)
の決めた段を持つことを確かめる。例は Nix で mitodoke を入れて `mitodoke check` を実行し、pull request では
基準のリビジョンに対する `mitodoke fresh --base` も実行する。pull request でないときに `mitodoke fresh` を
実行するかは、要件が問わないので確かめない。

[README の workflow の例が動かなくなるか、mitodoke 自身の CI と食い違う](../../risks/ci-example-diverges-from-own-ci.md)
のうち、例が Nix での入れ方かサブコマンドの引数の変化に追随せず、写しても動かない向きを拾う。この向きでは、
例を写した CI が落ちるか、`mitodoke fresh --base` の段が働かないまま通る。後者を、pull request かどうかの分岐で
確かめる。

## テスト設計

技法は `decision_table` にした。要件の規則は、イベントが pull request かどうかの 1 つの条件で、実行する段の組が
変わる形をしている。条件と段は要件の仕様の文から取った。

- 条件: イベントが pull request である
- 段: Nix で mitodoke を入れる、`mitodoke check` を実行する、基準のリビジョンに対して `mitodoke fresh` を実行する

規則の段は、その条件で例が持たなければならない段である。pull request のときは 3 つの段をすべて実行する。
そうでないときは Nix で mitodoke を入れる段と `mitodoke check` の段を実行する。このときに `mitodoke fresh` を
実行するかは要件が問わないので、規則の段に含めず、実行しないことも期待にしない。
