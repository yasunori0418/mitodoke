---
id: "TC-f1d6277c-72ad-4437-827e-da218f1312d1"
type: test_condition
name: "生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される"
description: "生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される"
status: stable
mitigates:
  - "RISK-689ed16a-0747-45cd-b949-0410efcc0a83"
  - "RISK-20b9b69f-34cb-4509-a8aa-ff856889c323"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:25:50+09:00"
---

# 生成したモデルが risk の section に許す値は設定の区分の一覧と一致し、一覧に無い section の値を持つ risk は誤りとして報告される

## 検証のテーマ

生成したモデルが risk の `section` に許す値が設定の区分の一覧と一致し、一覧に無い `section` の値を持つ risk が
誤りとして報告されることを確かめる。
[テストの区分は設定で決め、置き場所・risk の section・index の見出しを導く](../../requirements/test-categories-from-config.md)
が、risk の `section` の値を区分の一覧から導くと定める。

拾う失敗の向きは次の 2 つで、どちらも「`section` に許す値は区分の一覧と同じ」という 1 つの不変条件に当たる。

- [設定から生成した model.yaml と sara.toml が設定や組み込みの定義と食い違うか、--check が差分を見逃す](../../risks/generated-model-diverges-from-config.md):
  risk の `section` の値を区分の一覧と違えて生成する
- [不正な設定を受け付け、誤った前提で検査する](../../risks/invalid-config-accepted.md): 区分の一覧と risk の
  `section` の値が食い違う

要件は、区分の一覧そのものの誤りの形（重複、空の一覧、ディレクトリの名前に使えない値など）を定めていない。
一覧に無い `section` の値を持つ risk を、設定の誤りと item の構造の契約の違反のどちらとして報告するかも
決めていないので、この test_condition は報告の種類を問わず、誤りとして報告されることだけを確かめる。
