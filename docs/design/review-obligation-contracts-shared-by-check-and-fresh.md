---
id: "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
type: design
name: "見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す"
description: "見直しの義務の 6 つの契約名・該当の条件・指摘の文、人の確認と基準時刻の数え方、たどる relation、更新漏れの比べ方と除く行、git の呼び方と回数、外へ公開する関数と型、誤りの型と共通コードを決める"
section: product-scope
status: stable
satisfies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-0827f299-fbdc-46ed-8a04-ca4378ad0c79"
  - "REQ-73e736ca-7c31-4c0a-9448-80fb29347f1d"
  - "REQ-058df54b-eeb6-4074-9c9f-c303bd6d3273"
depends_on:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
  - "DSG-0ea4add8-05e9-4eaa-a6af-e1d81cfe745b"
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
  - "DSG-4e5433cd-56bb-4008-a16b-f42f236f19c4"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "DSG-86545540-c9a5-45ea-a0a9-cfd11ae0fd53"
  - "DSG-ba614ade-8866-4b49-9568-02e476dd8c4b"
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T21:51:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:36+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:24:16+09:00"
---
# 見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す

## 設計

見直しの義務の 6 つの契約と、更新漏れの契約が比べる基準の側の内容の読み方を決める。`check` と `fresh` は、同じ契約をこのモジュールの
同じ実装で判定する。契約の関数の形と `Violation` は [つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](connection-contracts-shared-by-check-and-gap.md) が、`fresh` の手順は
[fresh は前提と時刻を確かめてから見直しの義務の契約を呼び、該当をすべて失敗の item にする](fresh-checks-premises-then-reports-review-obligations.md) が、`check` の手順は [check は読み込みの結果から働かせる契約を決め、設定の強さを付けた指摘を契約の順の item にする](check-selects-contracts-then-applies-configured-strengths.md) が持つ。
この設計の表に無い関数と型は、ほかの設計の公開の項目の表にあるものを除き、モジュールの外へ公開しない。

| 役割 | ファイル |
|---|---|
| 基準のリビジョンを使わない 5 つの契約と、時刻の読み取り | `src/contract/freshness.rs` |
| generated の更新漏れの契約 | `src/contract/generated_update.rs` |
| git のモジュール | `src/git.rs` |

### 6 つの契約

| 順 | 契約名 | 該当 | 指摘の文 |
|---|---|---|---|
| 1 | `stale_item` | 基準時刻より新しい `generated.at` を持つ上流が 1 つ以上ある item | `has upstream items with a newer generated.at` |
| 2 | `generated_not_updated` | 基準の側と本文が違い、`generated.at` が時刻として同じ item | `has a changed body but the same generated.at as the base revision` |
| 3 | `unverified_high_risk` | `level` が high で、人の確認の無い risk | `is a high risk without a human verification since its generated.at` |
| 4 | `unverified_validation` | 人の確認の無い solution と use_case | `has no human verification since its generated.at` |
| 5 | `expired_item` | `stale_after` が現在時刻より前の item | `has a stale_after earlier than the current time` |
| 6 | `stale_after_beyond_interval` | 間隔の日数 N を設定した型で、`stale_after` が起点に N 日を足した時刻より後の item | `has a stale_after more than <N> days after its generated.at or latest human verification` |

- 該当を調べるのは有効な item だけで、違反は契約ごとに、文書の ID の順に並べる。1 つの item は 1 つの契約に 1 つの違反を持つ
- 比べるのは時刻で、同じ時刻は「新しい」「前」「後」のどれにも当てない
- 契約名の一覧は、組み込みの定義のモジュールの `REVIEW_OBLIGATION_CONTRACTS` が、この表の順に持つ

### 時刻の読み取り

`stamps` は、item 1 つの `generated.at`・`verified`・`stale_after` を frontmatter の値から読む。値が null のキーは、キーが無いのと同じに扱う。
`verified` と `stale_after` は、キーが無くてよい。次の値があれば `UnreadableStampsError` を返し、その item の誤りをすべて並べる。

| 読めない値 | 文 |
|---|---|
| `generated` が無い、mapping でない | `has no generated`、`has a generated that is not a mapping` |
| `generated.at` が無い、文字列でない | `has no generated.at`、`has a generated.at that is not a string` |
| `verified` がリストでない、要素が mapping でない | `has a verified that is not a list`、`has a verified[<n>] that is not a mapping` |
| `verified[].at` が無い、文字列でない | `has no verified[<n>].at`、`has a verified[<n>].at that is not a string` |
| `stale_after` が文字列でない | `has a stale_after that is not a string` |
| 文字列を時刻として読めない | `has a <キー> that is <TimestampError の文>` |

番号は 0 から数える。`verified[].by` が無いか文字列でない要素は、読めない値にせず、人でない確認として数える。

- 基準時刻（`Stamps::reference_time`）は、`generated.at` と、それ以降の `verified[].at` のうち最も新しい時刻とする。actor は問わない
- 人の確認（`Stamps::human_verified_at`）は、`by` が `human:` で始まり、`at` が `generated.at` 以降の要素のうち最も新しい時刻とする。無ければ
  `None` にする。接頭辞は `src/human_id.rs` の `PREFIX` を使う
- 間隔の起点は、人の確認の時刻とし、無ければ `generated.at` とする。起点に日数を足した時刻を表せないときは、超過にしない

読めない値を持つ有効な item の扱いは、呼ぶ側で分かれる。

- `fresh` は、契約を呼ぶ前に `freshness::readable` を通す。読めない値が 1 つでもあれば、有効な item のすべての誤りを文書の ID の順に返すので、そこで
  終える
- `check` は `readable` を通さない。契約の関数は、`stamps` が誤りを返した item を違反にせず、その item を端に持つ辺も比べない。frontmatter を
  読めなかった文書も同じに扱う

frontmatter を読めなかった文書（`LoadedDoc::frontmatter` が `None`）を渡すと、`stamps` は `has no readable frontmatter` の誤り 1 つを返す。

### たどる relation

- 組み込みの定義の `PROPAGATING_RELATIONS`（`refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows`）と、設定の
  `propagating_relations` をたどる
- 辺は `DocGraph::links` が返す直接の辺を使う。張る側が下流、張られる側が上流で、上流の側に逆の relation で書いた辺も同じ向きの同じ辺に
  なる。両端が有効な item の辺だけを比べる
- 上流 1 つは `Upstream` にし、上流の ID、relation の名前、上流の `generated.at` の書かれたままの文字列を持つ。上流の ID の順、同じ上流の中は
  relation の名前の順に並べる

`newer_upstreams` は、該当する item と上流の列の組を返す。`propagating_edges` は、同じ relation の辺のすべてを、relation の名前を除いて、張る側と
張り先の ID の組で返す。`stale_violations` は、`newer_upstreams` の結果を上流を持つ違反にする。

### 確認済みの判定

`confirmed` は、確認済みの item の ID を返す。確認済みの item は、有効な item のうち、人の確認（`Stamps::human_verified_at`）を持ち、
`newer_upstreams` に当たらないものとする。`verify` の対話がこの関数を呼び、確認済みかを自分で判定しない。契約ではないので、違反を返さない。

`verify` も `fresh` と同じく、呼ぶ前に `freshness::readable` を通す。`stamps` が誤りを返した item は、確認済みに数えない。

### git の呼び方

`check` と `fresh` は、git を次の表のとおりに呼ぶ。`verify` が使う `uncommitted` と `commit` の呼び方は
[verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](verify-records-one-item-and-commits-through-git.md) が持つ。作業ディレクトリは設定ファイルのあるディレクトリにし、パスはどれもそこからの相対パスになる。

| 順 | 呼ぶ関数 | コマンド | 得るもの |
|---|---|---|---|
| 1 | `merge_base` | `git rev-parse --verify --quiet --end-of-options <リビジョン>^{commit}` | 基準のリビジョンのコミット |
| 2 | `merge_base` | `git merge-base <コミット> HEAD` | 比べる相手のコミット |
| 3 | `read_base` | `git ls-tree -r -z <コミット>` | 基準の側のファイルのパスとオブジェクトの ID |
| 4 | `read_base` | `git --no-optional-locks -c diff.autoRefreshIndex=false diff --no-ext-diff --name-only --no-renames --relative -z <コミット> --` | 作業ツリーとの差分に出たパス |
| 5 | `read_base` | `git cat-file --batch` | 3 で選んだすべてのファイルの内容 |

呼ぶ回数は item の数に依らない。

| 実行 | 回数 |
|---|---|
| `--base` の無い `check` と `fresh` | 0 |
| `--base` のある `check` と `fresh`（グラフが揃っている） | 5 |
| `--base` のある `check`（読み飛ばしか、検証の前段の違反がある） | 2（1 と 2 だけ） |

- 3 で選ぶのは通常のファイル（モードが `100644` か `100755`）のうち、名前が渡された接尾辞のどれかで終わるものとする。更新漏れの契約には
  `.md`・`.markdown`・`.test-design.json` を渡す。3 で選んだファイルが無くても 5 を呼ぶ
- 5 は、オブジェクトの ID を 1 行に 1 つ標準入力に書き、答えを順に読む。片方のパイプが埋まって両方が止まらないように、書く側を別のスレッドに
  する。オブジェクトが無い答え（`missing`）は exit code 0 でも返るので、git の失敗として扱う
- 4 は、コミットしていない変更とモードだけの変更を含み、git が追跡していないファイルを含まない。ロックのファイルを書かない。
  `diff.autoRefreshIndex=false` は、更新時刻だけが変わったファイルがあっても、git に index を書き直させないために渡す。更新時刻だけが変わった
  ファイルも差分のパスに出る
- 差分に出たパスのうち、基準の側と作業ツリーの側の中身がバイト列として同じものは、変わっていないとして比べない。更新時刻だけの違いで結果が
  変わらないようにするためである。`read_base` が、3 で選んだファイルを 5 で得た中身と比べ、同じものを `changed` に入れない。作業ツリーの側を
  読めないパスは、変わったものとして残す。モードだけが変わったファイルも比べず、基準の側で読めない文書や対の JSON も、中身が同じなら誤りに
  しない。git を呼ぶ回数は変わらない
- 標準出力と標準エラーはパイプで受け、環境変数に `LC_ALL=C` を加える。シェルは通さない

### 更新漏れの判定

`generated_update::violations` は、時刻を読める有効な item を文書の ID の順に 1 つずつ、次の順で調べる。

1. 旧パスを決める。基準の側に同じパスがあれば、そのパスにする。無ければ、frontmatter の `id` が同じ基準の側の Markdown のファイルにする。探す
   範囲は、設定ファイルのあるディレクトリの下のすべての Markdown とし、置き場所の外の写しも数える。1 つも無い item は新しく足した item として
   外し、2 つ以上あれば誤りにする
2. test_condition では、対の JSON を比べる。比べるのは、旧パスが今のパスと違うもの、作業ツリーの側の JSON が `changed` にあるもの、基準の側に無く
   作業ツリーにあるものとする。どれにも当たらない JSON は読まない
3. 旧パスが今のパスと違うか、Markdown が `changed` にあれば、本文を比べる。どちらでもなければ、本文は同じとする
4. 本文か対の JSON が違う item だけ、基準の側の `generated.at` を読み、作業ツリーの側と時刻として同じなら違反にする

基準の側から消えた item は、作業ツリーの item から始めるので対象に入らない。基準の側の `status` は見ない。

対の JSON は、Markdown の拡張子を `.test-design.json` に替えたパスのファイルとする。両方を `serde_json` の `Value` に読んで比べるので、キーの順と空白の
差は数えず、配列の順の差は数える。片方にだけあるときは違うとする。技法の型に合わない JSON も、JSON として読めれば比べる。作業ツリーの側の
JSON は、比べるものだけをこのモジュールが読む。

本文は、frontmatter の後ろの行を次の手順で直した列どうしで比べる。

1. 設定の `generated_update_excluded_prefixes` のどれかで始まる行を除く。行頭の空白を除かずに比べ、コードフェンスの中の行にも当てる
2. コードフェンスの外の、`# ` で始まる行を除く
3. 残った行から Unicode の空白の文字をすべて除き、空になった行を除く

フェンスを開く行と閉じる行は、1 と 2 で除く前の行から決める。フェンスは CommonMark に従う。

- 開く行は、3 つまでの空白のあとに、バッククォートかチルダのどちらか同じ文字が 3 つ以上続く行とする。バッククォートで開く行は、その後ろにバッククォートを含まない
- 閉じる行は、3 つまでの空白のあとに、開いた行と同じ文字が同じ数以上続き、その後ろが空白だけの行とする
- 閉じないフェンスは、文書の終わりまで続く
- リストと引用の入れ子は見ない。どの行も、行頭からの形だけで決める

### 読めないもの

作業ツリーの側の比べる対の JSON を JSON として読めないとき、その item は違反にせず、`GeneratedUpdate::unreadable` に入れる。`check` は、対の JSON の
契約が同じファイルを違反にするので、この列を見ない。`fresh` は `GeneratedUpdate::readable` を通し、1 つでもあれば止まる。

基準の側の、比べるのに要るものを読めないときは、最初に見つけた 1 つを `GeneratedUpdateError` で返し、どちらのサブコマンドも止める。

| 誤り | 要るとき |
|---|---|
| 同じ ID のファイルが 2 つ以上ある | 旧パスを ID で探すとき |
| 対の JSON を JSON として読めない | 対の JSON を比べるとき |
| Markdown が UTF-8 でないか、frontmatter を読めない | 旧パスを ID で探すとき、本文を比べるとき、`generated.at` を読むとき |
| `generated.at` が無いか、時刻として読めない | 本文か対の JSON が違うとき |

- 作業ツリーの側の対の JSON を読めない item は、対の JSON が違うものとして基準の側を最後まで調べてから `unreadable` に入れる。両方の側を
  読めないときは、基準の側の誤りになる
- 旧パスを探すとき、同じ ID のファイルは、基準の側で frontmatter を読めたファイルからだけ探す。1 つも無く、frontmatter を読めないファイル（UTF-8 でない
  ファイルを含む）の中身のどこかに、バイト列として探す ID があれば、そのファイルが旧パスかを決められないので、Markdown を読めない誤りにする。ほかのファイルの frontmatter の誤りでは
  止めない

### 公開の関数と型

| ファイル | 項目 | 引数 | 戻り値・中身 |
|---|---|---|---|
| `src/contract/freshness.rs` | `Stamps` | なし | `generated_at: Timestamp`、`verified: Vec<Verification>`、`stale_after: Option<Timestamp>` |
| `src/contract/freshness.rs` | `Verification` | なし | `by: String`（無いか文字列でなければ空）、`at: Timestamp` |
| `src/contract/freshness.rs` | `stamps` | `doc: &LoadedDoc` | `Result<Stamps, UnreadableStampsError>` |
| `src/contract/freshness.rs` | `generated_at` | `frontmatter: &Frontmatter` | `Result<Timestamp, StampError>`（`generated.at` だけを読む。`stamps` と、基準の側を読む更新漏れの契約が使う） |
| `src/contract/freshness.rs` | `StampError` | なし | 読めない値の理由。variant は、時刻として読めないほかの `Shape { message: String }` と、`Timestamp { key: String, source: TimestampError }`。文は「時刻の読み取り」の表の文になる |
| `src/contract/freshness.rs` | `Stamps::reference_time` | `&self` | `Timestamp`（基準時刻） |
| `src/contract/freshness.rs` | `Stamps::human_verified_at` | `&self` | `Option<Timestamp>`（最も新しい人の確認の時刻） |
| `src/contract/freshness.rs` | `readable` | `docs: &[LoadedDoc]` | `Result<(), UnreadableStampsError>`（有効な item だけを調べる） |
| `src/contract/freshness.rs` | `UnreadableStampsError` | なし | `stamps: Vec<UnreadableStamp>`（1 つ以上） |
| `src/contract/freshness.rs` | `UnreadableStamp` | なし | 読めない値 1 つ。`id: String`、`path: PathBuf`（絶対パス）、`source: StampError` |
| `src/contract/freshness.rs` | `propagating_edges` | `config: &Config`、`graph: &DocGraph` | `BTreeSet<(String, String)>`（張る側と張り先の ID の組。`deprecated` の item の辺を含む） |
| `src/contract/freshness.rs` | `confirmed` | `config: &Config`、`docs: &'a [LoadedDoc]`、`graph: &DocGraph` | `BTreeSet<&'a str>`（確認済みの item の ID） |
| `src/contract/freshness.rs` | `newer_upstreams` | `config: &Config`、`docs: &'a [LoadedDoc]`、`graph: &DocGraph` | `Vec<(&'a LoadedDoc, Vec<Upstream>)>`（該当する item だけ） |
| `src/contract/freshness.rs` | `stale_violations` | `newer_upstreams` と同じ | `Vec<Violation<'a>>`（1 の契約） |
| `src/contract/freshness.rs` | `item_violations` | `config: &Config`、`docs: &'a [LoadedDoc]`、`now: &Timestamp` | `Vec<Violation<'a>>`（3〜6 の契約を表の順に） |
| `src/contract/generated_update.rs` | 定数 `BASE_SUFFIXES` | なし | `read_base` に渡す 3 つの接尾辞 |
| `src/contract/generated_update.rs` | `violations` | `file: &ConfigFile`、`config: &Config`、`docs: &'a [LoadedDoc]`、`base: &Base` | `Result<GeneratedUpdate<'a>, GeneratedUpdateError>` |
| `src/contract/generated_update.rs` | `GeneratedUpdate<'a>` | なし | `violations: Vec<Violation<'a>>`、`unreadable: Vec<UnreadableDesign>` |
| `src/contract/generated_update.rs` | `GeneratedUpdate::readable` | `self` | `Result<Vec<Violation<'a>>, UnreadableDesignsError>` |
| `src/contract/generated_update.rs` | `UnreadableDesignsError` | なし | `designs: Vec<UnreadableDesign>`（1 つ以上） |
| `src/contract/generated_update.rs` | `UnreadableDesign` | なし | `path: PathBuf`（絶対パス）、`message: String`（`serde_json` の文） |
| `src/contract/generated_update.rs` | `GeneratedUpdateError` | なし | 下の表の variant |
| `src/git.rs` | `merge_base` | `working_dir: &Path`、`revision: &str` | `Result<String, GitError>`（コミットの ID） |
| `src/git.rs` | `read_base` | `working_dir: &Path`、`commit: &str`、`suffixes: &[&str]` | `Result<Base, GitError>` |
| `src/git.rs` | `Base` | なし | `files: BTreeMap<PathBuf, Vec<u8>>`（選んだファイルの内容）、`changed: BTreeSet<PathBuf>`（差分に出たパスから、中身が同じファイルを除いたもの） |
| `src/git.rs` | `GitError` | なし | 下の表の variant |

`Upstream` は、結果の item も持つので、outturn のモジュールに置く。

### 誤りの型と文と共通コード

| 誤り | 文 | 共通コード |
|---|---|---|
| `UnreadableStampsError` | 値 1 つを誤り 1 つにし、`<ID> (<path>): <値の文>` | `E_INPUT` |
| `UnreadableDesignsError` | JSON 1 つを誤り 1 つにし、`<path> is not JSON: <message>` | `E_INPUT` |
| `GeneratedUpdateError::DuplicateId { id, paths }` | `<id> is in more than one file at the merge base: <path>, <path>` | `E_INPUT` |
| `GeneratedUpdateError::Design { path, message }` | `<path> at the merge base is not JSON: <message>` | `E_INPUT` |
| `GeneratedUpdateError::NotUtf8 { path }` | `cannot read <path> at the merge base: not UTF-8 text` | `E_INPUT` |
| `GeneratedUpdateError::Document { path, source: FrontmatterError }` | `cannot read <path> at the merge base: <FrontmatterError の文>` | `E_INPUT` |
| `GeneratedUpdateError::GeneratedAt { path, source: StampError }` | `<path> at the merge base <StampError の文>` | `E_INPUT` |
| `GeneratedUpdateError::Read { path, source }`（作業ツリーの側の対の JSON の入出力の失敗） | `cannot read <path>: <io の文>` | `io::ErrorKind` から選ぶ |
| `GitError::UnknownRevision { revision }`（1 が、exit code 1 で終わる、標準エラーに何も出さずに 128 で終わる、コミットの ID 1 つでない出力を返す、のどれか） | ``cannot resolve the base revision `<revision>` to a commit`` | `E_NOTFOUND` |
| `GitError::NoMergeBase { revision }`（2 が exit code 1 で終わる） | ``the base revision `<revision>` has no merge base with HEAD`` | `E_NOTFOUND` |
| `GitError::Run { source }`（git を起動できないか、パイプの読み書きに失敗した） | `cannot run git: <io の文>` | `E_IO` |
| `GitError::Failed { command, message }`（ほかの終わり方と、読めない出力） | `git <command> failed: <message>` | `E_IO` |
| `GitError::Interrupted { command }`（`commit` の git が 130 か SIGINT で終わった。`verify` だけ） | `git <command> was interrupted` | `E_IO` |

- 基準の側のパスは、設定ファイルのあるディレクトリからの相対パスで書く。作業ツリーの側のパスは絶対パスで書く
- `command` は git のサブコマンドの名前とする。`message` は、標準エラーの最初の行から `fatal: ` を除いた文とし、標準エラーが空なら
  終わり方（`exited with status <n>` など）とする
- git リポジトリでないディレクトリでは、1 が標準エラーに文を出して exit code 128 で終わるので `Failed` になる。コミットの無いブランチの上では、
  2 が 128 で終わるので、同じく `Failed` になる
- 解決できないリビジョンの多くは、1 が exit code 1 で終わる。`HEAD^{tree}` のようにコミットを指さないものは、標準エラーに文を出すが 1 で終わる。
  `HEAD@{99999}` は標準エラーが空のまま 128 で、`^HEAD` は `^` の付いた ID を出して 0 で終わる

### 単体のテスト

- `src/contract/freshness.rs` は、手で組み立てた `LoadedDoc` と辺の列を非公開の関数に渡して確かめる
- `src/contract/generated_update.rs` は、手で組み立てた `Base` と一時ディレクトリの JSON で確かめる
- `src/git.rs` は、一時ディレクトリに作った git リポジトリで確かめる。作り方は [受け入れテストは、ビルドしたバイナリを fixture のリポジトリに対して実行する](acceptance-test-execution.md) の
  「git リポジトリ」に従う。公開の関数は、git の `Command` を作る関数を引数に受ける非公開の関数を呼ぶだけにし、テストはそこへ、環境変数を整えた
  `Command` を作る関数を渡す。リポジトリの根の下のディレクトリを `working_dir` に渡し、`files` と `changed` のパスがどちらもそこからの相対に
  なることと、更新時刻だけかモードだけが変わったファイルが `changed` に入らず、`.git/index` が書き直されないことと、
  リビジョンの誤りの区別に、無い名前と `HEAD^{tree}`・`HEAD@{99999}`・`^HEAD` を使うことも確かめる

## 出典

根拠の決定は次の ADR が持つ。

- [見直しの義務の契約名は、見直しが要る状態を表す名前にする](../adr/review-obligation-contracts-named-by-state.md)
- [基準の側の内容は 1 回の git の起動でまとめて読み、git を呼ぶ回数を item の数に依らなくする](../adr/base-side-contents-read-by-one-git-process.md)
- [check は、読み飛ばしたファイルがあるとき、見直しの義務の 4 つを含む、item 1 つで判定できる契約だけを働かせる](../adr/check-runs-single-item-contracts-with-review-obligations-when-files-skipped.md)
- [契約の関数は強さを持たない指摘の列を返し、強さは呼ぶ側が付ける](../adr/contract-functions-return-findings-without-strength.md)
- [再確認待ちは、refines の辺だけで判定する](../adr/stale-judged-only-on-refines-edges.md)
- [refines のほかの伝播する relation で上流が新しくなった item は、見直しの候補として挙げるだけにする](../adr/review-candidates-only-listed-for-other-propagating-relations.md)
- [基準時刻は、generated.at と、それ以降の verified の at のうち最も新しい時刻にする](../adr/reference-time-from-generated-at-and-later-verified.md)
- [上流の新旧は、有効な item どうしの直接の辺だけで比べる](../adr/upstream-compared-only-on-direct-edges-between-active-items.md)
- [見直しの候補の判定は、設定で宣言した独自の relation も辿る](../adr/declared-custom-relations-propagate-review-candidates.md)
- [再確認待ちの item には、基準時刻より新しい上流を、上流と relation の組ごとに添える](../adr/stale-items-list-newer-upstreams.md)
- [再確認待ちの item に添える上流は、item の info の upstreams に id・relation・at で並べる](../adr/newer-upstreams-listed-in-item-info.md)
- [human: 以外の verified も受け付け、基準時刻には数えるが人の確認には数えない](../adr/non-human-verified-accepted-not-counted-as-human.md)
- [level が high の risk と、有効な solution と use_case に人の verified を求める](../adr/human-verified-required-for-high-risk-and-upper-layers.md)
- [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](../adr/solution-requires-stale-after-within-interval.md)
- [stale_after を持たない item は、期限切れと間隔の超過のどちらでも検査しない](../adr/items-without-stale-after-skip-expiry-checks.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](../adr/active-items-counted-in-gap-fresh-and-one-to-one.md)
- [fresh は、有効な item の判定に使う時刻を読めないとき、処理を始めずに終える](../adr/fresh-stops-when-judgement-timestamps-unreadable.md)
- [check は、判定に使う時刻を読めない有効な item を、見直しの義務の判定で数えない](../adr/review-obligations-leave-out-items-with-unreadable-timestamps.md)
- [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](../adr/generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
- [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](../adr/update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md)
- [更新漏れの比較で除く行の先頭の文字列は、設定のキー generated_update_excluded_prefixes に並べ、空と重なりを拒む](../adr/generated-update-excluded-prefixes-key-lists-line-prefixes.md)
- [更新漏れの検査で、改名した item の旧パスは base にある同じ ID の item で見つける](../adr/renamed-item-found-by-same-id.md)
- [基準のリビジョンを解決できないか merge-base が無いときは、exit 2 で終える](../adr/unresolvable-base-revision-exits-as-input-error.md)
- [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめ、基準の側の文書も同じ層で読む](../adr/frontmatter-layer-reads-working-tree-items-and-base-side-documents.md)
- [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](../adr/external-processes-limited-to-git-and-configured-commands.md)
- [入力や環境の誤りの原因ごとに outturn の共通コードを割り当て、自分の規則で拒んだ起票・記録・初期化を E_PRECONDITION にする](../adr/common-codes-per-cause-with-own-rule-rejections-as-precondition.md)
