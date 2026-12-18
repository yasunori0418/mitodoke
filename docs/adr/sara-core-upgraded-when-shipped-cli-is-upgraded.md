---
id: "ADR-adaa4255-32b6-4005-82fc-1ad355bc4dcf"
type: adr
name: "sara は配る CLI の版が上がるときに組み込む版も上げ、Cargo.lock と flake の input を同じタグに揃える"
description: "flake の input の更新で配る sara の CLI の版が上がるときに、同じ pull request で組み込む sara-core も同じタグへ上げると決める。"
section: distribution
status: stable
sources:
  - id: "pr-292"
    resource: "https://github.com/yasunori0418/mitodoke/pull/292"
    title: "chore(flake): flake.lock と dev/flake.lock を更新する"
justifies:
  - "QA-927c1c38-06b7-4980-baf1-d354a9470203"
supersedes:
  - "ADR-624291a9-2be5-44c8-8dbc-b70784e69222"
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-18T20:53:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-18T21:25:48+09:00"
---
# sara は配る CLI の版が上がるときに組み込む版も上げ、Cargo.lock と flake の input を同じタグに揃える

- ステータス: stable
- 日付: 2026-12-18
- 関連: [sara は必要なときに上げ、Cargo.lock と flake の input を同じタグに揃える](sara-upgraded-when-needed.md), GitHub Pull Request #292
- 起点: flake.lock の更新（#292）で版がずれたことを受けて、2026-12-18 に確定。[sara は必要なときに上げ、Cargo.lock と flake の input を同じタグに揃える](sara-upgraded-when-needed.md) を書き直した

## 背景

組み込む sara-core と配る sara の CLI は、同じタグに揃えると決めている。これまでは、mitodoke に要る機能や修正が新しいタグに入ったときにだけ上げることにしていた。

flake の input を更新すると、配る sara の CLI は新しいタグに上がる。この更新は nixpkgs などと一緒に定期に行うので、sara-core を据え置くと、2 つの版がずれる。flake.lock の更新だけを行った pull request で、実際に 2 度ずれた。

## 決定

- flake の input の更新で配る sara の CLI の版が上がるときは、同じ pull request で、組み込む sara-core を同じタグへ上げる
- その pull request で、受け入れテストと、mitodoke 自身の文書に対する `mitodoke check` を成功させる
- 同じ pull request で揃えられないときは、sara の CLI が上がる input の更新を見送る
- upstream に無い修正は、fork から upstream へ pull request を出し、取り込まれたタグで上げる

## 根拠

版を揃える決定を保つには、片方が上がる機会に、もう片方も上げるしかない。配る CLI は input の更新で上がるので、上げる時機をそこに合わせる。小さい差のうちに追従すれば、破壊的変更をまとめて追うより、1 回の直しが小さくなる。

## 棄却した代替案

### 要る機能や修正が入ったときにだけ上げる

前の決定である。flake の input を更新するたびに配る CLI だけが上がり、版がずれる。ずれを避けるには input の更新を止めることになり、同じ input が持つほかのパッケージの更新も止まる。

### 新しいタグが出るたびに上げる

依存の更新を知らせるツールで pull request を作る案。flake の input の更新と別に pull request が増え、揃える機会が 2 つに分かれる。
