---
id: "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
type: requirement
name: "設定ファイルは作業ディレクトリから読み、作業ディレクトリを workingDirectory に、設定ファイルのパスと暗黙の入力を info に記録する"
description: "mitodoke は --config を省いたとき作業ディレクトリの設定ファイルだけを読み、作業ディレクトリをエンベロープの workingDirectory に出し、読んだ設定ファイルの絶対パスと、環境変数と設定のコマンドから取った値をトップレベルの info に記録する。"
section: json-output
status: stable
derives_from:
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:03:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:44:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:42:31+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:56+09:00"
---
# 設定ファイルは作業ディレクトリから読み、作業ディレクトリを workingDirectory に、設定ファイルのパスと暗黙の入力を info に記録する

## 仕様

mitodoke は、`--config` で指定された設定ファイルを読む。`--config` を省いたときは作業
ディレクトリの設定ファイルを読み、上のディレクトリへは探さない。

読むべき設定ファイルが無いときは、`init` を除くすべてのサブコマンドが、入力や環境の誤りとして exit code 2 で
終わる。当たるのは、`--config` を省いて作業ディレクトリに設定ファイルが無いときと、`--config` が存在しない
ファイルを指すときである。`init` は設定ファイルを作るサブコマンドなので、この規則の対象にしない。

`--json` で結果エンベロープを出すときは、次のように記録する。

- 実行時の作業ディレクトリは、エンベロープの `workingDirectory` に出し、`info` には書かない
- 読んだ設定ファイルの絶対パスは、`--config` で指したときも省いたときも、トップレベルの `info` に記録する。
  読めなかった設定ファイルのパスは記録しない
- 環境変数から値を取ったときは、その値もトップレベルの `info` に記録する。当たるのは、`new` が `MITODOKE_GENERATED_BY` から
  `generated.by` を取ったときと、`keep` が `MITODOKE_KEEP_BY` から据え置きの記録をした者を取ったときである。環境変数と `--by` の
  両方があるときは `--by` の値を使い、環境変数から値を取らないので、環境変数の値は `info` に記録しない
- `new` と `verify` と `keep` が設定のコマンドの出力から人の識別子を作ったときは、その値もトップレベルの `info` に記録する
- トップレベルの `info` に記録する、設定ファイルのパスと暗黙の入力のキーは、outturn のフィールドに合わせて
  キャメルケースにする

outturn の §8 は、作業ディレクトリを `workingDirectory` で出すことと、暗黙の入力の解決結果をトップレベルの
`info` に記録することを求めている。出力に残ったこれらの値で、同じ条件で実行し直せる。

## 出典

根拠の決定は次の ADR が持つ。

- [設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない](../adr/config-read-only-from-working-directory-without-config-option.md)
- [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](../adr/working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
- [info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る](../adr/implicit-input-info-keys-in-camel-case.md)
- [読むべき設定ファイルが無いときは、init を除くサブコマンドが exit 2 で終える](../adr/missing-config-file-exits-as-input-error.md)
- [results[] は 1 つの要素にし、exit 2 の誤りと人の割り込みではトップレベルの errors[] に誤りを置いて results[] を空にする](../adr/envelope-results-emptied-on-input-errors-and-interruption.md)
