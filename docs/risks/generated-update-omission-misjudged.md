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
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:51:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:02:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:19:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T00:51:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:04+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:00+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:46+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:27+09:00"
---
# generated の更新漏れで、本文に数える範囲か、基準のリビジョンが無い実行の扱いを誤る

## リスク

generated の更新漏れ（基準のリビジョンとの差分で本文が変わったのに `generated.at` が変わっていない item）の
判定を誤る懸念である。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md)
と
[サブコマンドは init・new・gap・fresh・index・matrix・model・verify・keep・export・check とする](../requirements/subcommand-set.md)
は、同じ規則で本文の範囲と基準のリビジョンが無い実行を定める。失敗の向きは次の 12 ある。

- `test_condition` の対の JSON の変化（追加と削除、git が追跡していない JSON を含む）を本文に数えず、
  更新漏れを見逃す
- `name`・`description`・`status`・relation・OKF のキーの変更を本文に数え、余分に報告する
- 対の JSON のキーの順と空白だけの差や、中身が同じまま一緒に改名した JSON を本文の変更に数え、余分に報告する
- `generated.at` の表記だけを書き換えて同じ時刻を指すときに、`generated.at` が変わったとみなし、
  更新漏れを見逃す
- 基準のリビジョンを渡さない実行で、検査しなかったことを `check` と `fresh` の結果に記録しない
- 新しく足した item か削除した item を挙げ、余分に報告する
- 改名した item を base にある同じ ID の item で見つけずに新しく足した item として外し、更新漏れを見逃す
- コードフェンスの中の `# ` で始まる行を H1 の行として比較から除き、更新漏れを見逃す
- 設定に書いた行の先頭の文字列を、コードフェンスの中の行に当てないか、行頭の空白を除いた行と比べ、更新漏れを見逃すか余分に
  報告する
- 作業ツリーの側の読めない対の JSON を、`check` が更新漏れとしても報告し、1 つの誤りを 2 件にする
- 基準の側の読めない対の JSON や item を、文書の違反として報告するか、「変わった」か「変わっていない」とみなして続け、比べて
  いないことを知らせない
- 欠けたグラフで基準のリビジョンを渡した `check` が、解決できないか merge-base の無いリビジョンを見逃すか、更新漏れを
  検査しなかったことを記録しない

最も重い向きは、本文の変更を数えずに更新漏れを見逃す向きで、この risk はこの向きで採点する。見逃した
item は報告に出ないので、本文を変えたのに再確認を促さないまま下流が古い前提に立ち続ける。検査しなかった
ことを記録しない向きは、更新漏れが無いという誤った安心を与えるが、基準のリビジョンを渡せば見つかる。

## 実現性

likelihood は medium とした。変わりやすさは高い。本文に数える範囲、数えない frontmatter のキー、時刻の
表記の扱い、基準のリビジョンが無い実行と分岐が多く、`check` と `fresh` が同じ規則を使う。写した
`dev/tests/sara-fresh.sh` は、本文を変えて `generated.at` を据え置いた item、frontmatter だけ・H1 だけ・
空白だけの変更、コードフェンスの中の `# ` の行だけの変更、新規と削除と改名（作業ツリーで動かしただけの改名を含む）、未コミットの変更、merge-base との比較、`--base` が無ければ節を出さない
ことを確かめている。対の JSON は中身の変化・追加・削除・キーの順と空白だけの差・配列の順の差・読めない
JSON・Markdown と一緒にした改名・未追跡の JSON を確かめている。採点に使う向き（本文の変更を数えずに
更新漏れを見逃す）は、frontmatter の外の行と対の JSON について契約テストが確かめていて、見逃しやすさは
高くない。確かめていないのは、時刻の表記だけの書き換え、検査しなかったことの記録、
設定に書いた文字列の当て方、読めないものが基準の側か作業ツリーの側かの区別、欠けたグラフでの基準のリビジョンの扱いで、
設定に書いた文字列の当て方のほかは採点に使う向きではない。この文字列は、設定に書いた製品だけに働く。

impact は medium とした。誤った更新漏れの報告は出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
