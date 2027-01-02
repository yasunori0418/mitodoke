---
id: "REQ-923588d9-7f6a-499f-9afd-1fed7e7420db"
type: requirement
name: "keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する"
description: "mitodoke keep は、下流の item を 1 つ取り、当たる据え置きの記録の無い見直しの候補の上流のすべてに、理由と記録した者を添えた記録を 1 度に書く。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:30:03+09:00"
---
# keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する

## 仕様

`mitodoke keep <item> --reason <文> [--by <actor>]` は、見直しの候補を更新せずそのままにする判断を、据え置きの記録に書く。
記録は、人も人以外も書ける。

### 記録する範囲

- `<item>` は下流の item の ID かファイルのパスで、1 つだけ取る。指す item は `mitodoke verify <item>` と同じに決める。ID が完全に一致する item を探し、無ければ `<item>` を実行したディレクトリからの相対パスか絶対パスとして読み、そのパスのファイルを持つ item を探す。どちらでも見つからなければ、何も書かずに exit code 2 で終わる。`verify` の決め方は [verify は端末での人の入力があるときだけ人の確認を記録する](human-verification-recording.md) が定める
- `<item>` の見直しの候補の上流のうち、当たる記録の無いもののすべてに、記録を 1 度に書く
- 見直しの候補が無い item と、候補の上流のすべてに当たる記録がある item では、入力の誤りとして exit code 2 で終わり、何も書かない
- `refines` の辺の再確認待ちには、記録を書かない
- ファイルを書くだけで、git のコミットはしない

### 理由

- 理由の文は必須で、`--reason` で受け取る
- `--reason` が無いとき、空白だけのとき、改行とタブのほかの制御文字を含むときは、引数の誤りとして exit code 2 で終わり、何も書かない

### 記録した者

記録した者は、次の順に取る。

1. 引数 `--by` の値
2. 環境変数 `MITODOKE_KEEP_BY` の値
3. どちらも無いときは、端末からの実行に限り、設定に定義したコマンドの出力から作った `human:<id>`

- 出どころは、値が空かどうかではなく、指定があるかで選ぶ。選んだ出どころの値が空なら、引数の誤りとして拒み、次の出どころへは移らない
- `--by` か環境変数で渡された値が `human:` で始まるときは、引数の誤りにする
- 記録した者の値が、制御文字・二重引用符・バックスラッシュを含むときは、どの出どころの値でも拒む
- どちらも無く、端末からの実行でないときは、記録を拒む
- どちらも無く、人の識別子を取るコマンドが設定に無いときは、端末からの実行でも記録を拒む
- 端末からの実行は、標準入力と標準出力の両方が端末である実行を指す
- 拒んだときは、exit code 2 で終わり、何も書かない

設定に定義したコマンドと、その出力を拒む規則は
[人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](human-id-command.md) が定める。

### いまある記録の扱い

- `<item>` の記録のうち、まだ当たっているものは、変えずに残す
- `<item>` の記録のうち、当たらなくなったものは、同じ上流に新しい記録を書くなら置き換え、書かないなら落とす
- ほかの item の記録は、当たらないものも変えずに残す
- まだ当たっている記録の理由を直したいときは、その記録の表だけを記録のファイルから消してから、`keep` を実行する
- 一時ファイルに書いてから、記録のファイルを置き換える。ファイルにあったコメントは残さない

### 止まる条件

次のどれかがあるときは、`fresh` と同じく、入力の誤りとして exit code 2 で終わり、何も書かない。`<item>` と関わりの無い item に
あるときも同じにする。

- 読み飛ばしたファイル
- 構造の契約の「`sara check`」の項目の違反
- 有効な item の判定に使う時刻を読めないこと。`generated` が無いときと、`verified` がリストでないときを含む

据え置きの記録のファイルが決まった形でないときも、入力の誤りとして終わる。ファイルの置き場所と形、記録が候補に当たる条件は
[据え置きの記録は、1 つの TOML のファイルに、下流と上流の組ごとに 1 つずつ持つ](keep-record-file-format.md) が、見直しの候補の判定は
[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](review-candidates-listed-by-fresh.md)
が、結果の形は
[サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](json-outturn-envelope.md) が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](../adr/keep-records-unrecorded-candidates-of-one-item-at-once.md)
- [据え置きの記録は、理由の文を必須で持つ](../adr/keep-requires-reason.md)
- [据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む](../adr/keep-actor-from-option-env-then-terminal-rejecting-human-prefix.md)
- [端末からの実行は stdin と stdout の両方が端末であることで判定する](../adr/terminal-run-judged-by-stdin-and-stdout.md)
- [keep は、渡された item の記録のうち、まだ当たっているものを残し、当たらないものを落として、上流ごとに 1 つだけにする](../adr/keep-preserves-matching-records-and-drops-unmatched-ones.md)
- [keep は、fresh と同じ読み込みの前提が成り立たないとき、何も書かずに終える](../adr/keep-stops-on-same-graph-premises-as-fresh.md)
- [verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する](../adr/verify-item-argument-resolved-by-id-then-path.md)
