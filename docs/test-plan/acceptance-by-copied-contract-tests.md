---
id: "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
type: test_plan
name: "CLI の受け入れは、写した契約テストで確かめる"
description: "mitodoke の CLI の受け入れは、写した契約テストで、写した fixture と同じ期待で確かめ、引き継ぐ範囲は期待の種類ごとの表に従い、要件と食い違う期待は件ごとに挙げて読み替える。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T07:57:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:08:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:46:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:00:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T16:12:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:25+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:27+09:00"
---
# CLI の受け入れは、写した契約テストで確かめる

## 仕様

mitodoke の CLI の受け入れテストには、写した契約テストを使う。CLI のサブコマンドを、写した
fixture と同じ期待で確かめる。

ただし、写した期待のうち要件と食い違う次の期待は、読み替えて確かめる。そのまま引き継ぐと、要件か ADR が
決めている挙動と食い違うからである。

- `--base` が無い実行で更新漏れのキーを持たない期待は、検査しなかったことの記録のキーを持つ期待に読み替える。
  記録のキーは、[結果エンベロープを outturn のモジュールで組み立てる](../design/result-envelope-assembly.md) が
  決める `result.info` の `generated_update_check_skipped` である
- 同じ slug の 2 回目の起票の exit code 1 は、exit code 2 に読み替える。既存のファイルを上書きしない期待は
  そのまま確かめる
- test_case の置き場所 `docs/test/new-area`・`docs/test/section` は、fixture の設定の区分の一覧にある区分の
  置き場所として読む
- 拒否の fixture の置き場所（`docs/no-desc` ほか）は、fixture の設定の requirement の置き場所として読む
- `section` の値は、fixture の設定から導かれる値として読む。risk の `section` は fixture の区分の一覧の値にする
- 環境変数 `SARA_NEW_GENERATED_BY` は `MITODOKE_GENERATED_BY` として読む。設定と解除の両方と、診断が名指す名前に
  当てる
- `sara check` が起票した item を受け付けることは、`mitodoke check` がその item に、frontmatter の形、OKF の
  キーの形と値、OKF に重ねる制約の違反を出さないこととして読む
- `--status 採用` は `--status stable` として読む。exit code 0 の期待は変えない
- どの節にも該当が無く、到達率だけが 1 未満の `gap` の実行は exit code 0 で終わる期待に読み替え、到達率は
  `result.info` の値として確かめる
- follows を 1 本も持たない test_case は `gap` の該当にせず、その test_case だけが欠けたグラフでは exit code 0 で
  終わる期待に読み替える。follows の欠けは `check` の構造の契約の受け入れテストで確かめる
- 対象外の品質特性を TSV で宣言する期待は fixture の設定ファイルの宣言に、ヘッダだけの TSV は空の宣言に、TSV が
  無いことは宣言の無い設定に読み替える
- 設定ファイルの無いサブディレクトリから `--config` を省いて `gap`・`fresh` を実行する期待は、上のディレクトリを
  探さず exit code 2 で終わる期待に読み替える
- `gap` の節の配列の期待は、`result.info` のキーでなく、節ごとに別の契約名の `kind` を持つ、`status` が
  `failed` の item で確かめる。`key` は文書の ID、`label` は文書の `name` で、品質特性の節ではどちらも特性の
  値である。`exempt`・`exempt_quality`・`human_judgement`・`reach` は `result.info` の下で確かめる。`kind` の
  名前の値は、`gap` を実装する子の epic が決める
- `fresh` の節の配列の期待も、`result.info` のキーでなく、節ごとに別の契約名の `kind` を持つ、`status` が `failed` の item で
  確かめる。`key` は文書の ID、`label` は文書の `name` である。`stale` の要素の `upstreams` の期待は、その item の
  `info.upstreams` で確かめる
- `- ステータス:` の行だけを変えた item を挙げない期待は、fixture の設定の除く行の一覧に `- ステータス:` を
  書いたうえで確かめる
- 固定した現在時刻に依る期限切れの期待は、fixture の `stale_after` を実際の現在時刻から十分離して確かめる
- `index` の契約テストが標準エラーの日本語の文言を探す期待は、文言を確かめない期待に読み替える。exit code、
  `index.md` を書かないこと、見出しの無い `section` の値を診断が名指すことは確かめる
- 区分の `index.md` の 2 つの見出し、末尾の節の見出し、テストの置き場所の `index.md` の題の日本語の期待は、
  英語の固定の文言（`Test conditions`・`Test cases`・`Inactive items`・`Test conditions and test cases`）に
  読み替える
- 端末の判定を `SARA_VERIFY_TTY=1` で外して流す期待は、環境変数を使わずに疑似端末で流す。端末でない実行で
  exit code 2 になる期待は、疑似端末を使わない実行で確かめる
- `sara-verify` を引数なしで起動する期待は、`mitodoke verify -i` を起動する期待に読み替える
- `fzf` のスタブに渡る候補と選択の期待は、標準出力に番号を付けて並ぶ候補と、番号の行入力で確かめる。`fzf` の表示の
  オプションの期待と、エディタの文面の 1 行目から item のパスを取る作りは引き継がない
- 環境変数 `SARA_VERIFY_HUMAN_ID`・`SARA_VERIFY_LEAF`・`EDITOR` で差し替える識別子・ビューア・エディタは、fixture の
  設定の `human_id_command`・`viewer_command`・`editor_command` として読む
- ビューアの実行中に親が SIGINT を受けて exit code 130 で終わる期待は、入力待ちに SIGINT を送る形に読み替える。
  ビューアが 0 で終わったときは、実行中に SIGINT を受けていても対話を続けることを確かめる。`fzf` での Ctrl-C の期待も、
  入力待ちの Ctrl-C で確かめる
- `--all` の期待は引き継がない。確認済みの印は、下に確認の対象が残る確認済みの item で確かめる。`verified` が
  最後のキーでも要素を足す期待は、`--all` でなく `mitodoke verify <item>` で確かめる
- 選んだ枝を幅優先で並べる期待は、根からの最も長い経路の長さで決まる層の順に読み替える
- 確認済みの印、選択肢、確認の問いの見出しの日本語の文言の期待は、文言を確かめない期待に読み替える。印の有無と、
  問いの中身と順は確かめる
- テスト資産の一覧か test_case の片方だけが 0 件のときに、診断だけを出して exit code 1 で打ち切る期待は、
  test_case とテスト資産の 1:1 の違反を `failed` の item で出して exit code 1 で終わる期待に読み替える
- 除外の一覧に外す理由の無い行があるときに exit code 1 で終わる期待は、不正な設定として exit code 2 で拒む期待に
  読み替える

引き継ぐ期待の種類は、[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](test-levels-and-scope.md) の
表に従う。そのうち次の 3 つは、次のように確かめる。text 出力の見出しと行の形式だけを確かめる期待は引き継がない。

- JSON のキー。報告の節の該当は `results[]` の item で、情報の節と到達率は outturn のエンベロープの
  `result.info` の下で確かめる
- exit code。意味はすべてのサブコマンドに共通の exit code の規則に従う（0 は該当なしか書き込みの成功か使い方の
  表示、1 は該当あり、2 は入力や環境の誤り。人の割り込みによる中断は別の exit code）。exit code 1 になる該当は、
  `status` が `failed` の item として確かめる
- 起票で出す `id:` と `file:` の 2 行

写した契約テストのうち、偽の sara に差し替えて確かめる節（JSON の形の異常で exit code 2 になる
こと、`sara new` の exit code 3 がそのまま返ること）は外す。

単体の報告のサブコマンドが該当ありで exit code 1 を返すことと、`check` が強さの設定に従って
失敗か報告かを決めることは別に扱い、受け入れテストは前者を確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](../adr/copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md)
- [要件と食い違う写した期待はテスト計画に件ごとに挙げて読み替え、script と契約テストは直すと決めたときだけ直す](../adr/conflicting-expectations-reinterpreted-with-scripts-changed-only-by-decision.md)
- [受け入れテストは、単体の報告のサブコマンドの exit code 1 を確かめ、check の強さの設定とは別に扱う](../adr/acceptance-tests-check-standalone-report-exit-apart-from-check-strength.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
- [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](../adr/verify-has-no-all-option-and-never-targets-confirmed-items.md)
- [verify は、入力待ちの割り込みと、ビューアかエディタが割り込みで終わったことと、item を渡した実行のコミットが割り込みで済まなかったことを中断とし、割り込みを表す exit code で終える](../adr/interrupt-at-prompt-or-in-viewer-or-editor-exits-as-interrupted.md)
