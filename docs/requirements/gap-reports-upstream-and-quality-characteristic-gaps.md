---
id: "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
type: requirement
name: "gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする"
description: "mitodoke gap はつながりの欠けの 8 項目を報告する。そのうち、有効な requirement を持たない有効な use_case、親の use_case がすべて deprecated の有効な requirement、有効な risk を持たず対象外にもしていない品質特性、follows の先の test_plan がすべて deprecated の有効な test_case の 4 項目の細目を定める。human_judgement を持つ有効な test_condition、infrastructure_exempt を持つ有効な quality、risk_exempt を持つ有効な requirement の一覧と到達率を情報として出す。infrastructure_exempt を持つ quality は satisfies されない quality として、risk_exempt を持つ requirement は threatens されない requirement として報告しない。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:40:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-11-28T20:44:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:00:57+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:42:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:12+09:00"
---
# gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする

## 仕様

`mitodoke gap` は、つながりの欠けの 8 項目を報告し、`human_judgement`・`infrastructure_exempt`・`risk_exempt` の一覧と
到達率を情報として出す。8 項目の一覧は [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](default-inspection-strength.md) が
持つ。この要件は、そのうち次の初めの 4 項目の細目と、8 項目に共通の数え方を定める。

- 有効な `requirement` を 1 本も持たない有効な `use_case` を報告する。`deprecated` の `requirement` しか持たない `use_case` も報告する
- 親の `use_case` がすべて `deprecated` の有効な `requirement` を報告する。有効な親が 1 本でも残っていれば報告しない
- 有効な `risk` を 1 本も持たない品質特性を報告する。設定ファイルに特性と理由の組の一覧で宣言して対象外にした特性は
  報告しない。宣言が無いときと、宣言の一覧が空のときは、どの特性も対象外にしない。item が 0 件のグラフでも、対象外に宣言していない品質特性を
  報告し、exit code 1 で終わる
- `follows` の先の `test_plan` がすべて `deprecated` の有効な `test_case` を報告する。`follows` を 1 本も持たない `test_case` は構造の契約の違反で、`gap` は報告しない
- `human_judgement` を持つ有効な `test_condition` を、人が最終的に判断するものの一覧として出す。一覧は情報で、[つながりの欠け](../ubiquitous-language/missing-connection.md)には数えない
- `infrastructure_exempt` を持つ `quality` を、`infrastructure` に `satisfies` されない `quality` として報告しない。`infrastructure_exempt` を持つ有効な `quality` を、仕組みで支えない規範の一覧として出す。一覧は情報で、つながりの欠けには数えない
- `risk_exempt` を持つ `requirement` を、`threatens` されない `requirement` として報告しない。`risk_exempt` を持つ有効な
  `requirement` を、`risk` を持たない理由を書いた要件の一覧として出す。一覧は情報で、つながりの欠けには数えない
- `risk_exempt`・`infrastructure_exempt`・`human_judgement` の値が長さ 0 の文字列か null のときは、その欄を持たない
  ものとして扱う。空白だけの値は値として扱う。`check` は、これらの空の値を違反にしない
- 品質特性は、ISO/IEC 25010:2023 の 9 つの品質特性（`functional_suitability`・`performance_efficiency`・
  `compatibility`・`interaction_capability`・`reliability`・`security`・`maintainability`・`flexibility`・`safety`）
  とする。有効な `risk` を持たない品質特性は、この 9 つの並びの順に出す
- 対象外の宣言の特性が無いか、品質特性の 9 つの値に無いとき、宣言の理由が無いか空のとき、同じ特性を 2 回以上宣言した
  ときは、不正な設定として exit code 2 で終わる。空の理由は長さ 0 の文字列だけを指し、空白だけの理由は受け付ける
- 「有効な」は、`status` が `deprecated` でないことを指し、`draft` を含む
- relation は、下流の item に書いたものも、上流の item に逆の relation で書いたものも、同じ辺として数える
- ドキュメントグラフが「`sara check`」の項目に違反していて exit code 2 で終わるときは、
  検証が見つけた違反のすべてを、1 つずつ誤りとして示す

到達率は `requirement`・`test_plan`・`quality` の 3 つである。到達率はつながりの欠けに数えず、exit code を変えない。

- `requirement` の到達率の分母は、`risk_exempt` を持たない有効な `requirement` の数とする。分子は、そのうち、有効な
  `risk` に `threatens` され、その `risk` が有効な `test_condition` に `mitigates` され、その `test_condition` が有効な
  `test_case` に `covers` されている `requirement` の数とする。`design` を経由するつながりは数えない
- `test_plan` の到達率の分母は有効な `test_plan` の数、分子はそのうち有効な `test_case` に `follows` されている
  `test_plan` の数とする
- `quality` の到達率の分母は、`infrastructure_exempt` を持たない有効な `quality` の数とする。分子は、そのうち有効な
  `infrastructure` に `satisfies` されている `quality` の数とする
- 到達率は、分母の数、分子の数、分子を分母で割った比を持つ。比は丸めない。分母が 0 のときの比は 1 とする

情報の一覧と到達率は、`result.info` の次のキーに置く。

- `exempt`: `risk_exempt` を持つ有効な `requirement` の一覧
- `exempt_quality`: `infrastructure_exempt` を持つ有効な `quality` の一覧
- `human_judgement`: `human_judgement` を持つ有効な `test_condition` の一覧
- `reach`: `requirement`・`test_plan`・`quality` のキーごとに、分母の数を `total`、分子の数を `reached`、比を
  `ratio` に持つ

一覧の要素は、文書の ID の `id`、文書の `name` の `name`、文書のファイルのパスの `file` の 3 つのキーを持つ。

`--json` の無い実行の text 出力も、つながりの欠けのあとに、情報の一覧と到達率を出す。

## 出典

根拠の決定は次の ADR が持つ。

- [棄却した提案の要求・要件・設計は提案の形の題で deprecated にして残す](../adr/rejected-proposals-deprecated-including-use-cases.md)
- [risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](../adr/risk-quality-characteristic.md)
- [test_condition に、人が最終的に判断する理由の human_judgement を持たせる](../adr/test-condition-human-judgement.md)
- [quality に infrastructure_exempt を設け、理由を書いた quality を未カバーから外す](../adr/quality-infrastructure-exempt.md)
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](../adr/default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md)
- [requirement に risk_exempt を設け、理由を書いた requirement を未カバーから外す](../adr/requirement-risk-exempt.md)
- [gap の到達率を連鎖の到達と分母の数え方で定め、exit code には効かせない](../adr/gap-reach-ratios-defined-by-chain-follows-and-satisfies.md)
- [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](../adr/empty-exempt-and-judgement-values-treated-as-absent.md)
- [対象外の品質特性は、設定ファイルに特性と理由の組の一覧で宣言する](../adr/quality-characteristic-exclusions-declared-in-config.md)
- [値に無い特性名、理由の無い宣言、同じ特性を重ねた宣言を、不正な設定として拒む](../adr/invalid-quality-characteristic-exclusions-rejected.md)
- [有効な risk を持たない品質特性は、モデルの enum の順に並べる](../adr/quality-characteristics-without-risk-in-enum-order.md)
- [つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる](../adr/connection-contracts-named-with-type-names.md)
- [gap は上流と下流のどちらの item に書いた辺も同じに数える](../adr/gap-counts-edges-written-from-either-side.md)
- [gap は item が 0 件のグラフでも、対象外に宣言していない品質特性を報告する](../adr/gap-reports-characteristics-on-graph-without-items.md)
- [対象外の品質特性の宣言の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける](../adr/quality-characteristic-exclusion-reason-empty-is-zero-length-only.md)
- [gap の text 出力は、item のあとに情報の一覧と到達率を result.info のキーと同じ見出しで出す](../adr/gap-text-shows-info-sections-after-items.md)
- [gap は sara check の項目の違反のすべてを、違反 1 つにつき E_INPUT の誤り 1 つで出す](../adr/gap-reports-every-sara-check-violation-as-input-error.md)
