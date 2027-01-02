---
id: "DSG-f7279334-bac8-4aae-913b-f0bbfa9f5de7"
type: design
name: "fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする"
description: "fresh の引数と処理の順、読めない時刻で止める誤り、節の順、上流を並べる info と text の行、更新漏れを検査しなかったことの記録、外へ公開する関数と型、誤りの型と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
depends_on:
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-b70a4bcf-fa63-4b19-a123-1076b32df625"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:35+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:14+09:00"
---
# fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする

## 設計

サブコマンド `fresh` のモジュール `src/fresh.rs` が、読み込みの前提と時刻を確かめて契約を呼び、結果を組み立てる手順と、出力と誤りを決める。
契約の判定、git の呼び方、更新漏れの比べ方は [見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](review-obligation-contracts-shared-by-check-and-fresh.md) が、
エンベロープの形は [結果エンベロープを outturn のモジュールで組み立てる](result-envelope-assembly.md) が持つ。この設計の表に無い関数と型は、モジュールの外へ公開しない。

### 引数

形は `mitodoke fresh [--base <revision>]` とし、ほかに共通の `--json`・`--config`・`--help` を受け付ける。位置の引数は持たない。
使い方の文は `Report items that need another review` に、`--base` の説明は
`The revision to compare with, to report items whose body changed without a new generated.at` にする。

`--base` を 2 回書いた実行は、同じ値でも、設定ファイルを探す前に引数の誤りで終える。文は `--base is given more than once`、`detail` の
`argument` は `--base` にする。`check` の `--base` も、説明と 2 回書いたときの扱いを同じにする。

### 処理の順

2 番目からを `run` が持つ。誤りがあれば、item を出さずに exit code 2 で終える。

| 順 | 処理 | 使う関数 | 止める誤り |
|---|---|---|---|
| 1 | 設定ファイルを選び、現在時刻を 1 度だけ読む（`src/cli.rs` が呼ぶ） | `config::locate`、`time::read_clock` | 設定ファイルが無い |
| 2 | 設定を読んで検証し、モデルを組み立て、item を読む | `generate::prepare`、`load::load` | 不正な設定、モデルと読み込みの誤り |
| 3 | 読み飛ばしが無いことを確かめる | `load::readable` | 読み飛ばし |
| 4 | 「`sara check`」の項目の違反が無いことを確かめる | `load::conforming` | 違反 |
| 5 | 有効な item の時刻を読めることを確かめる | `freshness::readable` | 読めない時刻 |
| 6 | `--base` があれば、比べるコミットを決め、基準の側の内容を読む | `git::merge_base`、`git::read_base` | git の誤り |
| 7 | `--base` があれば、更新漏れを調べる | `generated_update::violations`、`GeneratedUpdate::readable` | 基準の側か作業ツリーの側の、比べるのに要るものを読めない |
| 8 | ほかの 5 つの契約を調べ、違反を失敗の強さの item にする | `freshness::stale_violations`、`freshness::item_violations`、`Violation::into_item` | なし |

- 5 番目は、読めない値のすべてを誤りにする。1 つの item に読めない値が 2 つあれば、誤りも 2 つになる。`deprecated` の item の時刻は調べない
- `--base` の無い実行は、git を呼ばず、対の JSON も読まない
- ファイルは書かない

### item と exit code

- 該当は、強さの設定に依らずすべて `Strength::Failure` で item にする。item が 1 つでもあれば exit code 1、無ければ 0 で終える
- item は契約の表の順に並べ、同じ契約の中は文書の ID の順に並べる。`generated_not_updated` は `stale_item` の次に置く
- 再確認待ちの item は、`info` のキー `upstreams` に、上流の列を持つ。要素のキーは `id`・`relation`・`at` で、ほかの契約の item はこのキーを
  出さない

### result.info と text 出力

`--base` の無い実行は、`result.info` に `generated_update_check_skipped: true` を置く。`--base` のある実行は、`result.info` を出さない。

text 出力は汎用の形のままにする。見出しは `kind` で、別の題を付けない。再確認待ちの item の行の下には、上流を 1 行ずつ、タブの字下げに
続けて `id`・`relation`・`at` のタブ区切りで書く。`generated_update_check_skipped: true` の行は最後に置き、item が無い実行では
`No findings.` の行のあとに続ける。

再確認待ちの item が 1 つある、`--base` の無い実行は、次のようになる。

```text
## stale_item
REQ-…	<name>	docs/requirements/a.md	E_MITODOKE_STALE_ITEM	has upstream items with a newer generated.at
	UC-…	derives_from	2026-12-30T10:00:00+09:00
generated_update_check_skipped: true
```

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/fresh.rs` | `run` | `file: &ConfigFile`、`now: &Timestamp`、`base: Option<&str>` | `Result<Freshness, FreshError>` |
| `src/fresh.rs` | `Freshness` | なし | `items: Vec<ResultItem>`、`info: FreshInfo` |
| `src/fresh.rs` | `FreshError` | なし | 下の表の 8 つの variant |

結果を組み立てる `fresh_report` と `FreshInfo`、item が持つ `Upstream` は [サブコマンドが共通に使うモジュールが外へ公開する関数と型](cli-common-module-surface.md) が持つ。
`src/fresh.rs` には単体のテストを置かず、受け入れテストで確かめる。

### 誤りの型と文と共通コード

| variant | 文 | 共通コード |
|---|---|---|
| `FreshError::Generate(GenerateError)` | transparent | `GenerateError` の写しのまま |
| `FreshError::Load(LoadError)` | transparent | `LoadError` の写しのまま |
| `FreshError::Unreadable(UnreadableError)` | transparent | 読み飛ばしたファイルごとに `E_INPUT` |
| `FreshError::Violation(ViolationError)` | transparent | 違反ごとに `E_INPUT` |
| `FreshError::Stamps(UnreadableStampsError)` | transparent | 読めない値ごとに `E_INPUT` |
| `FreshError::Git(GitError)` | transparent | `GitError` の写しのまま |
| `FreshError::GeneratedUpdate(GeneratedUpdateError)` | transparent | `GeneratedUpdateError` の写しのまま |
| `FreshError::Designs(UnreadableDesignsError)` | transparent | 読めない対の JSON ごとに `E_INPUT` |

- 読めない値の誤りの `message` は `<ID> (<絶対パス>): <値の文>` にし、`detail` の `path` に絶対パスを置く。文書の ID の順に並べる
- 読めない対の JSON の誤りも、`detail` の `path` に絶対パスを置く
- 設定ファイルを読めた実行は、どの誤りで終わるときも `info` の `configFile` を記録する

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [基準のリビジョンは check と fresh の --base で渡し、2 回書いた --base は引数の誤りにする](../adr/base-revision-option-taken-by-check-and-fresh.md)
- [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](../adr/fresh-stops-when-judgement-timestamps-unreadable.md)
- [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](../adr/sara-check-violations-stop-gap-fresh-and-verify.md)
- [読み飛ばしは check を失敗させ、グラフを読むほかのサブコマンドを止める](../adr/scan-skips-fail-check-and-block-graph-commands.md)
- [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](../adr/gap-and-fresh-items-ordered-by-id.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
- [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](../adr/update-check-skip-and-contracts-not-run-recorded-in-result-info.md)
- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [グラフを読むサブコマンドはコミットした model.yaml を読まず、設定から組み立てたモデルを install する](../adr/graph-commands-install-model-built-from-config.md)
- [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](../adr/input-error-diagnostics-name-the-cause.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
