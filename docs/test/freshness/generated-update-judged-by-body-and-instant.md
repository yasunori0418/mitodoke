---
id: "TC-888bce98-ad23-4b7b-9509-bef05821c91e"
type: test_condition
name: "generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる"
description: "generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる"
technique: decision_table
status: stable
mitigates:
  - "RISK-9ed4873c-9822-4f24-bcee-279cc363b2cf"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:36+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:57:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:09+09:00"
---
# generated の更新漏れは、本文に数える範囲が変わり generated.at が時刻として変わっていない item だけを挙げる

## 検証のテーマ

generated の更新漏れの判定が、基準のリビジョンとの差分で本文に数える範囲が変わり、かつ `generated.at` が
時刻として変わっていない item だけを挙げることを確かめる。本文に数える範囲は、
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
と
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../../requirements/subcommand-set.md)
の generated の更新漏れの規則に従う。

拾う失敗の向きは、
[generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る](../../risks/generated-update-omission-misjudged.md)
の 1〜4 つめと 6〜11 つめで、対の JSON の変化を数えずに見逃す向き、frontmatter のキーや対の
JSON の書式だけの差を数えて余分に報告する向き、`generated.at` の表記だけの書き換えを変更とみなして見逃す
向き、新しく足した item か削除した item を挙げて余分に報告する向き、改名した item を新しく足した item として
外して見逃す向き、コードフェンスの中の `# ` の行を
H1 として除いて見逃す向き、設定に書いた行の先頭の文字列の当て方を誤る向き、作業ツリーの側の読めない対の JSON を更新漏れとしても
報告する向き、基準の側の読めないものを文書の違反にするか、比べたものとして続ける向きである。risk は本文の変更を数えずに見逃す向きで採点している。どれも更新漏れの定義という同じ規則を
確かめるので、1 本にまとめた。

## テスト設計

技法はデシジョンテーブルにする。挙げるかは、本文に数える箇所のどれが変わったかと、`generated.at` が時刻
として変わったかの組で決まる。本文に数える箇所は 2 つの条件に分け、どれか 1 つが Y で `generated.at` が
変わっていなければ挙げる。新しく足した item と削除した item は、比べるのに要るものを読めないときを除き、ほかの条件に
依らず挙げない。frontmatter の外の行が変わっても、変わった行が比較から除く行だけなら挙げない。
読めないものは、作業ツリーの側と基準の側で結果が違うので、2 つの条件に分ける。作業ツリーの側の対の JSON を読めないときは、
`check` が構造の契約の違反だけを出し、`fresh` は exit code 2 で終わる。基準の側を読めないときは、作業ツリーの側に依らず、
`check` も `fresh` も exit code 2 で終わる。

条件と規則は、両方の要件の generated の更新漏れの段落から取った。各規則の中で test_case を選ぶときの
内訳は次のとおりとする。

- frontmatter の外の行: 除く行に当たらない本文の行の変更。設定の一覧に無い先頭の文字列で始まる行の変更
  （一覧が既定の空のときを含む）と、除く行と除かない行が混ざった変更も選ぶ。コードフェンスの中の `# ` で
  始まる行だけの変更と、設定に書いた文字列の前に空白のある行の変更も選ぶ
- 変わった行が除く行だけ: 固定で除く `# ` で始まる H1 の行と空白だけの差の変更と、設定に書いた行の先頭の
  文字列で始まる行の変更。閉じたコードフェンスの後ろの H1 の変更と、コードフェンスの中にある、設定に書いた文字列で
  始まる行の変更も選ぶ
- 対の JSON: 中身の変化、追加、削除、git が追跡していない JSON、配列の順の差
- 2 つの条件がどちらも N の変更: `name`・`description`・`status`・relation・OKF のキーの変更、対の JSON の
  キーの順と空白だけの差、中身が同じまま `test_condition` と一緒に改名した対の JSON
- `generated.at` の表記だけを書き換えて同じ時刻を指すものは、「時刻として変わった」を N とする
- 作業ツリーの側の対の JSON を読めない: 要件が挙げる種類の対の JSON（git の差分に出て、基準の側と作業ツリーの側の中身がバイト列として違うもの、
  改名した `test_condition` のもの、base に無く作業ツリーにあるもの）をそれぞれ選ぶ。`check` では、同じ `test_condition` の Markdown の本文も変えて
  `generated.at` を据え置き、更新漏れの指摘が出ないことと、ほかの item の更新漏れは挙がることを見る
- 基準の側を読めない: 対の JSON、item の frontmatter、`generated.at` のそれぞれと、旧パスを探す ID が基準の側で 2 つのファイルに
  あるものを選ぶ。対の JSON は、作業ツリーの側も読めないものも選ぶ。`check` では、強さを報告に下げた設定でも exit code 2 で終わることを見る
- 新しく足した item か削除した item: 新しく足した item と削除した item をそれぞれ選ぶ
- 改名した item は、base にある同じ ID の item の旧パスと比べる。コミットした改名と、作業ツリーで動かしただけで
  git が追跡していない改名を、本文に数える箇所が変わり `generated.at` が変わっていない「挙げる」規則で選ぶ。本文の大半を書き換えて
  コミットした改名も選ぶ。
  base に同じ ID の item が無いものは、新しく足した item の規則で選ぶ
