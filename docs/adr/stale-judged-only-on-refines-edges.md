---
id: "ADR-63b0da0e-80be-43dc-8be3-67dc91836910"
type: adr
name: "再確認待ちは、refines の辺だけで判定する"
description: "上流の generated.at が下流の基準時刻より新しいことを再確認待ちとするのは refines の辺だけにし、確認を必須にする範囲を solution の変更に対する use_case までに限る。独自の型の item が refines を張る辺も含む。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
supersedes:
  - "ADR-dfff5637-f0a4-4e5d-a57e-f4dd1e7dbb42"
references:
  - "ADR-beafccbb-31fc-40a4-9c4e-ff65ccb80bf9"
  - "ADR-877d0e25-9eb2-4090-8a0a-8748b3db4edb"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:48:31+09:00"
---
# 再確認待ちは、refines の辺だけで判定する

- ステータス: stable
- 日付: 2027-01-02
- 関連: [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md), [上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定。鮮度は上流の relation を辿って下流へ伝播させる ADR を書き直した

## 背景

再確認待ちは、上流の変更を受けて人の確認が要る状態で、`verify` の対話の対象になる。伝播する relation のすべてで
再確認待ちを判定すると、上流の item を 1 本書き換えるたびに、直接つながる下流のすべてに人の確認が要る。

mitodoke 自身の文書では、人が確かめる item が、開発のひとまとまりの作業のたびに 60〜140 件になっていた。過去の 21 回の記録では、
延べ 541 件の item が再確認待ちになり、待ちにしていた辺は 678 本だった。

## 決定

- 再確認待ちは、`refines` の辺で、上流の `generated.at` が下流の基準時刻より新しい item とする。組み込みのモデルでは、`solution` が変わったときの `use_case` だけが当たる
- 独自の型の item が `refines` を張る辺も、再確認待ちの判定に含める
- 独自の relation を再確認待ちの判定に加える設定のキーは作らない
- 結果は報告に留め、`verified` を自動では足さない

基準時刻は
[基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md) が、比べる辺と除く item は
[上流の新旧は、有効な item どうしの直接の辺だけで比べる](upstream-compared-only-on-direct-edges-between-active-items.md) が決める。

## 根拠

すべての下流を人が確かめるのは負担が大きい。利用者は、確認を必須にする範囲を、`solution` の変更に対する `use_case` の確認までに
限ることを選んだ。ほかの下流は、直さないと判断したことを記録に残せれば、必須の確認でなくてもよい。

## 棄却した代替案

件数は、mitodoke 自身の文書の過去の 21 回の記録を数えたものである。item は、待ちにしている辺のすべてが必須の側から外れるときに減ると数えた。

### 再確認待ちをなくし、すべてを列挙だけにする

上流の仕様が変わった下流も確認済みのまま残る。上流の変更を踏まえた確認が済んでいない下流の item を、人の確認の対象として
報告できなくなる。

### `mitigates`・`covers`・`follows` の 3 つだけを必須の側から外す

過去に再確認待ちになった item の 40% しか減らない。判断の記録を残せるなら、必須の側をさらに狭めてよい。

### `threatens` も加えた 4 つを必須の側から外す

過去の item の 73% が減るが、`requirement` と `design` の層の確認が必須に残る。

### 上流の変更の種類で分け、リンクと出典だけの変更を必須の側から外す

減るのは過去の item の 10% で、1 回の作業に偏る。言い回しの変更と仕様の変更は、機械で見分けられない。

### 上流を変えた者が、変更のたびに確認の要否を宣言する

宣言するのは多くの場合エージェントで、人の目を経ずに確認の対象が減る。過去の辺の 83% は仕様の変更なので、正しく宣言しても
減る量は小さい。

### 両端の型の組で分ける

型の組は relation とほぼ 1 対 1 に対応し、独自の型では組ごとの宣言が要る。

### 下流の型で分ける

組み込みのモデルでは結果が同じで、独自の型を持つ製品では型ごとの宣言が要る。

### `solution` を上流に持つ辺をすべて必須にする

`use_case` までとする範囲より広い。
