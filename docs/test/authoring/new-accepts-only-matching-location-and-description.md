---
id: "TC-a5852368-03a3-48df-aa8b-8b64a36daa8a"
type: test_condition
name: "new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける"
description: "new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける"
technique: decision_table
status: stable
mitigates:
  - "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:09:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:21+09:00"
---

# new は型ごとの置き場所と合い、テスト系の item では設定にある区分のディレクトリにあり、description を持つ起票だけを受け付ける

## 検証のテーマ

`new` が、型ごとの置き場所と合い、`description` を持つ起票だけを受け付けることを確かめる。置き場所の照合は
[new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../../requirements/new-location-check.md) が、`description` の必須は
[OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する](../../requirements/constraints-on-top-of-okf.md) が定める。test_condition と
test_case では、置き場所が `docs/test/<区分>/` の形であり、その区分が設定にあることも条件になる。照合を通った置き場所の
ディレクトリが無ければ、ディレクトリを作って起票することも確かめる。拒んだ起票ではディレクトリを作らない。

拾う失敗の向きは、[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](../../risks/new-accepts-wrong-location-or-missing-description.md) のうち、次の 4 つの向きである。型ごとの置き場所と合わない置き場所への起票、
`docs/test/<区分>/` の形でない置き場所か設定に無い区分への起票、`description` の無い起票、拒んだ起票で置き場所のディレクトリを
作ることである。この risk は
`description` の無い起票を受け付ける向きで採点されている。`check` は既存の item の `description` の欠けを
違反にしないので、`new` が通した欠けはどの検査にも掛からない。

## テスト設計

規則は条件の組み合わせで起票するか拒むかが決まるので、decision_table を選んだ。条件は
[new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../../requirements/new-location-check.md) の置き場所の照合と区分の照合、[OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する](../../requirements/constraints-on-top-of-okf.md) が `new` に課す `description` の必須から取った。
区分の 2 つの条件は、型が test_condition か test_case のときだけ働く。そのためほかの型の規則では「-」にする。
置き場所のディレクトリがあるかの条件は、拒む規則のうち、置き場所が合わない規則と、照合を通ったあとに `description` で
拒む規則でディレクトリが無い場合を選ぶ。後者は区分の照合が働かないテスト系でない型の規則にして、拒む理由を
`description` の欠けだけにする。テスト系の型で `description` の欠けだけで拒む規則も別に置く。どちらも then に「ディレクトリを作って起票する」が無いことで、拒んだあとに
ディレクトリが残らないことを表す。ほかの拒む規則では「-」にする。ディレクトリを
作る規則は、型を問わず働くので、テスト系の型とほかの型の両方に置いた。
