---
id: "ADR-492c3b3a-d05f-4be8-94cf-c93a4eb48fd6"
type: adr
name: "mitodoke 自身の文書の据え置きの記録は、CLI に置き換えるまで sara-keep で書き、sara-fresh で読む"
description: "mitodoke 自身の文書に使う script を CLI に置き換えるまでのあいだ、据え置きの記録を sara-keep がリポジトリの根の .mitodoke/keep.toml に CLI と同じ形で書き、sara-fresh が読む。"
section: verification
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
references:
  - "ADR-d1f2d28b-31d4-42b6-a10c-7467a8a7b395"
  - "ADR-b1510e74-d7c1-4784-b115-26136fb1e6bd"
  - "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
  - "ADR-beafccbb-31fc-40a4-9c4e-ff65ccb80bf9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:31:51+09:00"
---
# mitodoke 自身の文書の据え置きの記録は、CLI に置き換えるまで sara-keep で書き、sara-fresh で読む

- ステータス: stable
- 日付: 2027-01-02
- 関連: [写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md), [mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける](own-scripts-split-stale-from-review-candidates.md), [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md), [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

mitodoke 自身の文書は、CLI が完成するまで、写した shell script で管理する
（[写した shell script で自身の文書を管理し、CLI が完成したら置き換える](copied-scripts-until-cli-replaces-them.md)）。`sara-fresh` は
再確認待ちと見直しの候補を分けて出す
（[mitodoke 自身の文書に使う script も、再確認待ちと見直しの候補を分ける](own-scripts-split-stale-from-review-candidates.md)）。見直しの候補を
必須の確認から外せるのは、更新せずそのままにする判断を記録に残せるからである。CLI に置き換えるまでのあいだ、この記録を
mitodoke 自身の文書でどう読み書きするかを決める必要がある。

## 決定

CLI に置き換えるまでのあいだ、次のようにする。

- `sara-keep` が、下流の item を 1 つ取って据え置きの記録を書く。`sara-fresh` が記録を読む
- 記録は、リポジトリの根の `.mitodoke/keep.toml` に、CLI と同じ形で置く
- `sara-keep` は、記録した者を環境変数 `SARA_NEW_GENERATED_BY` から取る。`human:` で始まる値は、CLI と同じく拒む
- `sara-keep` の契約テストを置く

記録の形は [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md) が持つ。

この決定では、人は script で据え置きの記録を書けない。人が下流を読んで直さなくてよいと判断したときは、`verified` を記録すれば
基準時刻が進み、その下流は候補から外れる
（[基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](reference-time-from-generated-at-and-later-verified.md)）。

## 根拠

CLI と同じ形で書いておけば、CLI に置き換えたあとも、それまでの記録をそのまま読める。

## 棄却した代替案

### CLI に置き換えるまで、記録を使えないことを受け入れる

記録を残せることが、見直しの候補を必須の確認から外す条件である。mitodoke 自身の文書でも、この条件を満たす。

### エージェントが記録のファイルを直接書く

上流の `generated.at` を写し間違えると、記録が当たらない。形の誤りに気づく手段も、`sara-fresh` の読み取りだけになる。

### 設定ファイルを置いて、`keep` だけを CLI で実行する

CLI が mitodoke 自身の文書を読めることを確かめる作業が要り、script を CLI に置き換える作業の前倒しになる。

### 端末からの実行に限り、`sara-keep` に `human:` の値を許す

CLI に置き換えるときに捨てる script に、端末の判定を加えることになる。
