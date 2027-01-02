---
id: "ADR-5475649a-5578-4ccf-82ac-e878d5c37b57"
type: adr
name: "verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす"
description: "mitodoke verify は端末からの実行でだけ human:<id> と時刻を記録し、そうでない実行を拒む。人の確認の入力は、item を渡した実行では端末で実行したことそのもの、対話では記録すると選んだこととする。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
supersedes:
  - "ADR-118fc416-3137-43b9-ab5b-49899dd4b2dc"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
  - "ADR-b9a7b27b-57ea-41cc-9509-126bea9d6d3e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:48:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:32+09:00"
---
# verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md), [human: 以外の verified も受け付け、基準時刻には数えるが人の確認には数えない](non-human-verified-accepted-not-counted-as-human.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。verify は端末で人が確認を入力したときだけ確認の記録を書く ADR を書き直した

## 背景

`verified` は人の確認を記録する。自動化が、人が確認したという印を知らないうちに付けてはならない。人が YAML を手で
書くだけでは、エージェントが同じ値を書くことを機械で止められない。

`verify` には、対話で枝をたどる実行と、item を 1 本渡す実行がある。item を渡した実行は、ビューアも入力待ちも
持たない（[verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md)）。
入力待ちの無い実行で、何を人の確認の入力とみなすかを決める必要があった。

## 決定

`mitodoke verify` は、端末からの実行でだけ、人の確認として `human:<id>` と時刻を書く。端末からの実行でないとき
（CI やエージェント）は、記録を拒む。

人の確認の入力とみなすものは、実行の種類ごとに次のとおりとする。

- `mitodoke verify <item>`: 端末で実行したことそのもの
- `mitodoke verify -i`: 表示した item に「記録する」を選んだこと

疑似端末を使えばこの端末での確認を越えられるので、この確認は人の確認の証明ではない。人の確認を最終的に示すのは、
人がその変更をコミットしたという記録である。

書く内容と拒む条件は [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
が定める。`<id>` の取り方は、この ADR では決めない。

## 根拠

- エージェントや CI が実行するコマンドは、ふつう端末を持たない。端末での確認で、エージェントが人の確認を書くことを機械的に止められる
- `verify <item>` は、人が item を名指して端末で打つコマンドである。打ったことを入力とみなせば、入力待ちを持たずに記録できる
- 人が YAML を手で書く方式のままでは記録の手間が減らないので、人が確認を書く手間を減らす手段が要る

## 棄却した代替案

### コマンドを作らず、人が YAML を手で書く

記録の手間が減らず、エージェントが書くことを機械で止める手段も無い。

### 端末かどうかを確かめず、人かどうかを actor の書式で見分ける

エージェントが人の確認を書くことを止められない。

### `verify <item>` だけ、stdin が端末であれば受け付ける

`verify <item> --json | jq` を使えるが、stdout をパイプにした呼び手が人の確認を書く経路を開ける。`new` と共有する判定も、
2 つに分かれる。
