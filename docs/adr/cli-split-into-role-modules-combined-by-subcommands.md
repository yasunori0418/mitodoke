---
id: "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
type: adr
name: "CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする"
description: "CLI を sara-core を呼ぶ・読み込み・設定・outturn・git・時刻と端末・契約などの役割ごとのモジュールに分け、サブコマンドのモジュールは呼び分けの処理が読んだ引数を受けて、それらを組み合わせるだけにする。"
section: product-scope
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
  - "DSG-492d1939-13ab-48b3-bfa1-cf3aded23b97"
supersedes:
  - "ADR-62978a60-3840-447c-8fef-382f78b98320"
references:
  - "ADR-00dcae49-a733-482b-8c49-35c6d36bda03"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:15+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:39+09:00"
---
# CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない](cli-built-as-one-unpublished-crate.md), [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](frontmatter-layer-reads-working-tree-items-and-base-side-documents.md), [組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md), [引数の読み取りに usage-rs を使う](arguments-parsed-by-usage-rs.md), [CLI のモジュールを役割で分け、依存の向きを決める](../design/module-roles-and-dependency-direction.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。CLI を 1 つの crate にして役割ごとのモジュールに分け、frontmatter の書き込みは sara-core を呼ぶモジュールが持つ ADR の「決定」節のうち、モジュールへの役割の割り当てと、サブコマンドのモジュールの決定を書き直した

## 背景

CLI の実装の前に、機能をまたぐ構造を決めておかないと、子の epic が並列に進んだときに、読み込み方と出力の形が食い違う。

モジュールの分け方の一部は、ほかの ADR が決めている。

- sara-core を使う箇所を 1 つのモジュールに集めることは、[Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md)
- frontmatter を読む層と、どのサブコマンドも 1 つの読み込みの結果を使うことは、[frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)
- 組み込みの定義の持ち方と、サブコマンドの引数の型の置き場所は、[組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md)

## 決定

CLI を役割ごとのモジュールに分ける。名前は実装のときに決める。上の ADR が決めたもののほかに、次の役割を割り当てる。

- sara-core を呼ぶモジュールに、モデルの install、走査、検証、グラフ、起票、frontmatter の書き込みを集める
- 読み込みを 1 つにまとめるモジュールが、「有効な item」の判定と読み飛ばしの扱いを持つ
- 設定ファイルを探して読み、検証するモジュールを置く
- outturn のエンベロープを組み立て、コードを持つモジュールを置く。text 出力もここの結果から作る
- git を呼ぶモジュールを置く
- 時刻の読み書きと比較、端末からの実行の判定を持つ、小さな共通のモジュールを置く
- 契約を 1 つずつ持つモジュールを置く。`check` と、単体の `gap` や `fresh` が同じ実装を呼ぶ
- サブコマンドのモジュールは、呼び分けの処理が読んだ引数の値を受け、上のモジュールを組み合わせるだけにする。
  読み込みと出力の扱いを自分で持たない

引数を読む crate の型を、引数を読むモジュールの外へ出さないことは、[引数の読み取りに usage-rs を使う](arguments-parsed-by-usage-rs.md) が決める。役割の細目と依存の向きは、
design [CLI のモジュールを役割で分け、依存の向きを決める](../design/module-roles-and-dependency-direction.md) が持つ。

## 根拠

モジュールの役割と依存の向きを決めれば、子の epic が同じモジュールを並列に使っても、読み込み方と出力の形が
食い違わない。

frontmatter の書き込みを sara-core を呼ぶモジュールに置くのは、書き込みに使う `patch_frontmatter` が sara-core の
関数で、ほかのモジュールは sara-core を直接使わないからである。

契約を 1 つずつ持つモジュールを `check` と単体の `gap` や `fresh` が共有すれば、同じ契約の判定が 2 通りにならない。
サブコマンドのモジュールを組み合わせるだけにすれば、読み込みと出力の扱いがサブコマンドごとに分かれない。

## 棄却した代替案

記録に理由のある別案は無い。
