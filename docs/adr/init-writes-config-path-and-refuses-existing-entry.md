---
id: "ADR-79e382f5-1172-41d8-acf0-975bf2ea7c2c"
type: adr
name: "init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む"
description: "init は引数を持たず、作業ディレクトリの mitodoke.yaml か --config で指したパスに書き、書く先にファイル・ディレクトリ・シンボリックリンクがあれば何も書かずに exit code 2 の E_PRECONDITION で拒み、拒んだ初期化をこの共通コードの原因に加える。"
section: commands
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-ba6cb998-94a0-4806-bd9a-db9a83484991"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
supersedes:
  - "ADR-389f3678-962c-4912-93a3-11f980c65a7f"
references:
  - "ADR-5179a0ee-8c54-45b8-b8eb-75aec3274697"
  - "ADR-76779bbf-4740-4036-82cc-e882499d3a22"
  - "ADR-ece53521-d8e1-4175-8864-3fc751b022d1"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:18+09:00"
---
# init は --config で指したパスか作業ディレクトリの mitodoke.yaml に書き、書く先に何かあれば E_PRECONDITION で拒む

- ステータス: stable
- 日付: 2026-12-15
- 関連: [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](common-codes-per-cause-with-own-rule-rejections-as-precondition.md), [設定ファイルは --config を省いたときは作業ディレクトリのものだけを読み、上のディレクトリへは探さない](config-read-only-from-working-directory-without-config-option.md), [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

`init` は既存の `mitodoke.yaml` を上書きせずに拒むと決めている。exit code 2 の誤りには、原因ごとに outturn の共通コードを置くと決めていて、`E_PRECONDITION` の原因は「拒んだ起票と記録」である。`--config` は共通のオプションで、設定を読むサブコマンドは指したパスを読む。`init` の書く先、拒む対象、共通コードは決まっていなかった。

## 決定

`init` は引数を持たない。

- 書く先は作業ディレクトリの `mitodoke.yaml` にし、`--config <path>` を付けたときはそのパスにする
- 書く先にファイル・ディレクトリ・シンボリックリンク（指す先の無いものを含む）のどれかがあれば、何も書かずに exit code 2 で拒む。共通コードは `E_PRECONDITION` にし、この共通コードの原因に「拒んだ初期化」を加える
- 書いた `mitodoke.yaml` を `add` の item にする。設定ファイルを読まないので、トップレベルの `info` に `configFile` を記録しない

## 根拠

`--config` を書く先にすれば、作ったファイルを、同じ `--config` を付けたほかのサブコマンドがそのまま読める。拒むときは、引数にも設定にも誤りが無く、満たされていないのは「まだファイルが無い」という実行の前提である。

## 棄却した代替案

### `init` では `--config` を引数の誤りとして拒む

共通のオプションなのに、`init` だけが受け付けない規則が増える。

### `--config` を無視して作業ディレクトリに書く

指したパスと違う場所にファイルができる。

### 共通コードを `E_INPUT` にする

引数にも設定にも誤りが無く、満たされていないのは「まだファイルが無い」という実行の前提である。
