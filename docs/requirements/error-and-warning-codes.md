---
id: "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
type: requirement
name: "契約の違反と報告は E_MITODOKE_ と W_MITODOKE_ のコードで表す"
description: "契約の違反は E_MITODOKE_<契約名>、報告は W_MITODOKE_<契約名> のコードで表し、入力や環境の誤りには outturn の共通コードを使う。"
section: json-output
status: stable
derives_from:
  - "UC-9fe6f27f-f51e-4532-838b-e84a57fa7eac"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:02:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:43+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:14+09:00"
---
# 契約の違反と報告は E_MITODOKE_ と W_MITODOKE_ のコードで表す

## 仕様

契約の違反と報告は、ツール別のコードで表す。その実行で働く強さが失敗の指摘は
`E_MITODOKE_<契約名>`、報告の指摘は `W_MITODOKE_<契約名>` になる。同じ指摘は契約名を共通にし、
強さの設定で接頭辞だけが切り替わる。

その実行で指摘に働く強さは、その指摘がその実行の exit code を 0 でなくするかどうかで決まる。0 でなく
するなら失敗、しないなら報告である。失敗の指摘は `status` が `failed` の item の `error` に、報告の指摘は
`status` が `success` の item の `warnings` に置く。報告の指摘だけを持つ契約と文書の組も item にする。
`gap` の情報の節と到達率は、item にせず、`result.info` に置く。

入力や環境の誤り（exit code 2）には、outturn が定める共通コードのうち、その誤りの意味に当たるものを使う。
`check` の違反にも、`E_PRECONDITION` は使わない。

## 出典

根拠の決定は次の ADR が持つ。

- [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](../adr/tool-specific-error-and-warning-codes.md)
- [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](../adr/finding-strength-decided-by-nonzero-exit-code.md)
- [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](../adr/findings-as-failed-items-or-success-item-warnings-by-strength.md)
- [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](../adr/gap-info-sections-and-reach-in-result-info-not-items.md)
