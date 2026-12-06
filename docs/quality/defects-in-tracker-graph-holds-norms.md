---
id: "QA-87b7776a-9ece-42ac-9a56-78daacb42217"
type: quality
name: "欠陥はトラッカーが持ちドキュメントグラフは規範のみを持つ。起票は分類語彙を経由する"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:53:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:13:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:50:38+09:00"
---
# 欠陥はトラッカーが持ちドキュメントグラフは規範のみを持つ。起票は分類語彙を経由する

## 仕様

グラフが持つのは「そうあるべき姿」であり、欠陥は「起きた出来事」になる。両者を同じ場所に
置くと、規範の集合に時系列の記録が紛れ、規範だけを読みたい参照が汚れる。所在をトラッカーと
グラフで分ける。

**参照を片方向にする**のが要点になる。トラッカー側から遡及先の item を名指しするのは追跡に
必要だが、item 側から欠陥へ張り返すと、規範の文書が個々の出来事の履歴を抱え込み、欠陥が
解決した後も残る。グラフは規範だけを持つという性質が、参照の向きで守られる。

**クローズ前のフィードバック**を規範に含めるのは、欠陥を直すだけでは分析が更新されないため。
その欠陥をより早く捕まえられたはずの分析の欠落を毎回問い、欠けていた item を足すことで、
リスクとテストの分析が最初に書いた時点のまま固まるのを防ぐ。

**フィードバックを受けた読み直し**も同じ考えによる。利用者のフィードバックは出来事なのでグラフの外に置き、
そこから得た教訓だけを上流に戻す。フィードバックが関わる `solution` と `use_case` を
[確認の問い](../ubiquitous-language/review-question.md)で読み直し、方向性や要求がずれていれば直す。
読み直した事実は人の確認として記録する。

起票時の分類は、未分類の issue が滞留するのを防ぐために求める。**強制できる面では強制し、
できない面では運用規範として求める**という二段になるのは、起票の使い方によってトラッカーが介入
できる度合いが違うため。フォームを経由する使い方は未分類の起票を提供しない形にでき、コマンド
経由の起票はそうできない。後者を理由に前者の強制を緩めることはしない。

欠陥をクローズするときは、欠陥を起票した時点で既にあった risk か test_condition に辿れたかを、固定した語彙で
記録する。

クローズ時に既存の risk か test_condition に辿れたかを記録するのは、リスク分析が欠陥を
どれだけ予見できていたかを後から数えるため。判定は欠陥を起票した時点の状態で行う。クローズ前の
フィードバックで item を足した後の状態で判定すると、足した欠陥も辿れたことになり、予見できていた
欠陥と区別できない。

語彙の具体（ラベル名と各ラベルの意味）・欠陥 issue に書く項目の様式・トラッカーの操作手順は
本 item の規範に含めない。`docs/agents/triage-labels.md` と `docs/agents/issue-tracker.md` が
持つ。規範がグラフ側だけに置かれることの裏返しの規範は
[規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ](normative-items-placement-and-authoring.md) が持つ。

## 出典

根拠の決定は次の ADR が持つ。

- [欠陥はグラフに置かず GitHub Issues で管理する](../adr/defects-in-github-issues.md)
- [欠陥 issue のクローズ時にテスト系 item の欠落を追補する](../adr/defect-close-backfills-risks.md)
- [欠陥とフィードバックから学んだことを上流の item へ追補する](../adr/defect-and-feedback-backfill-upstream.md)
- [欠陥を既存の RISK / TC に辿れたかで分類して数える](../adr/defects-classified-by-risk-foresight.md)

この item は [layat の同じ slug の item](https://github.com/yasunori0418/layat/blob/97ec53ae73d8f609e7a7c53feeb1baf6909fd76d/docs/quality/defects-in-tracker-graph-holds-norms.md) を写し、製品の形態に依らない文面に
直したもの。layat での運用の経緯は、原本の出典が持つ。
