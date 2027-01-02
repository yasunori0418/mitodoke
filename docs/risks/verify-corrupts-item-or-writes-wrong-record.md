---
id: "RISK-4a3f5500-55ca-4930-9bc9-34bfa416b055"
type: risk
name: "verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く"
description: "verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く"
likelihood: medium
impact: high
level: high
quality_characteristic: reliability
section: freshness
status: stable
threatens:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T13:42:41+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:01:41+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:14+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:22:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:55+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:22+09:00"
---
# verify が frontmatter を壊すか、不正な識別子や誤った item に確認を書く

## リスク

`verify` が人の確認を書き込むときに、item を壊すか誤った記録を残す懸念である。失敗の向きは次の 4 つある。

- [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
  の記録で、`verified` に要素を足すか、同じ人の要素の `at` を書き換えるときに、既存の要素やほかのキーを消すか、
  書き換える要素を誤るか、`generated` を変えるか、frontmatter を YAML として読めない形にする。書き足せない形の
  `verified` を拒まずに書く向きを含む
- [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](../requirements/human-id-command.md)
  が破れ、空・複数行・`"`・`\` を含む出力や、失敗したコマンドの出力を `human:<id>` に書く
- [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
  の対話で、人が確認した item と別の item に確認を書く。
  [verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
  の `<item>` の解決を誤って別の item に確認を書く向きと、同じ要件のオプションの併用か、
  [サブコマンドは init・new・gap・fresh・index・matrix・model・verify・export・check とする](../requirements/subcommand-set.md)
  の引数の形の誤りを、拒まずに記録する向きを含む
- [verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
  の対話か、[verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
  の item を渡した実行が破れ、記録した item を、記録と別の変更を含めてコミットするか、記録したのに
  コミットしないまま終わる。中断を選んだとき、割り込みで中断したとき、対話を始めたあとに失敗したときに、
  そこまでの記録をコミットしない向きと、コミットに失敗したときに、対話で記録を捨てるか、item を渡した実行で
  元の内容に戻さない向きを含む

最も重い向きは、人が確認していない item に確認を書く向きで、この risk はこの向きで採点する。書かれた
`human:` の要素は本物の人の確認と見分けが付かないので、誤りは表に出ない。人が打ち間違えた `<item>` が別の item を指すと、
その item にそのまま記録する。この弱い点は受け入れていて、失敗の向きに数えない。端末からでない実行が確認を書く
懸念は
[端末からの実行でないのに、人の確認や human: の generated.by を書く](human-record-written-without-terminal.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。採点した向きでは、確認を書く item が、対話で選んだ枝の
item ごとに記録するか飛ばすかで決まり、`<item>` を渡した実行では引数の解決で決まるので、2 つの経路で決め方が分かれる。
見逃しやすさも高い。いまは、`verify` の受け入れテストが 2 つの経路のどちらも確かめている。対話では、
「記録する」を選んだ item にだけ確認を書き、飛ばした item と表示していない item には何も書かないことを、
`<item>` を渡した実行では、ID とパスが指す item にだけ書き、決まらない指し方と、引数の形やオプションの併用の
誤りを拒むことを確かめている。両方が高いときは high とする読み替えの規則に当てると
high になる。それでも medium としたのは、item を決めたあとの書き込みは 2 つの経路で同じで、決めた item
だけに書くことを対話の経路で確かめた確かめ方を、指定の経路にもそのまま写せるためである。

ほかの向きも、同じ受け入れテストが確かめている。書き込みでは、同じ人の最後の要素の `at` だけを書き換え、
無ければ要素を 1 つ足して、ほかの要素と後ろのキーを保つことと、書き足せない形の `verified` を拒むことを確かめている。
識別子では、不正な出力でも、コマンドの失敗でも、何も書かないことを確かめている。コミットでは、2 つの経路のどちらでも、
記録した item のファイルだけをコミットし、確認の対象のファイルに未コミットの変更があれば表示の前に拒むことを確かめている。
対話では、記録の順にファイルごとにコミットすること、中断・割り込み・ビューアかエディタの失敗でも
そこまでの記録をコミットすること、コミットに失敗した記録を残すことを、`<item>` を渡した実行では、コミットに
失敗したファイルを元の内容に戻すことを確かめている。

impact は high とした。人が確認していない item への確認は、後から見つけても本物の確認と区別して
取り除けず、再実行では回復できない。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
