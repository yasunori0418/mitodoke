---
id: "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
type: requirement
name: "verify は端末での人の入力があるときだけ人の確認を記録する"
description: "mitodoke verify は、端末で人が確認を入力したときだけ human:<id> と現在時刻を記録し、端末からの実行でないときは拒む。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:57:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:17+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:53+09:00"
---
# verify は端末での人の入力があるときだけ人の確認を記録する

## 仕様

- `mitodoke verify` は、端末で人が確認を入力したときだけ、actor が `human:<id>` で時刻を持つ人の確認を item の `verified` に書く
- 人の確認の入力とみなすのは、`mitodoke verify <item>` では端末で実行したことそのもの、`mitodoke verify -i` では表示した item に記録すると選んだことである
- 端末からの実行でないときは、記録を書くことを拒む
- 端末からの実行は、標準入力と標準出力の両方が端末である実行を指す。`mitodoke new` と同じ判定を使う。判定を外す環境変数は持たない

### `verified` の書き方

- `by` が今回書く `human:<id>` と完全に一致する要素があれば、その `at` の値だけを書き換える。要素の位置と、その要素のほかのキーは変えない。一致する要素が 2 つ以上あれば、最後の 1 つだけを書き換え、ほかは消さずに残す
- 一致する要素が無ければ、リストの末尾に要素を 1 つ足す。`verified` が無いとき、null のとき、空のリストのときは、ブロックの形のリストを書く
- 別の人の要素、`human:` でない `by` の要素、`generated`、ほかのキーは変えない
- `at` には、対話では item に記録すると選んだ時点の時刻を、`mitodoke verify <item>` では記録の時点の時刻を書く。どちらも、エディタを開くときは、開く前に取った時刻を書く
- 時刻は、実行した環境のローカルの UTC オフセットを付けた秒までの形（例 `2026-11-23T13:45:23+09:00`）で書く。`mitodoke new` が `generated.at` に書く形と同じにする
- 記録を書く直前に、対象のファイルの中身が、拒む条件を確かめたときと変わっていれば、書かずに失敗とし、exit code 2 で終わる。対話では、ほかの失敗と同じく、そこまでの記録をコミットする

### 拒む条件

次のどれかに当たれば、`verify -i` でも `verify <item>` でも、item を表示する前に、何も書かずに exit code 2 で終わる。

- 確認の対象のどれか 1 本の `verified` が、要素のあるインラインの形か、リストでない値か、ブロックのリストの中にインラインで書いた要素（`- {by: …, at: …}`）を持つ
- 有効な item のどれかが、`generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めないか、`generated` を持たないか、`verified` がリストでない。確認の対象でない item でも終わり、当たる item をすべて `errors[]` に並べる。`status` が `deprecated` の item では止めない

### item を渡した実行

`mitodoke verify <item>` は、ビューアも入力待ちも持たず、次の順に 1 本を記録する。

1. 端末からの実行であることを確かめ、人の識別子を取る
2. `<item>` が指す item を決める。ID が完全に一致する item を探し、無ければ `<item>` を実行したディレクトリからの相対パスか絶対パスとして読み、そのパスのファイルを持つ item を探す。どちらでも見つからなければ exit code 2 で終わる
3. 拒む条件を確かめる。上の 2 つのほか、`<item>` の `status` が `deprecated` であるとき、そのファイルに未コミットの変更があるとき、git リポジトリでないとき、git を起動できないときに、何も書かずに exit code 2 で終わる
4. `solution` と `use_case` なら、確認の問いを標準エラーに出す。`-f` のファイルは問いを出す前に読み、読めなければ、問いを出さず、何も書かずに exit code 2 で終わる
5. `verified` に記録し、記録したファイルを 1 つのコミットにする
6. 結果（text か、`--json` のエンベロープ）を標準出力に出す

- 確認済みの item も記録できる。同じ人が同じ item を同じ秒のうちに記録し直したときも、特別に扱わない。コミットする変更が無いのでコミットの失敗になり、空のコミットは作らない
- 未コミットの変更の数え方、git を使えないときの誤りのコード、コミットに入れるファイル、コミットを作るブランチ、hook と署名の扱い、件名の形、コミットのあとに未コミットの変更を残さないことは、対話と同じにする
- コミットの git が exit code 130 か SIGINT で終わったときは、対象のファイルに未コミットの変更があるかを git でもう一度調べる。無ければコミットは済んでいるので、成功として結果を出し、exit code 0 で終わる。あれば、書いたファイルを元の内容に戻して exit code 130 で終わる
- コミットがほかの理由で失敗したときと、調べ直しの git が失敗したときは、書いたファイルを元の内容に戻して exit code 2 で終わる
- 元の内容に戻す書き込みが失敗したときは、戻せなかったファイルのパスを診断に出して exit code 2 で終わる。中断で戻すときも 2 にする

コメントは任意で、次のオプションのどれか 1 つで受ける。コメントが空か、どれも無ければ、コミットの本文を書かない。

| オプション | コメント |
|---|---|
| `-m <文>`、`--message <文>` | 引数の文 |
| `-f <パス>`、`--file <パス>` | ファイルの中身。標準入力を表す `-` は受け付けない |
| `-e`、`--editor` | `editor_command` のエディタで書いた文 |

- `-m`・`-f`・`-e` のうち 2 つ以上の併用、同じオプションを 2 回書くこと、`-i` との併用は、引数の誤りとして exit code 2 で終わる
- `-m` と `-f` のコメントからは、前後の空行だけを除き、`#` で始まる行は除かない
- `-e` のエディタの初期の文面と、コメントから除く行は、対話のエディタと同じにする
- `-e` を渡して `editor_command` が設定に無ければ、exit code 2 で拒む。`-e` を渡さない実行では、`viewer_command` と `editor_command` が無くても警告を出さない
- エディタが失敗したときは、何も書かずに exit code 2 で終わる。エディタが割り込みで終わったときは、何も書かずに exit code 130 で終わる
- `-e` と `--json` は併用できる。エンベロープは、エディタが終わり、記録とコミットを済ませたあとに標準出力へ出す

対話のコミットと、対話のビューアとエディタは
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](interactive-verification-walk.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](../adr/verify-records-human-verification-only-in-terminal-runs.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [端末からの実行は stdin と stdout の両方が端末であることで判定する](../adr/terminal-run-judged-by-stdin-and-stdout.md)
- [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](../adr/verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [generated.at は本文を意味のある形で変えたときだけ動かす](../adr/generated-at-moves-only-when-body-changes.md)
- [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](../adr/verify-with-item-records-without-dialogue.md)
- [verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する](../adr/verify-item-argument-resolved-by-id-then-path.md)
- [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](../adr/verify-item-comment-given-by-message-file-or-editor-option.md)
- [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](../adr/verify-stops-when-judgement-timestamps-unreadable.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
- [verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](../adr/missing-viewer-prints-item-and-missing-editor-records-empty-comment.md)
- [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](../adr/interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
