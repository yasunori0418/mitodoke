---
id: "RISK-9ed4873c-9822-4f24-bcee-279cc363b2cf"
type: risk
name: "generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る"
description: "generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T13:50:41+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:51:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:02:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:31+09:00"
---
# generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る

## リスク

generated の更新漏れ（基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない item）の
判定を誤る懸念である。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md)
と
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../requirements/subcommand-set.md)
は、同じ規則で本文の範囲と基準のリビジョンが無い実行を定める。失敗の向きは次の 6 つある。

- `specification` と `specification_<言語>` の変更を本文に数えず、更新漏れを見逃す
- `test_condition` の対の JSON の変化（追加と削除、git が追跡していない JSON を含む）を本文に数えず、
  更新漏れを見逃す
- `name`・`description`・`status`・relation・OKF のキーの変更を本文に数え、余分に報告する
- 対の JSON のキーの順と空白だけの差や、中身が同じまま一緒に改名した JSON を本文の変更に数え、余分に報告する
- `generated.at` の表記だけを書き換えて同じ時刻を指すときに、`generated.at` が変わったとみなし、
  更新漏れを見逃す
- 基準のリビジョンを渡さない実行で、検査しなかったことを `check` と `fresh` の結果に記録しない

最も重い向きは、本文の変更を数えずに更新漏れを見逃す向きで、この risk はこの向きで採点する。見逃した
item は報告に出ないので、本文を変えたのに再確認を促さないまま下流が古い前提に立ち続ける。検査しなかった
ことを記録しない向きは、更新漏れが無いという誤った安心を与えるが、基準のリビジョンを渡せば見つかる。

## 実現性

likelihood は medium とした。変わりやすさは高い。本文に数える範囲、数えない frontmatter のキー、時刻の
表記の扱い、基準のリビジョンが無い実行と分岐が多く、`check` と `fresh` が同じ規則を使う。見逃しやすさも
高い。写した `dev/tests/sara-fresh.sh` は、本文を変えて `generated.at` を据え置いた item、frontmatter だけ・
H1 だけ・空白だけの変更、新規と削除と改名、未コミットの変更、merge-base との比較、`--base` が無ければ
節を出さないことを確かめているが、採点した向きのうち `specification` の変更は確かめていない。対の JSON は
中身の変化・追加・削除・キーの順と空白だけの差・配列の順の差・読めない JSON・Markdown と一緒にした改名・
未追跡の JSON を確かめている。時刻の表記
だけの書き換えと、検査しなかったことの記録も確かめていない。両方が高いときは high とする読み替えの規則に
当てると high になる。それでも medium としたのは、frontmatter の外の行の比較を契約テストが多くの場合で
確かめていて、`specification` はその比べる行に frontmatter のキーを加えるだけで、同じ確かめ方で足せる
ためである。

impact は medium とした。誤った更新漏れの報告は出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
