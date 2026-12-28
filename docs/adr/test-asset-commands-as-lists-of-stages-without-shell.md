---
id: "ADR-2e247081-26c7-4dec-b781-e8d710218683"
type: adr
name: "列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する"
description: "設定のキー test_asset_commands の値は段の列の列にし、コマンド 1 つを人の識別子のコマンドと同じ段の列で書いて、同じ規則でシェルを通さずに実行し、設定に書いた順に 1 回の実行で 1 回ずつ呼び、出力を LF で行に分ける。"
section: commands
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-f92ea990-92bb-45c1-9b2a-f71aebfbd9ac"
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
  - "ADR-701e68e1-f08e-4a6a-ade1-eccf26751f8e"
  - "ADR-f30413c1-d8e8-4d66-875e-61d51983a3e6"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:48+09:00"
---
# 列挙のコマンドは段の列の列で書き、人の識別子のコマンドと同じ規則で実行する

- ステータス: stable
- 日付: 2026-12-28
- 関連: [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), [テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く](test-asset-commands-files-and-exclusions-as-three-keys.md), [テスト資産の一覧を読む実行で一覧を作れないときは、check と matrix が exit 2 で終える](unbuildable-test-asset-inventory-exits-as-input-error-when-read.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

テスト資産を列挙するコマンドは、設定のキー `test_asset_commands` に複数書ける。コマンド 1 つの書き方、実行の仕方、出力を行に
分ける規則は決まっていなかった。設定には、同じくコマンドを書く `human_id_command` のキーがある。

## 決定

`test_asset_commands` の値は、段の列の列にする。外側の要素がコマンド 1 つで、`human_id_command` と同じ段の列で書く。

- 段の形、シェルを通さない起動、`PATH` からの検索、段のつなぎ方、失敗とみなす終わり方は、
  [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](human-id-command-key-holds-stages-run-without-shell.md)
  と同じにする。作業ディレクトリはこの決定に含めない
- 段を 1 つも持たないコマンドは、不正な設定として拒む
- コマンドは設定に書いた順に、1 回の実行で 1 回ずつ呼ぶ
- 出力は UTF-8 とし、そうでなければ一覧を作れない場合に数える。行は LF で分け、CR は文字として残す

## 根拠

コマンドの書き方と失敗の規則が 1 つなら、利用者は設定の中で 1 つの形だけを覚えればよい。段を並べれば、出力を 3 列に加工する
パイプを、script を書かずに設定に書ける。

どのコマンドも item の数に依らず 1 回だけ呼ぶので、大きなグラフでも列挙の時間は増えない。

CR を残せば、行の中身を書き換えずに読める。CR で終わる行の扱いを、黙って直すかどうかで迷う規則も要らない。

## 棄却した代替案

### 1 段だけの `{command, args}` の列にする

コマンドの書き方が設定の中で 2 通りになる。パイプが要る製品は script を書くことになる。

### シェルに渡す 1 行の文字列にする

実行する環境のシェルに依る。`human_id_command` がシェルを使わないと決めた理由が、そのまま当たる。

### 段を 1 つも持たないコマンドを、無いものとして扱う

書きかけの出どころに気づけない。
