---
id: "ADR-b8ccc77f-72e4-4552-aaeb-a7e70aec9c0b"
type: adr
name: "gap は sara check の項目の違反のすべてを、違反 1 つにつき E_INPUT の誤り 1 つで出す"
description: "グラフが構造の契約の sara check の項目に違反しているとき、gap は違反 1 つを共通コード E_INPUT の誤り 1 つにし、契約名と対象を文に書いて、sara-core の検証が見つけた違反のすべてを出す。検証の前段に違反があるグラフでは、前段の違反だけが出る。"
section: json-output
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-cc9cd8c7-6f9a-4d6a-8f84-aa5331987f9c"
references:
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-5179a0ee-8c54-45b8-b8eb-75aec3274697"
  - "ADR-c40b2700-401d-4a80-b01a-7841fd8ff37c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T02:27:00+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:58+09:00"
---
# gap は sara check の項目の違反のすべてを、違反 1 つにつき E_INPUT の誤り 1 つで出す

- ステータス: stable
- 日付: 2026-12-23
- 関連: [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md), [入力や環境の誤りで終えるときの診断の文は、原因になった入力を名指す](input-error-diagnostics-name-the-cause.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

グラフが構造の契約の「`sara check`」の項目に違反しているとき、`gap` は入力の誤りとして exit code 2 で終えると決めている。違反は
1 つのグラフに複数ありうるが、いくつを出すか、どの共通コードにするか、何を名指すかは決まっていなかった。

## 決定

`gap` は、違反 1 つを `E_INPUT` の誤り 1 つにし、sara-core の検証が見つけた違反のすべてを出す。検証の前段（ID の重複など）に
違反があるグラフでは、検証が前段の違反だけを返すので、出るのもそれだけになる。誤りの文には、契約名と対象を書く。

文の形と `detail` と並びは [gap は読み込みの前提を確かめてから契約を呼び、欠けを失敗の item に、一覧と到達率を result.info と text に出す](../design/gap-reports-connections-and-reach.md) が持つ。

## 根拠

グラフは `gap` に渡した入力で、違反は「ツールに渡した入力が規則に反する」という `E_INPUT` の意味に当たる。読み飛ばしも、
ファイル 1 つを `E_INPUT` の誤り 1 つにしてすべて出すので、読み込みの前提で止まるときの出し方が揃う。

## 棄却した代替案

### 最初の 1 件だけを出す

読み飛ばしの出し方と割れ、違反を 1 つ直すたびに実行し直すことになる。
