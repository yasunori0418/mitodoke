---
id: "RISK-07fc00ef-b887-447d-bf9b-cca9cea321d9"
type: risk
name: "new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る"
description: "new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: authoring
status: stable
threatens:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
  - "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:48+09:00"
---
# new が書く item のファイル名・ID・frontmatter の値か、出す id: と file: の行を誤る

## リスク

`new` が、受け付けた起票で、誤った item のファイルか誤った出力の行を書く懸念である。失敗の向きは次の 11 個ある。

- [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md)
  が破れ、オプションの値を別のフィールドか relation に書くか、`=` の綴りと続く引数の綴りの片方で値を落とすか、リストのフィールドと
  relation に並べた値の一部を落とす
- 同じ要件が破れ、型の名前のハイフンの綴りか接頭辞の小文字で起票したときに、モデルの型の名前でない `type` を書く
- 同じ要件が破れ、`--name` の無い起票で、slug でない値を `name` に書く
- 同じ要件が破れ、`new` が書いた frontmatter を、`check` が frontmatter の形、OKF のキーの形と値、OKF に重ねる
  制約の違反にする
- 同じ要件が破れ、指定しなかった必須のフィールドに仮の値を書かないか、`type` のほかの値を二重引用符で囲まずに書くか、
  本文に `# <name>` のほかの行を書く
- [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md)
  が破れ、置き場所と slug から決まる名前でないファイルを書く
- 同じ要件が破れ、成功した起票のあとに、書いた item のファイルと作った置き場所のディレクトリのほかのファイルを残す
- [new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す](../requirements/new-prints-id-and-file.md)
  が破れ、採番した ID が型の ID の書式に従わないか、連番の書式の型で既存の item の最大の番号の次でない
- 同じ要件が破れ、`--id` で指定した ID と違う ID を書く
- 同じ要件が破れ、`id:` と `file:` の行を出さないか、この順で出さないか、2 行のほかの行を出す
- 同じ要件が破れ、`id:` の値が書いた item の frontmatter の `id` と食い違うか、`file:` の値が書いたファイルの
  パスと食い違う

最も重い向きは、任意のフィールドの値を落とす向きで、この risk はこの向きで採点する。`risk_exempt` や
`technique` のような任意のフィールドは、値が無くても `check` の構造の契約の違反にならないので、落とした値は
どの検査にも掛からずに残る。ほかの向きは、書いたファイルか出力の行を見れば分かる。

置き場所の照合、`description` の必須、slug の文字種、既にある出力先の拒否など、拒むべき起票を受け付ける向きは
[new が置き場所の不一致、設定に無い区分、description の無い起票を受け付ける](new-accepts-wrong-location-or-missing-description.md)
が持ち、`generated` の値の向きは
[new が generated.by の出どころの優先順位か、拒む値の判定を誤る](new-writes-wrong-provenance.md)
が持つ。

## 実現性

likelihood は medium とした。どちらの軸も、採点した任意のフィールドの値を落とす向きで見る。変わりやすさは高い。
受け付けるオプションはモデルのフィールドと relation から決まり、設定で独自のフィールドを足すたびに増える。値の綴りも、続く
引数と `=` の 2 つがある。見逃しやすさは低い。写した契約テストは、`--name`・`--description`・`--section` などの
値が frontmatter に入ることを、`=` の綴りを含めて確かめている。片方だけが高いときは medium とする読み替えの
規則に当てると medium になる。採点は、同じ `new` の書き込みを扱う
[new が generated.by の出どころの優先順位か、拒む値の判定を誤る](new-writes-wrong-provenance.md)
に合わせた。

impact は medium とした。誤った値やファイル名、余分なファイルは出荷物の誤動作だが、item を直すか起票し直せば
回復できる。書いたファイルは git の差分に残るので、取り消せる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
