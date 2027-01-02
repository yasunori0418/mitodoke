---
id: "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
type: adr
name: "verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる"
description: "mitodoke verify の対話は -i か --interactive を渡したときだけ始め、選んだ枝を上流から順にたどって人の確認を記録する。オプションも item も無い実行と、対話に item か --json を併せた実行は、引数の誤りにする。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
supersedes:
  - "ADR-d9fcb647-d672-4925-be78-fc5f47154b02"
references:
  - "ADR-7f129590-f719-42a9-b50e-8f94392dcfb8"
  - "ADR-877d0e25-9eb2-4090-8a0a-8748b3db4edb"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:51:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:25+09:00"
---
# verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる

- ステータス: stable
- 日付: 2026-12-31
- 関連: [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・export・check に分け、init は初期の設定ファイルを生成する](subcommands-split-ten-ways-with-init-creating-config.md), [上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。item を指定しない verify が対話で枝をたどる ADR の、対話の決定を書き直した

## 背景

`mitodoke verify` には、1 本の item に人の確認を記録する実行と、対話で枝を選んで上流から順に item を読みながら
人の確認を記録する実行がある。対話は候補と確認の問いを stdout に書き続けるので、結果のエンベロープだけを stdout に
出す `--json` と両立しない。どの引数で対話を始めるかを決める必要があった。

## 決定

`verify` の対話は、`-i`（`--interactive`）を渡したときだけ始める。

| 実行 | 扱い |
|---|---|
| `mitodoke verify -i` | 対話を始める |
| `mitodoke verify <item>` | 1 本を記録する。対話を持たない |
| `mitodoke verify`（どちらも無い） | 引数の誤りで exit code 2 |
| `mitodoke verify -i <item>` | 引数の誤りで exit code 2 |
| `mitodoke verify -i --json` | 引数の誤りで exit code 2 |

- 対話は、人に枝を選ばせ、選んだ枝の item を上流から順に表示して、人の確認を記録する
- 確認を記録するときに、人はコメントを入力できる
- コメントの行き先とコミットの仕方は、この ADR では決めない

## 根拠

- 下流の item は上流の item を前提に書かれる
  （[上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md)）。
  上流から順に読めば、下流を読むときには、その前提の上流をすでに確かめている
- 対話を明示のオプションで始めれば、stdout に対話が出る実行と、結果だけが出る実行を、引数で見分けられる
- `-i --json` を誤りにすれば、JSON を待つ呼び手は、対話の途中で待たされずに、引数の誤りを知れる

## 棄却した代替案

### item を指定しない `verify` を対話にする

オプションを足さずに済むが、対話とエンベロープが stdout に混ざる。

### `-i --json` の `--json` を無視する

JSON を待つ呼び手に text の対話が返り、原因が分からない。

### item を 1 本ずつ指定する `verify` だけを持つ

use_case
[上流の変更で再確認が要る成果物を知り、人の確認を記録する](../use-cases/review-stale-artifacts-and-record-verification.md)
が、item を指定せずに枝をたどって確認することを求めている。
