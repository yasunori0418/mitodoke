---
id: "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
type: risk
name: "設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す"
description: "設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: config-model
status: stable
threatens:
  - "REQ-76368939-a62b-47cb-b334-8bd7d7ee8389"
  - "REQ-01efc4d0-bec2-44d7-8592-0f7adc81a236"
  - "REQ-f319e7d0-8a0b-4c3f-92fc-b855e7e90652"
  - "REQ-ade865fa-90ea-43c3-b504-4566bb9582ae"
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:57+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:58:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:41:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:40+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:33:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:05+09:00"
---
# 設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す

## リスク

`model` が設定ファイルから生成する `model.yaml` と `sara.toml` が、設定や組み込みの定義と食い違う懸念である。
[model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../requirements/model-and-sara-toml-generated-from-config.md)
が生成と差分の確かめを求め、生成物が何を含むかを次の要件が定める。失敗の向きは次のものがある。

- [組み込みの型は 12 型で、すべて必須とする](../requirements/twelve-builtin-types.md): 生成したモデルから組み込みの型が欠ける
- [組み込みの relation は上流の 8 つと peer の 3 つとし、保証する連鎖は requirement → risk → test_condition → test_case とする](../requirements/builtin-relations-and-guaranteed-chain.md):
  relation の張り元と張り先の型を誤るか、design を連鎖の必須の中継点にする
- [用語の別言語の名前のフィールドは設定で選んだ言語から生成する](../requirements/term-name-languages.md):
  設定で選んだ言語の `name_<言語>` を生成しない
- [テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../requirements/test-categories-from-config.md):
  risk の `section` の値を区分の一覧と違えて生成する
- [model.yaml と sara.toml は設定ファイルから生成し、生成物との差分を確かめる](../requirements/model-and-sara-toml-generated-from-config.md):
  生成した sara.toml の `model_schema` が生成した model.yaml を指さないか、`repositories.paths` が走査の範囲と
  食い違うか、`validation` の設定で、既定の強さのもとの `sara check` の合否が `check` の構造の契約「`sara check`」の合否と
  食い違うか、これら 3 つ以外の設定を持つか、生成した model.yaml が型ごとの `section` に設定と違う値を許す
- `model --check` が、コミットした生成物と生成し直した結果の差分を見逃す
- `--check` の無い `model` が、加えていない変更を `changes[]` で報告する
- ドキュメントグラフを読むサブコマンドが、設定から組み立てたモデルでなくコミットした model.yaml を読み、設定と食い違う
  モデルで item を読む

最も重い向きは、`--check` が差分を見逃し、設定と食い違うモデルで検査が続く向きで、この risk はこの向きで
採点する。食い違うモデルでも sara は読み込めるので、誤りは検査の結果がずれる形でしか表に出ない。設定が
組み込みの定義を変えられてしまう懸念は
[設定が組み込みの型・relation・フィールドや、likelihood・impact・level の値の集合を削除または変更できる](config-alters-builtin-definitions.md)
が持ち、この risk は生成の誤りと、設定と食い違うモデルで item を読む誤りだけを持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。生成物は 12 の型、11 の relation とその張り元と張り先、
言語ごとのフィールド、区分の一覧から導く値と、sara.toml の 3 つの設定を含み、分岐が多い。見逃しやすさは
低い。モデルの生成のモジュールの単体のテストが、型の一覧、relation の張り元と張り先、言語と区分から導く値、sara.toml の
中身を確かめている。組み込みの型の属性とフィールドの値は、代表だけを確かめている。`--check` が 2 つの生成物の差分と欠けを
報告することと、`--check` の無い `model` が書いたファイルだけを `changes[]` で報告することは、`model` の受け入れテストが
確かめている。
`sara check` と `check` の合否の一致は、`check` がまだ無いので確かめていない。

impact は medium とした。食い違うモデルでの検査は出荷物の誤動作だが、生成を直して生成し直せば回復できる。
