---
id: "RISK-6dc9612e-725d-4531-91f8-e915194ea1dd"
type: risk
name: "new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける"
description: "new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける"
likelihood: low
impact: medium
level: low
quality_characteristic: functional_suitability
section: authoring
status: stable
threatens:
  - "REQ-a69171a6-7587-4d92-8fce-1cf84d62b36f"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
  - "REQ-69e3ce56-c0ac-4f84-8c08-072bbaf494e8"
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:14+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:50:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:51+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:06+09:00"
---
# new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける

## リスク

`new` が拒むべき起票を受け付けるか、拒んだ起票でディレクトリを残す懸念である。失敗の向きは次の 14 個ある。

- [new は引数の置き場所を型ごとの置き場所と比べ、合わなければ起票を拒む](../requirements/new-location-check.md)
  が破れ、型ごとの置き場所と合わない置き場所に起票する
- 同じ要件が破れ、test_condition と test_case を `docs/test/<区分>/` の形でない置き場所か、設定に無い区分に
  起票する
- 同じ要件が破れ、設定に置き場所を持たない独自の型の item を、走査の範囲の外か、ほかの型の置き場所か `docs/test` の下に起票する
- 同じ要件が破れ、拒んだ起票で置き場所のディレクトリを作る
- [OKF の定義に重ねて 5 つの制約を持つ](../requirements/constraints-on-top-of-okf.md)
  が `new` に課す制約が破れ、`description` の無い起票を受け付ける
- [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md)
  が破れ、置き場所に既にある item のファイルを上書きする
- 同じ要件が破れ、英小文字・数字・ハイフンのほかの文字を含む slug、空の slug かハイフンで始まる slug で起票し、置き場所の外か意図しない
  名前のファイルを書く
- 同じ要件が破れ、slug `index` で起票し、生成物の `index.md` と同じ名前のファイルを書く
- [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む](../requirements/new-requires-section-stale-after-quality-characteristic.md)
  が破れ、`section` を持つ型で `section` の無い起票を受け付ける
- 同じ要件が破れ、`solution` で `stale_after` の無い起票を受け付ける
- 同じ要件が破れ、`risk` で `quality_characteristic` の無い起票を受け付ける
- 同じ要件が破れ、必須で仮の値を持たないほかのフィールドの無い起票を受け付ける
- [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md)
  が破れ、型に無いフィールドか relation のオプション、下流の向きの relation のオプション、値が 1 つのオプションの 2 回の指定、
  使えない値（ID の形でない参照の値を含む）を持つ起票を受け付ける
- [new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../requirements/new-prints-id-and-file.md)
  が破れ、ほかのファイルが既に持つ ID で起票する

最も重い向きは、`description` の無い起票を受け付ける向きで、この risk はこの向きで採点する。既にある出力先を
上書きする向きは、未コミットの item の中身を失いうるが、この採点はその向きを含めて見直していない。`check` は
既存の item の `description` の欠けを違反にしないので、`new` が通すと、欠けはどの検査にも掛からずに残る。
置き場所の不一致と設定に無い区分は、`check` が型と置き場所の一致を構造の契約として確かめるので、CI で
見つかる。`check` がこの一致を見逃す懸念は
[check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](structural-violation-passes-check.md)
が持つ。

## 実現性

likelihood は low とした。どちらの軸も、採点した `description` の拒否の向きで見る。変わりやすさは低い。
規則は `description` の有無を見る 1 つの分岐で、`check` は既存の item の欠けを違反にしないので、`new`
だけが使う。見逃しやすさも低い。写した `dev/tests/sara-new.sh` は、`description` の無い起票を拒むことを
確かめている。

軽い向きの置き場所と区分の照合は、型ごとの置き場所の表を `check` の型と置き場所の一致と共有する。写した
`dev/scripts/sara-new.sh` は置き場所を照合せずに、無い置き場所のディレクトリを作って起票するので、契約テストは
この照合を確かめていない。要件が作るのは、照合を通った置き場所のディレクトリだけである。`new` が見逃しても
`check` が見つけるという前提は要件が求める振る舞いに依るもので、`check` の側もまだ契約テストで確かめていない。

impact は medium とした。誤った置き場所の item や `description` の無い item は出荷物の誤動作だが、
ファイルを動かすか `description` を書き足せば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
