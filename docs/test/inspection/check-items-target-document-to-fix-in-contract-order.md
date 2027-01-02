---
id: "TC-cbf9412d-3ca8-4523-b696-bed20fe1ed22"
type: test_condition
name: "check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ"
description: "check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-aef109fb-1e12-4363-948f-c67492e957f5"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:27+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:17+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:48+09:00"
---

# check の item は、直す文書か、文書に結べない指摘のファイルを対象にし、契約の順と key の順に並ぶ

## 検証のテーマ

`check` の item が、直す文書か、文書に結べない指摘のファイルを対象にし、決まった順に並ぶことを確かめる。test_case の無い
テスト資産と、テスト資産の重複は、直す文書が決まらないので、資産そのものを対象にする。
[check・gap・fresh の item は契約と文書の組を単位とする](../../requirements/result-item-unit.md)
が、文書 1 つに結びにくい指摘の対象、`check` の item の並び、`gap` の情報の一覧と到達率を `check` に出さないことを定める。

拾う失敗の向きは、[結果エンベロープの形がサブコマンドによって食い違う](../../risks/envelope-shape-diverges-across-subcommands.md)
のうち、`check` の item が直す文書を対象にしない向き、契約の順と `key` の順に並ばない向き、`gap` の情報の一覧か到達率を
出す向きである。`key` と `label` の値の形は
[文書を表す item の label は文書の name になり、文書の ID を持たない item の key と label は設定ファイルのあるディレクトリからの相対パスになる](../../test/foundation/item-key-and-label.md)
が、`gap` と `fresh` の並びは
[gap と fresh の文書を表す結果の item は、節ごとに文書の ID の順に並ぶ](../../test/foundation/report-items-ordered-by-id.md)
が確かめる。

## テスト設計

技法は `equivalence_partitioning` にした。item の対象は指摘の種類だけで決まり、並びの規則は対象に依らないので、因子を
分けて、クラスごとに代表を選べば足りる。どのクラスも `check` が受け付ける入力なので、すべて有効にした。クラスは前記の
要件の列挙から取った。

「指摘の種類」のクラスでは、item の `kind` と `key` と数を確かめる。

- 壊れた参照と不正な relation は、relation を張る側の文書の item になる。不正な relation では、張られる側の文書の item が
  出ないことも見る
- 冗長な relation は、逆向きの名前（`is_covered_by` など）で書いた側の文書の item になる。主の向きの名前（`covers` など）で
  書いた側の文書の item が出ないことも見る
- 循環は 3 つ以上の文書で作り、循環に入るすべての文書の item が 1 つずつ出ることを見る
- ID の重複は 2 つのファイルで作り、どちらにも同じ契約の違反を置く。違反が 1 つの item にまとまらず、ファイルごとに出ることを
  見る
- test_case の無い資産と重複した資産は、`key` と `label` が資産識別子の item になる
- 資産の無い `resource` は、その test_case の文書の item になる。同じ資産を指す 2 本以上の test_case は、それぞれの文書の item に
  なり、指摘の文が資産識別子とほかの test_case を名指すことも見る
- 合わない除外は設定ファイルの item になる。一覧に無い資産の除外と test_case を持つ資産の除外の両方で展開し、指摘の文が資産識別子を
  名指すことも見る

「item の並び」のクラスは、`key` の順と、ファイルを書いた順やファイル名の順が食い違うグラフで確かめる。読み飛ばしが
あると「`sara check`」の項目を働かせず、検証の前段の違反があると後段の契約を働かせないので、契約の順は、読み飛ばしがある
グラフ、前段の 2 つの契約の違反があるグラフ、どちらも無いグラフの 3 つで確かめる。見直しの義務の 6 つの契約は、つながりの欠けの
あとに要件の列挙の順で並ぶ。どちらも無いグラフに、基準のリビジョンを渡して 6 つの違反をすべて置き、その順を見る。読み飛ばしか
前段の違反があるグラフには、そこで働く 4 つの違反を置く。品質特性は、`functional_suitability` と
`compatibility` のように、モデルの enum の順と名前の順が食い違う組を選ぶ。テスト資産は、一覧に書いた順と資産識別子の順が
食い違う組を選び、資産識別子の順に並ぶことを見る。1:1 の契約では、資産・文書・設定ファイルの item が混ざっても `key` の順に
並ぶことも見る。

「gap の情報」のクラスでは、`--json` の `result.info` と text 出力のどちらにも、一覧と到達率が出ないことを確かめる。
