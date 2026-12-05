---
id: "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
type: requirement
name: "level の導出表は設定で変えられ、設定が無ければ既定の表を使う"
description: "risk の level を採点の軸の値の組から導く表は設定で変えられ、設定で採点の軸を追加でき、設定に無ければ既定の表を使い、値の集合は low・medium・high に固定する。"
specification: |
  The `level` of a risk SHALL be the level that the derivation table gives for the values of
  the risk's scoring axes. The built-in scoring axes SHALL be `likelihood` and `impact`, and
  the configuration file SHALL NOT remove them. The configuration file SHALL be able to add a
  custom field of the `risk` type as a scoring axis. The set of values of every scoring axis
  and of `level` SHALL be low, medium and high, and SHALL NOT be changed by the configuration
  file. The derivation table SHALL name its scoring axes and SHALL map each combination of the
  values of all scoring axes to a `level` exactly once. The scoring axes that the derivation
  table names SHALL be distinct from each other. mitodoke SHALL use the derivation
  table that the configuration file defines, and SHALL use the default table when the
  configuration file defines none. A configuration file that adds a scoring axis SHALL define
  a derivation table. The default table SHALL be the table of the norm
  [risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md),
  which maps each of the nine combinations of `likelihood` and `impact` to a `level`. mitodoke
  SHALL reject a configuration that violates these rules, including a derivation table that
  names the same scoring axis more than once, as an invalid configuration with exit code 2.
specification_ja: |
  risk の `level` は、導出表がその risk の採点の軸の値の組に対応させる値でなければならない。
  組み込みの採点の軸は `likelihood` と `impact` でなければならず、設定ファイルはこれらを外して
  はならない。設定ファイルは、`risk` の型の独自のフィールドを採点の軸として追加できなければ
  ならない。すべての採点の軸と `level` の値の集合は low・medium・high でなければならず、設定
  ファイルで変えてはならない。導出表は、採点の軸の名前を持たなければならず、すべての採点の軸の
  値の組のそれぞれを、ちょうど 1 回ずつ `level` に対応させなければならない。導出表が名指す採点の
  軸は、互いに異なるものでなければならない。mitodoke は、設定
  ファイルが定める導出表を使わなければならず、設定ファイルが導出表を定めていなければ既定の表を
  使わなければならない。採点の軸を追加する設定ファイルは、導出表を定めなければならない。既定の
  表は、規範
  [risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md)
  の表で、`likelihood` と `impact` の 9 通りの組のそれぞれを `level` に対応させるものでなければ
  ならない。mitodoke は、これらを破る設定を、同じ採点の軸を 2 回以上名指す導出表を含めて、不正な
  設定として exit code 2 で拒まなければならない。
section: model-config
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:58:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:00:01+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:27:53+09:00"
---
# level の導出表は設定で変えられ、設定が無ければ既定の表を使う

## 仕様

risk の `level` は、導出表がその risk の採点の軸の値の組に対応させる値と一致させる。導出表には
設定ファイルの表を使う。

- 組み込みの採点の軸は `likelihood` と `impact` で、設定ファイルでは外せない
- 設定ファイルは、`risk` の型の独自のフィールドを採点の軸として追加できる
- すべての採点の軸と `level` の値の集合（low・medium・high）は固定し、設定ファイルでは変えられない
- 導出表は採点の軸の名前を持ち、すべての採点の軸の値の組のそれぞれを、ちょうど 1 回ずつ `level` に
  対応させる
- 導出表が名指す採点の軸は、互いに異なる。同じ軸を 2 回以上名指す導出表は不正な設定である
- 設定ファイルに導出表が無ければ、既定の表を使う。既定の表は、
  [risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md)
  の表で、`likelihood` と `impact` がそれぞれ low・medium・high の 9 通りの組に `level` を対応させる
- 採点の軸を追加する設定ファイルは、導出表を定めなければならない。既定の表は追加した軸の組を覆えない

これらを破る設定は、不正な設定として exit code 2 で拒む。

## 出典

根拠の決定は次の ADR が持つ。

- [level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う](../adr/risk-matrix-configurable-with-default.md)
- [適用先の製品が risk の採点の軸を追加できるようにする](../adr/risk-score-axes-added-by-product.md)
- [採点の軸と level の値を low・medium・high に固定する](../adr/risk-score-values-fixed-to-three.md)
- [level をすべての採点の軸の値の組を並べた 1 つの表で導く](../adr/risk-level-from-all-axis-combinations.md)
- [導出表が名指す採点の軸は互いに異なるものに限り、重複する導出表を拒む](../adr/risk-matrix-axes-named-once.md)
