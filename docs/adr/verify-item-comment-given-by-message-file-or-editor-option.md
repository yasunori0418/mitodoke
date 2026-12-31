---
id: "ADR-8bf88bd6-6fc4-4569-9152-a5a133932d50"
type: adr
name: "verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい"
description: "mitodoke verify に item を渡した実行のコメントは任意で、-m の文、-f のファイル、-e のエディタのどれか 1 つで受ける。併用と繰り返しは引数の誤りにし、-e は --json と併用できる。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
references:
  - "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
  - "ADR-dd2c1fb4-e5b0-4366-bfda-9259207c601d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:40:18+09:00"
---
# verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md), [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](viewer-and-editor-commands-as-single-mapping-keys.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。`-f` のファイルを読む時点と、`-` で始まる `-m` の値の扱いは、計画の実行中の裁定（2027-01-01）で確定

## 背景

[verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md)
は、入力待ちを持たない。人の確認のコメントはコミットの本文になる。入力待ちの無い実行で、コメントをどう受けるか、
コメントを必須にするかを決める必要があった。

## 決定

`mitodoke verify <item>` のコメントは任意にし、次のオプションのどれか 1 つで受ける。どれも無ければ、本文の無い
コミットにする。

| オプション | コメント |
|---|---|
| `-m <文>`、`--message <文>` | 引数の文 |
| `-f <パス>`、`--file <パス>` | ファイルの中身。標準入力を表す `-` は受け付けない |
| `-e`、`--editor` | `editor_command` のエディタで書いた文 |

- `-m`・`-f`・`-e` のうち 2 つ以上の併用、同じオプションを 2 回書くこと、`-i` との併用は、引数の誤りとして exit code 2 で終わる
- `-m` と `-f` のコメントからは、前後の空行だけを除く。`#` で始まる行は除かない。空の `-m` と空のファイルは、本文の無いコミットになる
- `-m` の値が `-` で始まるとき（`-m "-x"`）は、引数の誤りとして exit code 2 で終わる。`--message=-x` の形で渡せるかは、この ADR では決めない
- `-f` のファイルは、確認の問いを stderr に出す前に読む。読めなければ、問いを出さずに exit code 2 で拒む
- `-e` のエディタの初期の文面は、`#` で始まる行に item のパスを、`solution` と `use_case` ならさらに確認の問いを載せる。対話のエディタと同じ文面にする。コメントは、`#` で始まる行と前後の空行を除いたものとする
- `-e` を渡して `editor_command` が設定に無ければ、exit code 2 で拒む
- エディタが失敗したときは、何も書かずに exit code 2 で終わる。エディタが 130 か SIGINT で終わったときは、何も書かずに exit code 130 で終わる。エディタの実行中の SIGINT で、`mitodoke` は終わらない
- `-e` と `--json` は併用できる。エディタが終わり、記録とコミットを済ませたあとに、エンベロープを stdout に出す

## 根拠

- オプションの名前と役割を `git commit` に倣えば、コミットの本文を渡す手段として人が推測できる
- `-m` と `-f` の文は人が書き上げたものなので、`#` で始まる行も本文として残す。`-e` の文面には `mitodoke` が載せた
  `#` の行があるので、除く
- `-e` は人がエディタを名指しで求めた実行なので、設定が無いまま空のコメントで記録しない
- エンベロープは、処理の実行内容と結果を最後に stdout に出すものである。その手前にエディタが端末に出すものは処理の
  途中の内容で、outturn の範囲の外にあるので、`-e` と `--json` は食い違わない

## 棄却した代替案

### コメントを必須にし、`--allow-empty-message` で外す

コメントを任意にすると決めたので採らなかった。

### `git commit` と同じく、`-m` の繰り返しを段落としてつなぐ

段落は、1 つの `-m` の中に改行で書ける。

### `-e` と `--json` の併用を引数の誤りにする

エディタの画面は処理の途中の内容で、エンベロープの範囲の外にある。拒む理由が無い。
