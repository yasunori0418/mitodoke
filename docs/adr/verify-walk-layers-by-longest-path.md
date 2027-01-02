---
id: "ADR-319f319a-e826-4709-a779-55155e332340"
type: adr
name: "item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない"
description: "item を指定しない verify は、枝の根からたどる最も長い経路の長さで item の層を決めて層の順に示し、どの item もその上流の item より先に示さない。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:51:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:49+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:37+09:00"
---
# item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない

- ステータス: stable
- 日付: 2026-12-04
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
で、item を指定しない `mitodoke verify` は、選んだ枝の item を上流から順に表示すると決めた。根拠は、上流から
順に読めば、下流を読むときには、その前提の上流をすでに確かめているからである。「上流から順」の定義と、
複数の経路で届く item をどの位置で示すかは決めていなかった。

写した `sara-verify` は幅優先で並べ、複数の親から届く item を最初に届いた層に置く。この方式では、親の 1 つが
もっと深い層にあるときに、下流の item が上流より先に示される。これはスクリプトを読んで導いた結果で、実行して
確かめてはいない。

## 決定

item を指定しない `mitodoke verify` は、選んだ枝の item を次の順に示す。

- どの item も、その上流の item より先に示さない
- item の層は、枝の根からたどる最も長い経路の長さで決める。複数の経路で届く item は 1 度だけ、最も深い層で示す
- 同じ層の中は ID の順にする

順の規範は [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md) が定める。

## 根拠

- 最も長い経路で層を決めれば、どの item も、そのすべての上流より深い層に置かれる。上流から順に読めば前提を確かめてから下流を読める、という根拠が、経路の長さと ID の付き方に依らずに成り立つ
- 並びを規則から 1 つに決めれば、受け入れテストが具体的な並びを期待にするときの出どころが要件に残る

## 棄却した代替案

### 写した sara-verify の幅優先（最初に届いた層）を要件にする

ID の付き方と経路の長さによって、下流が上流より先に示される。上流から順に読む根拠に反するので採らなかった。

### 上流より先に示さないことだけを要件にして、並びは実装に任せる

受け入れテストが具体的な並びを期待にするときの出どころが、要件に残らないので採らなかった。
