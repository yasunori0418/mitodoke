---
id: "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
type: requirement
name: "サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする"
description: "mitodoke の CLI は、初期化・起票・報告・生成・確認の記録・出力・検査を、機能ごとに分けた 11 個のサブコマンドで提供する。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T12:54:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-24T23:46:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:26:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:48:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:54:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:13+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:50+09:00"
---
# サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする

## 仕様

`mitodoke` の CLI は、機能ごとに分けた次の 11 個のサブコマンドを持つ。

| サブコマンド | 機能 |
|---|---|
| `mitodoke init` | 初期の設定ファイルの生成 |
| `mitodoke new` | item の起票 |
| `mitodoke gap` | つながりの欠けの報告と、人が最終的に判断するテスト条件の一覧 |
| `mitodoke fresh` | 再確認待ち・`generated` の更新漏れ（基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない item）・人の確認が要るのに無い item・`stale_after` の期限切れと間隔の超過の報告と、見直しの候補の列挙 |
| `mitodoke index` | index.md の生成 |
| `mitodoke matrix` | テスト資産とテストケース・テスト条件・リスクの対応表の生成 |
| `mitodoke model` | 設定からの model.yaml の生成 |
| `mitodoke verify` | 人の確認の記録。`<item>` を渡すと 1 本を記録し、`-i` を渡すと対話で選んだ枝をたどる |
| `mitodoke keep` | 見直しの候補を更新せずそのままにする判断の、据え置きの記録 |
| `mitodoke export` | item の一覧の JSON の出力 |
| `mitodoke check` | 検査 |

- すべてのサブコマンドは `--json` を持つ。出力の形は [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](json-outturn-envelope.md) が定める
- `index` と `model` は、生成した結果とコミットされたファイルに差分が無いことを確かめる `--check` を持つ。差分があれば exit code 1 で終わる。比べる相手のコミットしたファイルが無いときも差分とし、そのファイルを `failed` の item にして `changes[]` に `add` の変更を並べ、exit code 1 で終わる
- `index --check` は、生成の対象に無いのに残っている index.md も差分とし、そのファイルを `failed` の item にして exit code 1 で終わる。見る範囲は、型ごとの置き場所のディレクトリとテストの置き場所の、どちらも下のすべての深さとする。残った index.md は `changes[]` に並べず、`--check` の無い実行でも消さない
- `check` は、構造の契約・つながりの欠け・見直しの義務の検査をまとめて実行し、指摘ごとに失敗にするか報告にするかを設定の強さで決める
- 既定の text 出力の見出しと、診断の文は、英語にする。item の `name` と `description` は、書かれた言語のまま出す。言語を切り替える仕組みは持たない

`verify` の実行は、次の引数の形で決まる。`--all` は持たず、渡されたら未知のオプションとして拒む。

| 実行 | 扱い |
|---|---|
| `mitodoke verify -i`（`--interactive`） | 対話を始める。`--json` とは併用できない |
| `mitodoke verify <item>` | 1 本を記録する。対話を持たない |
| `mitodoke verify`（どちらも無い） | 引数の誤りで exit code 2 |
| `mitodoke verify -i <item>` | 引数の誤りで exit code 2 |
| `mitodoke verify -i --json` | 引数の誤りで exit code 2 |

対話の動きは [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](interactive-verification-walk.md)、
`<item>` を渡した実行の動きとコメントのオプションは
[verify は端末での人の入力があるときだけ人の確認を記録する](human-verification-recording.md) が定める。

`keep` の引数と動きは
[keep は、見直しの候補を更新せずそのままにする判断を、理由を添えて記録する](keep-records-review-candidates-with-reason.md)
が定める。

基準のリビジョンは、`check` と `fresh` の `--base <リビジョン>` で渡す。2 回書いた `--base` は、引数の誤りとして拒む。
generated の更新漏れは、基準のリビジョンと `HEAD` の merge-base のコミットと、作業ツリーを比べる。基準の
リビジョンを解決できないときと、merge-base が無いときは、exit code 2 で終わる。
generated の更新漏れの本文は、frontmatter の外の行とする。frontmatter のキーの変更は、`name`・`description`・
`status`・relation・OKF のキーを含め、本文の変更に数えない。`test_condition` では、対の JSON も本文に含める。対の JSON の中身の変化と、対の JSON
の追加と削除は、Markdown が変わっていなくても本文の変更に数える。対の JSON はキーの順と空白の差を数えずに
配列の順の差を数えて比べる。base と比べる対の JSON（base に旧パスがあり `deprecated` でない `test_condition` の対の JSON のうち、git の差分に出て、基準の側と作業ツリーの側の中身がバイト列として違うもの、
改名した `test_condition` のもの、base に無く作業ツリーにあるもの）のうち、作業ツリーの側を JSON として読めないときは、`check` は構造の契約の違反としてだけ報告して、その
`test_condition` を更新漏れの判定から外し、`fresh` は exit code 2 で終わる。基準の側の、比べるのに要る対の JSON、item の
frontmatter、`generated.at` を読めないときと、旧パスを探す ID が基準の側で 2 つのファイルにあるときは、`check` も `fresh` も exit code 2 で
終わる。両方の側を読めないときは、基準の側の誤りを優先する。git が追跡していない対の JSON も、作業ツリーにあれば数える。改名した `test_condition` の対の JSON は旧パスの対の JSON と比べる。基準の
リビジョンを渡さない実行では、generated の更新漏れの検査をしない。`check` と
`fresh` は、検査しなかったことを結果に記録する。frontmatter の外の行の比較では、`# ` で始まる H1 の行と、
空白だけの差を常に除く。コードフェンスの中の行は、`# ` で始まっていても H1 の行とみなさず、比較から除かない。そのほかに除く行は、設定に書いた行の先頭の文字列の一覧のどれかで始まる行と
する。一覧の既定は空にする。文字列は、行頭の空白を除かない行の先頭と比べ、コードフェンスの中の行にも当てる。長さ 0 の
文字列と、同じ文字列の重なりは、不正な設定として拒む。空白だけの文字列は受け付ける。

新しく足した item と削除した item は、generated の更新漏れの対象にしない。改名した item は旧パスの内容と比べる。
base に同じパスが無い item は、同じ ID を持つ base のファイルを旧パスとし、同じ ID を持つファイルが base に
無ければ新しく足した item とする。Markdown と対の JSON を一緒に改名して中身が同じなら、本文が変わったと
みなさない。

## 出典

根拠の決定は次の ADR が持つ。

- [サブコマンドを init・new・gap・fresh・index・matrix・model・verify・keep・export・check に分ける](../adr/subcommands-split-eleven-ways-adding-keep.md)
- [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](../adr/keep-records-unrecorded-candidates-of-one-item-at-once.md)
- [据え置きの記録は、理由の文を必須で持つ](../adr/keep-requires-reason.md)
- [据え置きの記録をした者は --by、環境変数、端末からの実行に限る人の識別子の順に取り、渡された human: の値を拒む](../adr/keep-actor-from-option-env-then-terminal-rejecting-human-prefix.md)
- [据え置きの記録を読めないとき、fresh と keep は入力の誤りで終える](../adr/malformed-keep-record-stops-fresh-and-keep.md)
- [text 出力の見出しと診断の文を英語に固定する](../adr/text-output-and-diagnostics-in-english.md)
- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする](../adr/base-revision-option-taken-by-check-and-fresh.md)
- [更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む](../adr/generated-update-excluded-prefixes-key-lists-line-prefixes.md)
- [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
- [更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける](../adr/renamed-item-found-by-same-id.md)
- [基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える](../adr/unresolvable-base-revision-exits-as-input-error.md)
- [index と model の --check は、比べるコミットしたファイルが無いことも差分として exit 1 で終える](../adr/missing-committed-file-counted-as-check-diff.md)
- [index の検査の実行は、生成の対象に無いのに残っている index.md も差分にする](../adr/index-check-reports-leftover-index-files.md)
- [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](../adr/index-check-reports-leftover-file-as-outdated-file.md)
- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
- [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](../adr/verify-has-no-all-option-and-never-targets-confirmed-items.md)
