---
id: "DSG-e6af0d04-58c4-4c32-83d9-7b0d02fb0dab"
type: design
name: "受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する"
description: "テスト計画 4 本が定めた受け入れテストの実行の仕方をまとめ、受け入れテストを Rust の統合テストとして置いてビルドの check で流す仕組みと、まだ無い部分を加える範囲を決める"
section: product-scope
status: stable
satisfies:
  - "TP-cf0c38d2-8929-4a69-adef-8d2dc63115df"
  - "TP-2d0beccd-8660-4804-8637-4c4e83736efe"
  - "TP-cefb0111-5c50-4f89-8955-b63b3c5904c8"
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T10:08:17+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:07:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:45:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:00:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:18:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:40:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T16:12:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:10+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:47+09:00"
---
# 受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する

## 設計

受け入れテストを実行する仕組みは、次のテスト計画がすでに定めたことを満たす。この item は新しい設計の決定をせず、
定めたことを 1 か所にまとめる。

| テスト計画 | 仕組みが満たすこと |
|---|---|
| [mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../test-plan/test-levels-and-scope.md) | ビルドしたバイナリを fixture のリポジトリに対して実行する。fixture は自分の `mitodoke.yaml` を持ち、実物の `docs/model.yaml` を重ねない。`verify` と、`new` が設定のコマンドから人の識別子を取る場合は、疑似端末で流す。性能の test_case では、git と設定のコマンドを、呼ばれた回数を数えるテスト用のコマンドに差し替える |
| [CLI の受け入れは、写した契約テストで確かめる](../test-plan/acceptance-by-copied-contract-tests.md) | 写した契約テストの期待で、`result.info` の下の JSON のキー、exit code、起票で出す `id:` と `file:` の 2 行を確かめる。偽の sara に差し替える節は外す |
| [outturn への適合は受け入れテストで --json の出力のサンプルを schema に照らして確かめる](../test-plan/outturn-conformance-by-schema-check.md) | `--json` の出力のサンプルを、outturn の flake の `lib.mkSchemaCheck` で schema に照らす |
| [sara の挙動に依る検査は、mitodoke の結果を期待にして受け入れテストで確かめる](../test-plan/sara-dependent-inspections-checked-by-mitodoke-results.md) | sara の挙動を確かめた実験の入力を fixture にし、mitodoke の結果を期待にする |

## 詳細

### 置き場所と流し方

受け入れテストは Rust の統合テストとして `tests/` の直下に `.rs` のファイルで置き、補助は `tests/common/mod.rs`、
fixture は `tests/fixtures/<名前>/` に置く。ルートの flake はパッケージのビルドに `tests/` を入れ、ビルドの check の
`cargo test` が単体のテストと一緒に受け入れテストを流す。受け入れテストのための check は加えない。手元では
`dev/` の devShell の `cargo test` で同じテストが流れる。

### fixture と補助

| 補助 | すること |
|---|---|
| `fixture` | `tests/fixtures/<名前>/` を一時ディレクトリに写して返す。テストは写しを作業ディレクトリにし、元の fixture を書き換えない |
| `mitodoke` | ビルドしたバイナリ（`BIN`）を、渡した作業ディレクトリと引数で実行する。標準入力は空にし、標準出力と標準エラーはパイプで受けて、exit code と一緒に返す |
| `mitodoke_env` | 渡した環境変数を足して、`mitodoke` と同じに実行する |
| `in_pty` | 標準入力と標準出力を疑似端末にしてプログラムを実行し、標準エラーはパイプで受ける。標準出力には端末に出た文字が CRLF のまま入る |
| `in_pty_env` | 渡した環境変数を足して、`in_pty` と同じに実行する |
| `PtySession` | 疑似端末で動いている途中のバイナリへ、端末の出力を待ちながら入力とシグナルを送る。対話のテストに使う |
| `git`・`git_output`・`git_repository` | テストの中で git を呼ぶ。`git_output` は標準出力をパイプで受けて返す。git の出力を読むときは、疑似端末でなくこれを使う。macOS で、疑似端末の出力を取りこぼすことがあるためである。`git_repository` は、渡したディレクトリを git リポジトリにして最初のコミットを作る |
| `CountingGit` | 呼ばれるたびにファイルへ 1 行を書き加えてから本物の git を起動するコマンドを、一時ディレクトリに置く。それを `PATH` の先頭に置いてバイナリを実行し、増えた行数を結果と一緒に返す |
| `sh` | 子プロセスの標準入力と標準出力が端末かを確かめるのに使うシェル |

fixture は自分の `mitodoke.yaml` を持ち、実物の `docs/model.yaml` を重ねない。

### git リポジトリ

基準のリビジョンを使うテストは、`fixture` が返した一時ディレクトリを `git init` で git リポジトリにし、比べるコミットをテストの中で作る。fixture には
`.git` を置かない。git を呼ぶ単体のテストも、一時ディレクトリに同じ条件で作る。

自分のリポジトリと利用者の設定に依らないように、テストが呼ぶ git、バイナリを実行する補助、`src/git.rs` の単体のテストが起動する git は、子プロセスの環境変数を
次のとおりにする。

- `GIT_` で始まる環境変数と `XDG_CONFIG_HOME` を除き、`HOME` を、渡された作業ディレクトリにする
- `GIT_CONFIG_NOSYSTEM=1` と `GIT_CONFIG_GLOBAL=/dev/null` を渡す
- `GIT_CEILING_DIRECTORIES` に `std::env::temp_dir()` のパスを渡し、一時ディレクトリより上の git リポジトリを探させない。作業ディレクトリが一時
  ディレクトリの下にあるときも、同じ値にする

既定のブランチの名前は `git init -b main` で、コミットの名前とメールアドレスは、一時ディレクトリのリポジトリの設定
（`user.name`・`user.email`）に書く。コミットのあとに裏で動く処理を止める `maintenance.auto=false` も同じ設定に書く。mitodoke が起動する git にも効かせるためで、`git::commit` の単体のテストも同じにする。ビルドの check は、テストの実行に使う入力として git を
持つ。

### 疑似端末

`in_pty` と `PtySession` は C ライブラリの `openpty` で疑似端末を開く。unsafe は `tests/common/mod.rs` の疑似端末の補助の中だけに置く。ビルドの check の
sandbox では、ビルドの標準入力と標準出力は端末でないが、疑似端末は開ける。疑似端末の補助そのものは、補助で
実行した子プロセスの標準入力と標準出力が端末になることを `tests/cli.rs` のテストで確かめる。バイナリを実行する
補助と同じ構成（標準入力は空、標準出力と標準エラーはパイプ）で起動した子プロセスでは、どちらも端末でないことも
同じファイルで確かめる。

疑似端末を使うテストはプラットフォームを限らず、CI の 3 つのプラットフォームの `nix flake check` で流す。
あるプラットフォームで疑似端末を開けないと分かったら、そのテストと `in_pty` に同じ `cfg` を付けて Linux に限り、
その事実をこの節に書く。

`PtySession` は、子プロセスを新しいセッションに移し、疑似端末をその制御端末にする。制御端末でないと、端末に送った Ctrl-C が SIGINT に
ならないためである。`in_pty` は制御端末にしない。送る入力は、直前の画面の文を `wait_for` で待ってから送り、決まった時間を待つ作りにしない。
標準エラーは、テストが選んで、同じ疑似端末につなぐかパイプで受ける。ビューアとエディタに端末が渡ることと、警告が最初の画面より前に出ることは
疑似端末につないで、文が標準エラーに出ることはパイプで受けて確かめる。どちらの出力も、別のスレッドで読み続ける。

ビューアとエディタは、fixture の設定の `viewer_command` と `editor_command` に書いたテスト用のコマンドに差し替える。`verify` の git は、
差し替えずに一時ディレクトリの git リポジトリで動かす。コミットの git が exit code 130 で終わる実行だけは、`PATH` の先頭に置いた代わりの
git で起こす。

### テスト資産の種別

`dev/scripts/test-inventory.sh` は、`#[test]` を持つ `tests/` の直下の `.rs` を種別 `acceptance` で列挙する。
`tests/common/` と `tests/fixtures/` は列挙しない。受け入れテストのファイル 1 つに test_case を 1 本起こし、
`resource` にそのファイルを書く。

### 2 つ目のテストのファイル

統合テストはファイルごとに別の crate になり、`mod common;` で補助を取り込む。補助の一部だけを使うファイルを
加えると、使わない補助が未使用の項目になり、`clippy --all-targets -- -D warnings` が失敗する。2 つ目のファイルを
加えるときは、そのファイルの `mod common;` に未使用の項目の扱いを付ける。

## 今の状態

受け入れテストを流す仕組みと、引数の読み取りを確かめる `tests/cli.rs` がある。上のテスト計画の表のほかの部分は、次のとおりで
ある。

| 部分 | 状態 |
|---|---|
| `--json` の出力のサンプルを schema に照らす check | まだ無い。結果を受け渡すサブコマンド（`export`）と outturn への適合の検証を作るときに加える |
| git と設定のコマンドを、呼ばれた回数を数えるテスト用のコマンドに差し替えること | git は `CountingGit` で数える。git を呼ぶのは、基準のリビジョンを渡した `check` と `fresh`、`verify` だけである。回数を数えるのは `check` と `fresh` だけにする。設定のコマンドのうち列挙のコマンドは `check` が呼び、`gap` と `fresh` は設定のコマンドを呼ばない。`new` と `verify` は識別子のコマンドを 1 回だけ呼ぶ。列挙のコマンドの回数は、呼ばれるたびにファイルへ 1 行を書き加える `sh -c` のコマンドを fixture の `test_asset_commands` に書き、実行のあとの行数で数える |
| sara の挙動を確かめた実験の入力 | `tests/check.rs` が持つ。`check` の fixture の写しを、テストの中で実験の入力の形に書き換え、それを実験の入力の fixture とする |

## 出典

根拠の決定は次の ADR が持つ。

- [受け入れテストを統合テストとして置き、ビルドの check で流す](../adr/acceptance-tests-as-integration-tests-run-by-build-check.md)
- [基準のリビジョンを使う受け入れテストは、一時ディレクトリに git リポジトリを作り、自分のリポジトリと利用者の設定に依らない](../adr/base-revision-tests-create-temporary-git-repository.md)
- [性能は fixture に加える item の数を変えた 2 つの実行で外部のコマンドを呼ぶ回数を比べて合否を決め、2 乗の伸びは記録した時間を人が見る](../adr/performance-judged-by-command-call-counts-with-added-items.md)
