---
id: "RISK-42312f8a-458e-4bb8-ab5d-d6518485830f"
type: risk
name: "端末からの実行でないのに、人の確認や human: の generated.by を書く"
description: "端末からの実行でないのに、人の確認や human: の generated.by を書く"
likelihood: medium
impact: high
level: high
quality_characteristic: security
section: foundation
status: stable
threatens:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
  - "DSG-492d1939-13ab-48b3-bfa1-cf3aded23b97"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T15:14:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:00:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:59+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:20+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T15:17:06+09:00"
---
# 端末からの実行でないのに、人の確認や human: の generated.by を書く

## リスク

エージェントや CI のような端末からでない実行が、人の確認や人の識別子を書く懸念である。失敗の向きは次の
2 つある。

- `verify` が、端末からの実行でないのに `human:<id>` の要素を `verified` に書く。
  [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
  が破れる
- `new` が、`generated.by` を環境変数 `MITODOKE_GENERATED_BY` からも引数 `--by` からも取れず端末からの
  実行でもないのに、設定のコマンドの出力から `human:<id>` を作って書く。
  [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md)
  が破れる

最も重い向きは、人の確認を偽って書く向きで、この risk はこの向きで採点する。書かれた `human:` の要素は
本物の人の確認と見分けが付かないので、誤りは表に出ない。具体的な経路の 1 つは、写した
`dev/scripts/sara-verify.sh` が持つ、端末の判定を外す環境変数 `SARA_VERIFY_TTY` である。要件は製品に
この種の環境変数を禁じているので、移植で持ち込めば判定を外す経路になる。

[端末からの実行の判定を共通のモジュールの 1 か所に置く](../design/terminal-run-detection.md) への辺は、
判定を `new` と `verify` で共有する設計に固有の面を指す。判定の誤りは 2 つのサブコマンドに一度に及び、
サブコマンドごとに判定する設計へ差し替えれば、この面は消える。

## 実現性

likelihood は medium とした。変わりやすさは高い。判定は stdin と stdout の両方が端末かという 1 つの条件で、
1 か所に置くが、`verified` に書く経路は今後も変わりうる。経路が加われば、判定を通さずに人の確認を書く入口になりうる。
見逃しやすさは低い。`new` と `verify` の受け入れテストが、端末の場合を疑似端末で作り、
標準入力と標準出力の両方が端末である実行でだけ人の識別子を書くことと、片方か両方が端末でない実行を拒むことを
確かめている。`new` では、`generated.by` を引数からも環境変数からも取れない実行で確かめている。端末の判定を外すのに使われうる 2 つの名前の環境変数を置いても拒むことも、どちらの受け入れテストも確かめている。

impact は high とした。偽の人の確認は、後から見つけても本物の確認と区別して取り除けず、再実行では
回復できない。

`new` と `verify` ができたあとに採点を見直し、likelihood は medium のままとした。受け入れテストが覆うのは、いまある経路
だけで、あとから加わる経路は覆わないためである。
