---
id: "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
type: requirement
name: "level の導出表は設定で変えられ、設定が無ければ既定の表を使う"
description: "risk の level を採点の軸の値の組から導く表は設定で変えられ、設定で採点の軸を追加でき、設定に無ければ既定の表を使い、値の集合は low・medium・high に固定する。"
section: model-config
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:00:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-18T21:30:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:26+09:00"
---
# level の導出表は設定で変えられ、設定が無ければ既定の表を使う

## 仕様

risk の `level` は、導出表がその risk の採点の軸の値の組に対応させる値と一致させる。導出表には
設定ファイルの表を使う。導出表が名指す追加の軸の値を持たない risk は、`level` を導けないので、導出表と合わない `level` と同じく、
構造の契約の「risk の `level` の導出」の違反にする。

- 組み込みの採点の軸は `likelihood` と `impact` で、設定ファイルでは外せない
- 設定ファイルは、`risk` の型の独自のフィールドを採点の軸として追加できる
- すべての採点の軸と `level` の値の集合（low・medium・high）は固定し、設定ファイルでは変えられない
- 導出表は採点の軸の名前を持ち、すべての採点の軸の値の組のそれぞれを、ちょうど 1 回ずつ `level` に
  対応させる
- 導出表が名指す採点の軸は、互いに異なる。同じ軸を 2 回以上名指す導出表は不正な設定である
- `level` は軸として名指せない
- 導出表の 1 行は、軸の値を軸の順に並べ、最後に `level` の値を置く。値の数が軸の数より 1 多くない行を持つ導出表は不正な
  設定である
- 設定ファイルに導出表が無ければ、既定の表を使う。既定の表は、
  [risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md)
  の表で、`likelihood` と `impact` がそれぞれ low・medium・high の 9 通りの組に `level` を対応させる
- 採点の軸の追加は、導出表が `risk` の独自のフィールドを軸として名指すことで宣言する。名指すフィールドの値の
  集合が low・medium・high でない設定は不正な設定である

これらを破る設定は、不正な設定として exit code 2 で拒む。

## 出典

根拠の決定は次の ADR が持つ。

- [level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う](../adr/risk-matrix-configurable-with-default.md)
- [適用先の製品が risk の採点の軸を追加できるようにする](../adr/risk-score-axes-added-by-product.md)
- [採点の軸と level の値を low・medium・high に固定する](../adr/risk-score-values-fixed-to-three.md)
- [level をすべての採点の軸の値の組を並べた 1 つの表で導く](../adr/risk-level-from-all-axis-combinations.md)
- [導出表が名指す採点の軸は互いに異なるものに限り、重複する導出表を拒む](../adr/risk-matrix-axes-named-once.md)
- [導出表は軸の名前の列と値の組の行で書き、表が risk の独自のフィールドを名指すことを軸の追加の宣言にする](../adr/risk-matrix-axes-declared-by-naming-in-table.md)
- [追加した採点の軸の値を持たない risk を、level の導出の違反にする](../adr/risk-without-added-axis-value-violates-level-derivation.md)
- [どの入力にも共通する拒む規則を設定ファイルの要件にまとめ、1 つの入力に固有の規則はその入力の要件に書く](../adr/input-independent-rejections-held-by-config-file-requirement.md)
