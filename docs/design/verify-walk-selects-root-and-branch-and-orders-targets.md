---
id: "DSG-c31e3230-fadf-405f-97a8-53a375d100c6"
type: design
name: "verify の対話は、根と枝を確認の対象が残る item から選ばせ、対象を最も長い経路の層の順に並べる"
description: "verify の対話の起点の型、根と段の候補、確認済みの印、確認の対象の範囲、最も長い経路で決める層、deprecated の除外と、それを計算する入出力の無いモジュールの公開の項目を決める"
section: product-scope
status: stable
satisfies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:51:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:06+09:00"
---
# verify の対話は、根と枝を確認の対象が残る item から選ばせ、対象を最も長い経路の層の順に並べる

## 設計

`verify -i` が人に選ばせる候補、確認の対象の範囲、対象を示す順を決める。計算は入出力を持たないモジュール `src/walk.rs` に置き、
選ばせることと表示は
[verify の対話は番号の行入力で選ばせ、設定のビューアとエディタを端末のまま起動し、終わり方ごとに記録をコミットする](verify-dialogue-reads-numbers-and-runs-viewer-and-editor.md)
が持つ。守る規則は
[verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md) が持つ。

### 確認済みの判定

item が確認済みかは、`src/contract/freshness.rs` の公開の関数 `confirmed` が判定する。`verify` はこの関数を呼ぶだけで、`verified` の時刻も
再確認待ちも自分で調べない。判定の中身は [見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](review-obligation-contracts-shared-by-check-and-fresh.md)
が持つ。

確認の対象になりうるのは、有効な item のうち確認済みでないものである。以下では「対象の item」と書く。判定は対話を始めるときに 1 度だけ行い、
対話の途中の記録では変えない。

### たどる辺

再確認待ちの判定と同じ辺を、`freshness::propagating_edges` から受ける。組み込みの `PROPAGATING_RELATIONS` と設定の `propagating_relations` の
辺で、張る側が下流（子）である。`Walk` は両端が有効な item の辺だけを残す。`deprecated` の item を経由してしか届かない item は、この時点で
候補からも対象からも外れる。

循環は起きない。「`sara check`」の循環の検査を通ったグラフだけを受けるためである。

### 起点と候補

| 選ばせるもの | 出すもの | 順 |
|---|---|---|
| 起点の型 | `solution`・`adr`・`ubiquitous_term` | この順 |
| 根の `solution` | 自分か下流に対象の item が残る `solution` | ID のバイト順 |
| `adr` か `ubiquitous_term` の一覧 | その型の対象の item | ファイル名のバイト順。同じ名前は、設定ファイルのあるディレクトリからの相対パスの順 |
| 枝の 1 段 | いまの item の子のうち、自分か下流に対象の item が残るもの | ID のバイト順 |

- 根の候補が 1 本なら選ばせずに根にする。根の候補か一覧が空なら、対象が無いとして終える
- 枝の段では、いまの item で決めることも選べる。子の候補が無ければ、選ばせずにいまの item で決まる
- 候補の item には、確認済みなら印を付ける。確認済みの item が候補に出るのは、下流に対象の item が残るときだけになる。根と一覧にも同じ印の
  規則を当てるが、一覧は対象の item だけなので印は付かない
- 複数の親を持つ item は、どの親の段にも出る

### 確認の対象と順

枝は、根から決めた item までに選んだ item の列（経路）で表す。範囲は、経路の item と、決めた item の下流のすべてとし、確認の対象は
その範囲の対象の item とする。経路の途中の item の、ほかの子は範囲に入れない。

1. 範囲の item だけと、その間の辺だけのグラフを作る
2. 根の層を 0 とし、ほかの item の層を、このグラフで根から届く最も長い経路の長さとする。確認済みの item も層の計算に入れる
3. 対象の item を、層の浅い順、同じ層の中は ID のバイト順に並べる。item は 1 度だけ出る

範囲の中で上流に当たる item は必ず浅い層になるので、どの item もその上流より先に示さない。層は、上流のすべての層が決まった item から
順に決め、辺の数に比例する手間で求める。

矢印は子から親を指す。次の枝では、`D` が `A` からも `C` からも届く。`D` は、幅優先で最初に届く 1 の層でなく、3 の層に入る。

```text
A ← B ← C ← D
A ← D
```

起点が `adr` か `ubiquitous_term` のときは層を使わず、すべてを選べば一覧の順、1 本を選べばその item だけを対象にする。

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/walk.rs` | 定数 `ROOT_TYPES` | なし | `solution`・`adr`・`ubiquitous_term` |
| `src/walk.rs` | `Walk<'a>` | なし | 有効な item、その間の辺、確認済みの item の ID。中身は非公開 |
| `src/walk.rs` | `Walk::new` | `docs: &'a [LoadedDoc]`、`edges: &BTreeSet<(String, String)>`、`confirmed: &BTreeSet<&str>` | `Self` |
| `src/walk.rs` | `Walk::roots` | `&self` | `Vec<Candidate<'a>>`（根の `solution` の候補） |
| `src/walk.rs` | `Walk::listed` | `&self`、`type_id: &str` | `Vec<&'a LoadedDoc>`（`adr` か `ubiquitous_term` の一覧） |
| `src/walk.rs` | `Walk::children` | `&self`、`id: &str` | `Vec<Candidate<'a>>`（枝の 1 段の子の候補） |
| `src/walk.rs` | `Walk::targets` | `&self`、`path: &[&str]`（根から決めた item までの ID） | `Vec<&'a LoadedDoc>`（確認の対象。示す順） |
| `src/walk.rs` | `Candidate<'a>` | なし | `doc: &'a LoadedDoc`、`confirmed: bool` |

`src/walk.rs` は誤りを返さない。候補の絞り込み、範囲、層は、手で組み立てた `LoadedDoc` と辺を渡す単体のテストで確かめる。

## 出典

根拠の決定は次の ADR が持つ。

- [verify の起点に選べる型を、solution・adr・ubiquitous_term にする](../adr/verify-starts-from-solution-adr-or-term.md)
- [verify の対話は、確認の対象が残る solution が 1 本だけなら、選ばせずに根にする](../adr/verify-starts-from-only-candidate-solution-without-asking.md)
- [verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](../adr/verify-root-lists-ordered-by-file-name.md)
- [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](../adr/verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)
- [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](../adr/verify-walk-layers-by-longest-path.md)
- [deprecated の item を経由してしか届かない item は、verify の対象にも候補にもしない](../adr/verify-excludes-items-reached-only-through-deprecated.md)
- [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](../adr/interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
- [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](../adr/verify-has-no-all-option-and-never-targets-confirmed-items.md)
- [見直しの候補の判定は、設定で宣言した独自の relation も辿る](../adr/declared-custom-relations-propagate-review-candidates.md)
