---
id: "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
type: design
name: "CLI のモジュールを役割で分け、依存の向きを決める"
description: "CLI を 1 つの crate の中の役割ごとのモジュールに分け、モジュールの間の依存の向きと、実行中に呼ぶ外部のプロセスを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:43+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-24T23:34:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-15T20:19:05+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:36+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:45:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:41+09:00"
---
# CLI のモジュールを役割で分け、依存の向きを決める

## 設計

CLI は 1 つの crate にし、役割ごとのモジュールに分ける。workspace に分けず、ライブラリとして公開
しない。モジュールの名前は実装のときに決め、ここでは役割と依存の向きだけを決める。

### モジュールの役割

| モジュール | 役割 |
|---|---|
| sara-core を呼ぶモジュール | モデルの install、走査、検証、グラフ、型の定義、雛形の差し替えと起票、frontmatter の書き込みを持つ。書き込みは、文書の文字列を受けて変えるキーの entry だけを書き換えた文字列を返し、ほかの行とコメントを残す。sara の検証の種類から契約名への割り当ての表も持つ |
| frontmatter の層 | frontmatter を YAML として読み、すべてのキーの値と、区切りの間の文字列を取り出す。`generated.by` に使えない値の判定も持つ。`generated` と `verified` を書くための entry の文字列を作り、ファイルは書かない |
| 読み込みを 1 つにまとめるモジュール | 上の 2 つの結果を合わせた 1 つの読み込みの結果を作る。「有効な item」の判定と、読み飛ばしの扱いを持つ |
| 組み込みの定義のモジュール | 組み込みの 12 型・relation・フィールドの定義と名前、既定の導出表、独自のフィールドに使えない名前、強さを設定できる契約名の一覧を定数で持つ |
| 設定のモジュール | 設定ファイルを探して読み、キーごとの規則で検証する。契約名から `check` で働く強さを引く。独自の定義を sara-core が受け付けるかは確かめない |
| 生成のモジュール | 組み込みの定義と設定からモデルを組み立て、sara-core を呼ぶモジュールで確かめて、model.yaml と sara.toml の内容を作る。設定を読むサブコマンドは、設定の読み込みと検証をこのモジュールの 1 つの関数で呼ぶ。グラフを読むサブコマンドはその関数で設定・組み立てたモデル・走査の根を受け、`model` はそれを包む関数で model.yaml と sara.toml の内容を受ける |
| outturn のモジュール | outturn のエンベロープを組み立て、mitodoke のコードを持つ。text 出力もここの結果から作る |
| git のモジュール | git を呼ぶ |
| 共通のモジュール | 時刻の読み書きと比較と、端末からの実行の判定と、設定の識別子のコマンドの実行と出力の規則を持つ、小さなモジュール |
| 置き場所の判定のモジュール | 型の item を、あるディレクトリの直下に置けるかを、設定から判定する。`new` の起票と、契約のモジュールの置き場所の契約が使う |
| 対の JSON のモジュール | テスト設計の対の JSON を探して読み、技法ごとの型にする。test_condition との対は調べない |
| 契約のモジュール | 契約 1 つを関数 1 つで持つ。関数は、設定・読み込んだ item・辺・型の定義・現在時刻・読んだ対の JSON のうち、判定に要るものを受けて契約名・対象・指摘の文の列を返し、強さを持たない |
| サブコマンドのモジュール | サブコマンドごとに 1 つ置き、呼び分けの処理が読んだ引数の値を受けて、上のモジュールを組み合わせる |

### 依存の向き

- sara-core を直接使うのは、sara-core を呼ぶモジュールだけである。ほかのモジュールは sara-core を
  使わない。このモジュールに集める理由は
  [sara-core を使う箇所を 1 つのモジュールに集める](sara-core-confined-to-one-module.md) が持つ
- 読み込みを 1 つにまとめるモジュールは、sara-core を呼ぶモジュールと、frontmatter の層の 2 つを
  使う
- サブコマンドのモジュールは、item を読み込みを 1 つにまとめるモジュールからだけ得る。sara-core を
  呼ぶモジュールや frontmatter の層から、item を直接得ない。例外は、`sara check` と `check` の合否を比べる `check` のモジュールの
  単体のテストで、走査を直接呼ぶ。理由は [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が持つ
- text 出力は、outturn のモジュールが組み立てた結果から作る。サブコマンドのモジュールが text 出力を
  別に組み立てない
- `check` と、単体の `gap` や `fresh` は、契約のモジュールの同じ実装を呼ぶ。強さは呼ぶ側が渡す
- 契約のモジュールは、設定のモジュール（設定の値）・読み込みを 1 つにまとめるモジュール（item と有効な item の判定）・
  sara-core を呼ぶモジュール（グラフの型と辺、型と relation の定義）・frontmatter の層（キーの値、`generated.by` の判定）・時刻の
  共通のモジュール・置き場所の判定のモジュール・対の JSON のモジュール（読んだ結果の型）・組み込みの定義のモジュール・
  outturn のモジュール（item と強さの型）を使う
- 設定のモジュールは組み込みの定義のモジュールと、outturn のモジュール（強さの型）を使う。outturn のモジュールは設定のモジュールを
  使わない。生成のモジュールは、設定のモジュール・組み込みの定義の
  モジュール・sara-core を呼ぶモジュールを使う。`model` のサブコマンドのモジュールは設定のモジュール・
  生成のモジュール・outturn のモジュールを、`init` のサブコマンドのモジュールは設定のモジュールと outturn のモジュールを使う
- 置き場所の判定のモジュールは、設定のモジュール（設定の値）と組み込みの定義のモジュールを使う
- 対の JSON のモジュールは、設定のモジュール（設定の値）・組み込みの定義のモジュール・読み込みを 1 つにまとめるモジュール（item の
  型）を使う
- 識別子のコマンドの共通のモジュールは、設定のモジュール（段の型）を使う
- `index` のサブコマンドのモジュールは、設定のモジュール（設定の値）・生成のモジュール・読み込みを 1 つにまとめる
  モジュール・組み込みの定義のモジュール・outturn のモジュールを使う
- `new` のサブコマンドのモジュールは、組み込みの定義のモジュール・設定のモジュール・生成のモジュール・読み込みを 1 つにまとめるモジュール・sara-core を呼ぶ
  モジュール（型の定義、雛形の差し替えと起票）・frontmatter の層（`generated` の entry、`generated.by` の判定）・識別子のコマンドと時刻の共通のモジュール・
  置き場所の判定のモジュール・index のモジュール（生成するファイルの名前）・outturn のモジュールを使う
- `gap` のサブコマンドのモジュールは、設定のモジュール（設定ファイルの型）・生成のモジュール・読み込みを 1 つにまとめるモジュール・契約のモジュール・
  組み込みの定義のモジュール（型の名前）・outturn のモジュールを使う
- `check` のサブコマンドのモジュールは、設定のモジュール（設定の値と強さ）・生成のモジュール・読み込みを 1 つにまとめるモジュール・
  sara-core を呼ぶモジュール（指摘の種類、型と relation の定義）・契約のモジュール・対の JSON のモジュール・index のモジュール
  （`index.md` の差分）・時刻の共通のモジュール（時刻の型）・組み込みの定義のモジュール（契約名の一覧）・outturn のモジュールを使う
- サブコマンドのモジュールは、ほかのモジュールを組み合わせるだけにし、読み込みと出力の扱いを自分で
  持たない

### 実行中に呼ぶ外部のプロセス

mitodoke が実行中に呼ぶ外部のプロセスは、次のものだけである。

- git
- 設定ファイルに書かれたコマンド（人の識別子を取るコマンド、テスト資産を列挙するコマンド、`verify` の
  ビューアとエディタ）

sara は crate として組み込み、sara の CLI は呼ばない。sara の CLI は、組み込む sara-core と同じタグの
ものを flake で一緒に配る。これは、利用者が mitodoke と同じ版の検証を手で回すためで、mitodoke が
実行中に使うためではない。

## 出典

根拠の決定は次の ADR が持つ。

- [CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない](../adr/cli-built-as-one-unpublished-crate.md)
- [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](../adr/cli-split-into-role-modules-combined-by-subcommands.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [既定の強さでの sara check と check の合否の一致は、check のモジュールの単体のテストで確かめる](../adr/sara-check-parity-verified-by-check-module-unit-test.md)
- [new は入力を検査してから、実行時に差し替えた雛形と sara-core の起票で item のファイルを書く](../adr/new-writes-item-through-sara-core-init-with-runtime-template.md)
- [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](../adr/external-processes-limited-to-git-and-configured-commands.md)
- [Nix flake を主な配布にし、sara の CLI を同じタグで一緒に配る](../adr/distributed-by-nix-flake-with-sara-cli.md)
- [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](../adr/contract-name-per-sara-validation-kind.md)
- [組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](../adr/builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md)
