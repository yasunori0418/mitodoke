---
id: "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
type: adr
name: "generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る"
description: "mitodoke new は generated.by を --by、環境変数 MITODOKE_GENERATED_BY の順に取り、どちらも無いときは端末からの実行に限り設定のコマンドの出力から human:<id> を作り、端末の無い実行では起票を拒む。"
section: commands
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
supersedes:
  - "ADR-83279925-6de1-44cd-a4bc-6923b0ed900b"
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
  - "ADR-79c6a5d6-ee56-4516-a61b-98c611da9082"
references:
  - "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
  - "ADR-f92ea990-92bb-45c1-9b2a-f71aebfbd9ac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:09+09:00"
---
# generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る

- ステータス: stable
- 日付: 2026-12-20
- 関連: [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](generated-by-source-chosen-by-presence.md), [端末からの実行は stdin と stdout の両方が端末であることで判定する](terminal-run-judged-by-stdin-and-stdout.md), [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](id-command-output-rules-applied-to-new.md), [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md), [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。generated.by は環境変数か引数で受け取り、無ければ端末に限り人の識別子にする ADR と、item に生成者・確認の記録・期限のフィールドを持たせる ADR の「決定」節のうち起票で actor を取る決定を書き直した

## 背景

`mitodoke new` は、起票のときに `generated.by`（誰が作ったか）を書く。その値をどこから、どの順に取るかを
決める必要がある。

写した `sara-new` は環境変数だけから取り、無いか空なら起票を拒む。この取り方では、人も起票のたびに環境変数を
設定することになる。`mitodoke` では、人の識別子を取るコマンドを設定に定義できるので、`generated.by` にも同じ
コマンドを使える。

## 決定

`mitodoke new` は、`generated.by` を次の順に取る。

1. 引数 `--by` の値。環境変数もあるときは `--by` を使う
2. 環境変数 `MITODOKE_GENERATED_BY` の値
3. どちらも無いときは、端末からの実行に限り、設定に定義した `<id>` を取るコマンドの出力から作った `human:<id>`

どちらも無く、端末も無い実行（エージェントや CI）では起票を拒む。

TTY は疑似端末で越えられるので、この判断は人の実行の証明ではない。

順のほかの細目は、次の ADR が決める。

- 空の値の扱い: [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](generated-by-source-chosen-by-presence.md)
- 端末からの実行の判定: [端末からの実行は stdin と stdout の両方が端末であることで判定する](terminal-run-judged-by-stdin-and-stdout.md)
- コマンドの出力を拒む規則: [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](id-command-output-rules-applied-to-new.md)
- コマンドの書き方と、キーが無いときの扱い: [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md)

取り方の規範は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md) が定める。

## 根拠

引数は実行ごとに明示した入力で、環境変数は暗黙の入力である。明示した入力を優先すれば、入力をすべて引数で
与える実行が環境に左右されない。

人は、`<id>` を取るコマンドを設定しておけば、起票のたびに環境変数を設定しなくて済む。

エージェントが実行するコマンドには端末が無いので、環境変数を設定し忘れると起票が拒まれる。これが、
エージェントの作った item を人の作ったものとして記録しないための仕組みになる。

## 棄却した代替案

### 環境変数か引数で必ず渡す

どちらも無ければ、端末からの実行でも起票を拒む案。確実だが、人も起票のたびに `human:<id>` を設定することになる。

### 端末の有無を問わず、設定のコマンドから作る

エージェントが環境変数を設定し忘れると、エージェントの作った item が人の作ったものとして記録される。

### 引数と環境変数の両方があるときは、環境変数を使う

入力をすべて引数で与えても、環境に残った環境変数が `--by` を上書きし、実行が環境に左右される。

### 引数と環境変数の両方があるときは、誤りとして exit 2 で終える

どちらを使うかの取り違えは起きないが、入力をすべて引数で与える実行が、環境に残った環境変数で失敗する。
