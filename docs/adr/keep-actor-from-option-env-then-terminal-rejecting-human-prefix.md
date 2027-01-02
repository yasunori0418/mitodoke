---
id: "ADR-e89757ca-8b92-44be-ad86-20ead49a7df5"
type: adr
name: "据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む"
description: "keep は記録した者を --by、環境変数 MITODOKE_KEEP_BY、端末からの実行に限る設定のコマンドから作った人の識別子の順に取り、オプションか環境変数で渡された human: で始まる値を引数の誤りにする。"
section: commands
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
  - "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
references:
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
  - "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
  - "ADR-f6b9c0f0-c5f1-4008-9c23-2a32b4b15b55"
  - "ADR-325bf792-a25d-4b71-8258-ae2713c01549"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:50:50+09:00"
---
# 据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む

- ステータス: stable
- 日付: 2027-01-02
- 関連: [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md), [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](generated-by-source-chosen-by-presence.md), [端末からの実行は stdin と stdout の両方が端末であることで判定する](terminal-run-judged-by-stdin-and-stdout.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

据え置きの記録は、記録した者を持つ。見直しの候補を直さなくてよいと判断するのは、多くの場合エージェントで、人が判断することもある。
だれが記録を書けるようにし、記録した者をどこから取るかを決める必要がある。

`mitodoke new` は、`generated.by` を引数、環境変数、端末からの実行に限る人の識別子の順に取る
（[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)）。

## 決定

据え置きの記録は、人も人以外も書ける。`keep` は、記録した者を次の順に取る。

1. 引数 `--by` の値
2. 環境変数 `MITODOKE_KEEP_BY` の値
3. どちらも無いときは、端末からの実行に限り、設定に定義したコマンドの出力から作った `human:<id>`

出どころは、値が空かどうかではなく、指定があるかで選ぶ。`new` の `generated.by` と同じ取り方である
（[generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](generated-by-source-chosen-by-presence.md)）。
選んだ出どころの値が空なら、引数の誤りとして拒み、次の出どころへは移らない。

`--by` か環境変数で渡された値が `human:` で始まるときは、引数の誤りにする。`human:` の識別子は、端末からの実行で、設定のコマンドの
出力からだけ取る。

記録した者の値が、制御文字・二重引用符・バックスラッシュを含むときも拒む。

どちらも無く、端末も無い実行では、記録を拒む。

端末からの実行の判定は [端末からの実行は stdin と stdout の両方が端末であることで判定する](terminal-run-judged-by-stdin-and-stdout.md) が、
コマンドの出力を拒む規則は [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../requirements/human-id-command.md) が持つ。

## 根拠

据え置きの記録は `verified` ではなく、基準時刻を動かさない。人以外が書いても、人の確認を必須にした再確認待ちには影響しない。

取る順を `new` と揃えれば、利用者は順を 1 つ覚えるだけで済む。

`human:` で始まる値を渡せなければ、人の判断として残る記録は、端末からの実行で書いたものだけになる。

## 棄却した代替案

### 人だけが端末から書ける

下流を直さないと判断するのは、多くの場合エージェントである。記録が残らないか、人が数十件を書くことになる。

### 空の値を指定なしとみなして、次の出どころへ移る

環境変数を空に設定した誤りに気づけない。端末で動くエージェントの実行に、人の識別子が書かれうる。

### 記録の形と読み取りだけを決め、書く手段は後の作業に回す

書く手段が無いあいだは、記録が 1 件も残らない。

### `new` と同じく、渡された `human:` の値を拒まない

記録した者が人か人以外かを、あとから見分けられなくなる。
