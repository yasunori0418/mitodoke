---
id: "ADR-ad38c186-5707-41a2-a2d6-3605ae591b1e"
type: adr
name: "results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする"
description: "エンベロープの results[] の要素は 1 つにし、--json の実行が exit code 2 で終わるときと、人の割り込みによる中断で exit code 130 で終わるときは、誤りをトップレベルの errors[] に置いて results[] を空にする。中断のコードは E_MITODOKE_INTERRUPTED にする。item を渡した verify が記録を書く前に SIGINT で終わるときは、中断に数えず、エンベロープを出さない。"
section: json-output
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
supersedes:
  - "ADR-52347fae-c297-43a7-86e2-ff6a2c8b52e2"
references:
  - "ADR-b13e4beb-303c-4428-9d5c-c0cb165c3039"
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
  - "ADR-ce25a7ea-1aa5-436b-891f-ac08fcf097d0"
  - "ADR-8bf88bd6-6fc4-4569-9152-a5a133932d50"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:51:07+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:06+09:00"
---
# results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする

- ステータス: stable
- 日付: 2026-12-31
- 関連: [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), [エンベロープの subject.name は固定の文字列 documents にする](envelope-subject-name-fixed-to-documents.md), [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。コミットの git が 130 か SIGINT で終わったときの形と、記録を書く前の SIGINT ではエンベロープを出さないことは、計画の実行中の裁定（2027-01-01）で確定。results[] を 1 つの要素にし exit 2 の誤りで空にする ADR を書き直した

## 背景

mitodoke は、1 回の実行で 1 つのドキュメントグラフだけを扱う。outturn の仕様は次の 3 つを定めている。

- stdout には単一のエンベロープだけを出さなければならない（1 節。MUST）
- 主体の列挙や解決の前に起きた全体の誤りは、トップレベルの `errors[]` に置く。解決した主体に紐づく誤りを
  そこに置いてはならない（2 節）
- `results[]` の要素は 0 個以上である（2 節）

`mitodoke verify <item> -e --json` では、人がエディタを割り込みで終わらせると、何も書かずに exit code 130 で終わる
（[verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](verify-item-comment-given-by-message-file-or-editor-option.md)）。
`mitodoke verify <item> --json` では、コミットの git が 130 か SIGINT で終わり、書いたファイルを元の内容に戻して
exit code 130 で終わることもある。この 2 つを、この ADR では中断と呼ぶ。
`mitodoke verify <item>` は、記録を書く直前（`-e` があればエディタを開く直前）まで SIGINT を既定の動作のままにするので、
その前の SIGINT では、何も書かずにその場で終わる。
outturn の ADR 0017 は、中断でもエンベロープを出すことを勧め、中断専用の共通コードは加えず、ツール別のコードか既存の
共通コードを使うと決めている。exit code 2 と 130 のときのエンベロープの形を決める必要があった。

## 決定

エンベロープの `results[]` の要素は 1 つにする。次の 3 つは例外で、エンベロープを出し、`results[]` を空にして、誤りを
トップレベルの `errors[]` に置く。

| `--json` の実行の終わり方 | `errors[]` |
|---|---|
| 入力や環境の誤りで exit code 2 で終わる | 誤りを outturn の共通コードで置く |
| エディタが 130 か SIGINT で終わり、exit code 130 で終わる | `E_MITODOKE_INTERRUPTED` を 1 つ置く |
| `mitodoke verify <item>` のコミットの git が 130 か SIGINT で終わり、書いたファイルを元の内容に戻して exit code 130 で終わる | `E_MITODOKE_INTERRUPTED` を 1 つ置く |

`mitodoke verify <item>` が SIGINT を受け始める前に SIGINT で終わるときは、中断に数えず、`--json` でもエンベロープを出さない。
この終わり方の exit code は、この ADR では決めない。

読めなかった設定ファイルのパスは、トップレベルの `info` に記録しない。

## 根拠

- 1 回の実行で扱うグラフは 1 つなので、ほかの実行では `results[]` を分ける理由が無い
- exit code 2 の誤りは、主体を解決する前の誤りである。outturn の 2 節に従ってトップレベルの `errors[]` に置けば、1 節の
  MUST を守ったまま共通コードを置く場所ができる
- 中断は実行の全体を止めたことで、文書の誤りではない。何も書いていないか、書いたファイルを元の内容に戻しているので、
  `results[]` に並べる変更も無い。exit code 2 と同じ形にすれば、呼び手は 2 つを同じ読み方で扱い、コードで見分けられる
- コミットの git が 130 か SIGINT で終わり、ファイルを元の内容に戻せたときに exit code 130 で終わるのは、エディタが 130 か
  SIGINT で終わったときに何も書かずに 130 で終わる規則と揃い、子の終わり方の読み方が 1 つで済む。ファイルを戻すので作業ツリーに何も残らず、人が止めたことをそのまま伝えられる
- 記録を書く前の SIGINT は、OS の既定の動作で `mitodoke` のプロセスをその場で終わらせるので、エンベロープを出す処理が動かない。
  SIGINT を既定の動作のままにするのは、確認の問いを読んで記録しないと決めた人が、Ctrl-C で止められるようにするためである。書く前なので、何も残らない
- トップレベルの `info` に記録するのは、読んだ設定ファイルのパスである。読めなかったファイルのパスは当たらない

## 棄却した代替案

### exit code 2 ではエンベロープを出さない

outturn の 1 節の MUST に反する。共通コードを置く場所も無くなる。

### exit code 2 でも `results[]` を 1 つにして、誤りを主体の `errors[]` に置く

主体を解決する前の誤りを主体に紐づけることになり、outturn の 2 節の MUST NOT に当たる。

### コミットの git が 130 か SIGINT で終わり、ファイルを元の内容に戻せたときも、exit code 2 の誤りとして置く

人が止めたことが、呼び手に伝わらない。

### コミットの git は、SIGINT で終わったときだけを割り込みとして扱う

子の終わり方の読み方が 2 つになる。
