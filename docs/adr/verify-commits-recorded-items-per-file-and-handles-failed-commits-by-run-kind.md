---
id: "ADR-d263b399-a3e6-4239-8bcd-b524b5e28a7a"
type: adr
name: "verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す"
description: "verify は、記録した item を記録の順にファイルごとに 1 つのコミットにし、人のコメントを本文にする。対象のファイルに未コミットの変更があれば表示の前に拒む。コミットに失敗したファイルは、対話では記録を作業ツリーに残し、item を渡した実行では元の内容に戻す。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
supersedes:
  - "ADR-b44e879d-082c-4ce5-8a53-42edd187da40"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
  - "ADR-8bf88bd6-6fc4-4569-9152-a5a133932d50"
  - "ADR-6d99f450-193c-48db-a6c6-3373f96b3f58"
  - "ADR-85c27fec-1083-493d-b8f2-c85e44068edc"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:34:29+09:00"
---
# verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md), [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md), [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md), [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことを中断とし、割り込みを表す exit code で終える](interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。記録した item をファイルごとにコミットし人のコメントを本文にする ADR を書き直した。対話のコミットの一部が失敗したときの続け方と、割り込みのあとの失敗の exit code は、計画の実行中の裁定（2027-01-01）で確定

## 背景

`verify` には、対話で何本もの item を記録する実行
（[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)）と、
1 本を記録する実行
（[verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md)）がある。
どちらも人のコメントを受けるが、`verified` の要素にコメントを書く場所は無い。記録をコミットするか、何を未コミットの
変更に数えるか、コミットに失敗したときに記録をどうするかを決める必要があった。

## 決定

`verify` は、記録した item を自動でコミットする。

- 記録の順に、ファイルごとに 1 つのコミットにし、そのファイルだけをコミットに入れる。対話では、対話を終えるときにまとめてコミットする。中断と失敗で終えるときも、そこまでに記録した item をコミットする
- 件名は `docs(<型>): <ファイル名から .md を除いたもの>` にし、本文はその item に人が入力したコメントにする。コメントが空なら本文を書かない
- エディタで書いたコメントは、文面から `#` で始まる行と、前後の空行を除いたものとする。`mitodoke verify <item>` のコメントの受け方は [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md) が決める
- コミットは現在のブランチに作る。ブランチの作成と push はしない。hook と署名は利用者の設定のままにし、`--no-verify` は渡さない
- コミットのあとに、記録で変えたファイルの未コミットの変更を残さない

item を表示する前に、次のどちらかに当たれば、何も書かずに exit code 2 で終わる。

- 確認の対象のファイルに未コミットの変更がある。追跡していないファイルと、ignore されたファイルも、未コミットの変更に数える。対象でないファイルの変更では拒まない
- git リポジトリでないか、git を起動できない。誤りのコードは `E_IO` にする

コミットに失敗したときは、どちらの実行も exit code 2 で終わる。対話を割り込みで中断したあとのコミットの失敗も、130 でなく 2 にする。
ファイルの扱いは、実行の種類ごとに次のとおりとする。

| 実行 | コミットに失敗したファイル |
|---|---|
| `mitodoke verify -i` | 記録を作業ツリーに残す |
| `mitodoke verify <item>` | 元の内容に戻す |

対話では、1 本のコミットが失敗しても、残りのファイルのコミットを試みる。失敗したファイルは、すべて診断に並べる。

## 根拠

- コミットしなければ、入力したコメントの行き先が無くなる
- 件名の形を決めておけば、記録を履歴から探す手がかりになり、受け入れテストも件名を確かめられる。ただし Conventional Commits の形に固定され、適用先の流儀と合わないことがありうる
- 未コミットの変更があるまま記録すると、記録と別の変更が同じコミットに入る。表示の前に拒めば、人が確認を始める前に止められる
- 対話では、戻すと何本もの確認の手間を捨てることになる。`verify <item>` は 1 本だけなので捨てる手間が無く、元に戻せば「exit code 2 ではファイルを書かずに終わる」の例外（[verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)）を増やさない
- 残りのコミットを続ければ、1 本の失敗で、ほかの確認の記録が未コミットのまま残らない
- 割り込みのあとでも 2 にすれば、未コミットの記録が残って人の対処が要ることを、呼び出す側が知れる

## 棄却した代替案

### 対話で、最初に失敗したコミットで止める

実装は簡単だが、人が手でコミットする記録が増える。

### 割り込みで中断したあとのコミットの失敗を、130 にする

コミットに失敗したことが、stderr の診断を読まないと分からない。

### `verify <item>` でも、対話と同じく記録を作業ツリーに残す

次の実行が未コミットの変更で拒まれ、人が手で戻すことになる。

### 自動でコミットするが、件名の形は定めない

外から見える件名が実装しだいになり、受け入れテストが件名を確かめられなくなる。

### コミットしない

コメントの行き先が無くなり、人が記録のたびに自分でコミットする手間が残る。

### 件名の形を設定で変えられるようにする

写した契約テストに無い挙動で、この決定では加えない。
