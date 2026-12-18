---
id: "TC-4be446aa-a32e-4839-9cfd-63a34ec58752"
type: test_condition
name: "flake は sara の CLI を配り、その CLI は mitodoke が組み込む sara-core と同じタグから作られる"
description: "flake は sara の CLI を配り、その CLI は mitodoke が組み込む sara-core と同じタグから作られる"
status: stable
mitigates:
  - "RISK-9aa5aa6a-bb4e-4249-af5b-4df0c1ce18a7"
  - "RISK-afb7a2bc-0438-478a-b957-e1adda830c90"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-18T20:54:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:35:42+09:00"
---

# flake は sara の CLI を配り、その CLI は mitodoke が組み込む sara-core と同じタグから作られる

## 検証のテーマ

mitodoke の flake が sara の CLI を出力に持ち、その CLI が、mitodoke が組み込む sara-core と同じタグから作られる
ことを確かめる。
[Nix flake で配り、組み込む sara-core と同じタグの sara の CLI を一緒に配る](../../requirements/distribution-by-nix-flake.md)
に当たる。確かめるのは、flake の出力に sara の CLI があることと、`Cargo.lock` の sara-core のタグと flake の
input の sara のタグの一致である。この一致は
[sara は配る CLI の版が上がるときに組み込む版も上げ、同じタグに揃える](../../quality/sara-version-upgrade-policy.md)
が版を上げる pull request に求める状態でもある。

次の 2 つの risk の失敗の向きを拾う。

- [flake が、組み込んだ sara-core と違うタグの sara の CLI を配る](../../risks/flake-ships-mismatched-sara-cli.md):
  違うタグの CLI を配る向きと、CLI を配らない向き。配ることは同じタグであることの前提なので、1 つのテーマに
  まとめた
- [sara-core の破壊的変更で、読み込みと検査の結果が気づかないうちに変わる](../../risks/sara-core-breaking-change-alters-results.md):
  sara-core を上げたときに、一緒に配る sara の CLI の検査と結果が食い違う向き
