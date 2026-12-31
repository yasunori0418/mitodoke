---
id: "CASE-4ac60352-357a-4805-b542-4cedd8b4af2c"
type: test_case
name: "つながりの欠けの契約のモジュールの単体のテスト"
description: "つながりの欠けの契約のモジュールが、有効な item と組み込みの型の有効な item が張った辺だけから 8 つの契約の違反を決め、免除の一覧と到達率を同じ数え方で返すことを単体のテストで確かめる"
resource: "src/contract/connection.rs"
status: stable
covers:
  - "TC-c03bf7ec-0f83-444f-9181-5275fd8d99a7"
  - "TC-661bc6a0-d5be-44ff-b6d0-5c5525a5b7de"
  - "TC-58a5d29b-7032-451c-be0d-97d1f3fba8a0"
  - "TC-ddc73900-e508-4c72-b681-028a4b327e27"
  - "TC-8c6d710f-f1a5-4dd6-a862-754ec6a6fefd"
follows:
  - "TP-8c2f612e-bc08-438f-a6cd-9b73028084b7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T02:07:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:41:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:35+09:00"
---

# つながりの欠けの契約のモジュールの単体のテスト

## 確かめること

`src/contract/connection.rs` の単体のテストは、読み込んだ item と辺と対象外の宣言から、つながりの欠けの 8 つの契約の
違反と、情報の一覧と、到達率を作る関数を確かめる。手本のグラフは、どの文書の契約にも反しない 1 本ずつの item と辺で
組み、risk を持たない design を 1 本含む。各テストは、手本のグラフの item か辺を変えて結果を比べる。

[gap はすべての節で有効な item と、両端が有効な辺だけを数える](gap-counts-only-active-items-and-edges.md)
の規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| 8 つの契約のそれぞれに 1 つずつ反するグラフ | 違反が契約の順に並び、契約名・対象・指摘の文が契約ごとに決まったものになる |
| 手本のグラフの、辺の片方の端の item を 1 つだけ `deprecated` にする（7 つの文書の契約ごと） | 残った端の item の違反が 1 件だけ出る。`deprecated` の item は出ない |
| 手本のグラフの、辺を張る側の item を 1 つだけ独自の型にする | その辺を数えず、張り先の item の違反が 1 件だけ出る |
| すべての item が `draft` のグラフと、そこから辺を除いたグラフ | 辺があれば違反が無く、辺が無ければ有効な item と同じに違反が出る |
| すべての item が `deprecated` のグラフと、そこから辺を除いたグラフ | どちらも違反が無い |
| `deprecated` の親と有効な親を 1 本ずつ持つ requirement と test_case、親の use_case を持たない requirement、`follows` を持たない test_case | 「すべて `deprecated`」の違反が出ない |
| ID の順と違う順で渡した item | 契約の中で ID の順に並ぶ |

[gap は design を保証する連鎖の任意の中継点として扱い、risk を持たない design を報告しない](gap-excludes-design-from-uncovered.md)
は、手本のグラフに違反が 1 件も無いことで確かめる。

[gap は risk_exempt と infrastructure_exempt を持つ item を欠けから外して一覧に出し、空の値の欄は持たないものとして扱う](gap-leaves-out-exempt-items-and-ignores-empty-values.md)
の規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| `risk_exempt` を持つ requirement と `infrastructure_exempt` を持つ quality で、値が理由の文か空白だけ | 違反と到達率の分母から外れ、それぞれの一覧に出る |
| 同じ 2 つの欄の値が長さ 0 | 違反が出て、分母に入り、一覧に出ない |
| `human_judgement` の値が理由の文・空白だけ・長さ 0 の test_condition | 理由の文と空白だけのものが一覧に出る。covers されない違反は 3 つとも出る |
| 欄を持つ有効な item、`deprecated` の item、独自の型の item を、ID の順と違う順で渡す | 一覧が型の有効な item だけを ID の順に持つ |

[gap は有効な risk を持たない品質特性を、設定で対象外と宣言したものを除いて enum の順に報告し、不正な宣言を拒む](gap-quality-characteristics-reported-unless-declared-out.md)
の報告する規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| item が 0 件で宣言も無い | 9 つの品質特性がすべて、9 つの並びの順に出る |
| 有効な risk か対象外の宣言を 1 つだけ持つ（9 つの品質特性ごと） | その特性だけが外れる |
| 有効な risk、`draft` の risk、`deprecated` の risk、独自の型の item、対象外の宣言を合わせたグラフ | 有効な risk と `draft` の risk の特性と、宣言した特性だけが外れる |

[gap の到達率は、有効で免除されていない item を分母にして test_case まで届く連鎖を数え、分母が 0 なら 1 になり、exit code を変えない](gap-reach-ratios-count-reached-chains.md)
の規則は、次の入力で確かめる。

| 入力 | 結果 |
|---|---|
| 手本のグラフ | 3 つの到達率の分母と分子がどれも 1 になる |
| 連鎖の途中か末端の item（risk・test_condition・test_case・infrastructure）を 1 つだけ、`deprecated` か独自の型にする | その item を通る到達率の分子だけが 0 になる |
| risk が requirement でなく design を `threatens` する | requirement の分子が 0 になる |
| 3 本の requirement のうち 1 本だけが届く | 分母が 3、分子が 1 で、比が 1/3 と一致する |
| item が 0 件、すべての item が免除、すべての item が `deprecated` | 分母が 0 で、比が 1 になる |

入力はテストのコードの中で組み立て、モデルの install もファイルの読み書きもしない。

## 範囲

この test_case が確かめるのは、item と辺の列から違反と一覧と到達率を作るところまでである。次のものは範囲の外とする。

- ドキュメントグラフから辺を読むこと。上流の側と下流の側のどちらから書いた辺も同じに数えることを含み、
  [gap の受け入れテスト](gap-acceptance-tests.md) が持つ
- 値が null の免除の欄、違反を結果の item にすること、`result.info` のキー、exit code。
  [gap の受け入れテスト](gap-acceptance-tests.md) が持つ
- 不正な対象外の宣言を拒むこと。[設定のモジュールの単体のテスト](../foundation/config-module-unit-tests.md) が持つ
- 空の値の免除の欄を `check` が違反にしないこと。`check` の受け入れテストが持つ

テストのレベルの分け方は
[mitodoke 自身のテストは 7 つの区分に分け、単体のテストと受け入れテストの 2 つのレベルで確かめる](../../test-plan/test-levels-and-scope.md)
に従う。
