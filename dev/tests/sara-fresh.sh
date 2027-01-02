#!/usr/bin/env bash
# sara-fresh（再確認待ちの item・generated の更新漏れ・人の確認が無い high の risk と solution・use_case・
# stale_after の期限切れと間隔の超過・見直しの候補の列挙コマンド）の検証。
# item と sara.toml は一時ディレクトリに作り、実物の docs/model.yaml を重ねる。
#
# 実行:
#   nix develop '.#sara' -c dev/tests/sara-fresh.sh   # devShell から直接
set -uo pipefail

fail=0
pass() { printf 'ok   - %s\n' "$1"; }
fault() {
  printf 'FAIL - %s\n' "$1"
  fail=1
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# モデルは実リポジトリの docs/model.yaml。SARA_FRESH_MODEL_YAML があればそれを、無ければ git ルート基準で引く。
model_yaml="${SARA_FRESH_MODEL_YAML:-}"
contract_root="$(git rev-parse --show-toplevel 2>/dev/null || printf '.')"
[[ -f "$model_yaml" ]] || model_yaml="$contract_root/docs/model.yaml"
if [[ ! -f "$model_yaml" ]]; then
  fault "docs/model.yaml を解決できない（model.yaml=$model_yaml）"
  exit 1
fi

# 現在時刻を固定し、fixture の stale_after が実時間の経過で期限切れにならないようにする。
export SARA_FRESH_NOW="2026-07-01T00:00:00+09:00"

run_fresh() {
  stdout_capture="$("$@" 2>/dev/null)" && status_capture=0 || status_capture=$?
}

assert_eq() {
  if [[ "$2" == "$3" ]]; then
    pass "$1"
  else
    fault "$1（期待: $2 実際: $3）"
  fi
}

assert_has() {
  if grep -Eq -- "$2" <<<"$3"; then
    pass "$1"
  else
    fault "$1（$2 が出力に無い）"
  fi
}

assert_lacks() {
  if ! grep -Eq -- "$2" <<<"$3"; then
    pass "$1"
  else
    fault "$1（$2 が出力に出ている）"
  fi
}

# text 出力 $2 から見出し $1 の節の本文だけを取り出す。
section_body() {
  local line inside=0
  while IFS= read -r line; do
    if [[ "$line" == "## "* ]]; then
      if [[ "$line" == "$1" ]]; then inside=1; else inside=0; fi
      continue
    fi
    if [[ "$inside" -eq 1 ]]; then printf '%s\n' "$line"; fi
  done <<<"$2"
}

# --- グラフの組み立て ----------------------------------------------------------

# <リポジトリ> <ファイル名> <ID> <型> <name> の item を書く。frontmatter の残り（status 以降）は標準入力から受ける。
item() {
  local repo=$1 file=$2 id=$3 type=$4 name=$5
  {
    printf -- '---\nid: "%s"\ntype: %s\nname: "%s"\n' "$id" "$type" "$name"
    cat
    printf -- '---\n# %s\n' "$name"
  } >"$repo/docs/$file.md"
}

# requirement の必須フィールド。
req_spec='section: product-scope'

SOL="SOL-5011a001-0000-4000-8000-000000000001"
UC="UC-0ca11001-0000-4000-8000-000000000002"
UC_NEW="UC-0ca11002-0000-4000-8000-000000000003"
UC_DEP="UC-0ca11003-0000-4000-8000-000000000004"
REQ_STALE="REQ-aaaa0001-0000-4000-8000-000000000010"
REQ_FRESH="REQ-aaaa0002-0000-4000-8000-000000000011"
REQ_EQUAL="REQ-aaaa0003-0000-4000-8000-000000000012"
REQ_OFFSET="REQ-aaaa0004-0000-4000-8000-000000000013"
REQ_VER_AFTER="REQ-aaaa0005-0000-4000-8000-000000000014"
REQ_VER_BEFORE="REQ-aaaa0006-0000-4000-8000-000000000015"
REQ_DEP_UP="REQ-aaaa0007-0000-4000-8000-000000000016"
REQ_DEP_DOWN="REQ-aaaa0008-0000-4000-8000-000000000017"
REQ_TWO="REQ-aaaa0009-0000-4000-8000-000000000018"
REQ_PEER="REQ-aaaa000a-0000-4000-8000-000000000019"
ADR="ADR-dddd0001-0000-4000-8000-000000000020"
RISK_NONE="RISK-11110001-0000-4000-8000-000000000030"
RISK_AGENT="RISK-11110002-0000-4000-8000-000000000031"
RISK_HUMAN_BEFORE="RISK-11110003-0000-4000-8000-000000000032"
RISK_HUMAN_AFTER="RISK-11110004-0000-4000-8000-000000000033"
RISK_HUMAN_EQUAL="RISK-11110005-0000-4000-8000-000000000034"
RISK_MEDIUM="RISK-11110006-0000-4000-8000-000000000035"
RISK_HIGH_DEP="RISK-11110007-0000-4000-8000-000000000036"
RISK_OLD="RISK-11110008-0000-4000-8000-000000000037"
TC_OLD="TC-33330001-0000-4000-8000-000000000040"
CASE_OLD="CASE-55550001-0000-4000-8000-000000000050"
DSG_OLD="DSG-dd000001-0000-4000-8000-000000000051"
TP="TP-77770001-0000-4000-8000-000000000052"
SOL_NEW="SOL-5011a002-0000-4000-8000-000000000053"
UC_OLD="UC-0ca11004-0000-4000-8000-000000000054"

# 上流が新しい下流・上流が古い下流・verified の効き方・justifies・deprecated・high の risk の各側を 1 つのグラフに置く。
make_graph() {
  local repo=$1
  mkdir -p "$repo/docs"
  cp "$model_yaml" "$repo/model.yaml"
  cat >"$repo/sara.toml" <<'TOML'
model_schema = "model.yaml"

[repositories]
paths = ["./docs"]

[validation]
strict_mode = true
TOML

  item "$repo" sol "$SOL" solution "根" <<'YAML'
status: stable
stale_after: "2027-01-01T00:00:00+09:00"
generated:
  by: "human:fixture"
  at: "2026-01-01T00:00:00+09:00"
YAML
  item "$repo" uc "$UC" use_case "上流のユースケース" <<YAML
status: stable
refines:
  - "$SOL"
generated:
  by: "human:fixture"
  at: "2026-03-01T00:00:00+09:00"
YAML
  item "$repo" uc-new "$UC_NEW" use_case "もう 1 つの新しいユースケース" <<YAML
status: stable
refines:
  - "$SOL"
generated:
  by: "human:fixture"
  at: "2026-03-05T00:00:00+09:00"
YAML
  item "$repo" uc-dep "$UC_DEP" use_case "廃止したユースケース" <<YAML
status: deprecated
refines:
  - "$SOL"
generated:
  by: "human:fixture"
  at: "2026-06-01T00:00:00+09:00"
YAML

  # 上流（2026-03-01）より古い。
  item "$repo" req-stale "$REQ_STALE" requirement "上流より古い要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
YAML
  # 上流より新しい。
  item "$repo" req-fresh "$REQ_FRESH" requirement "上流より新しい要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-04-01T00:00:00+09:00"
YAML
  # 上流と同じ時刻。
  item "$repo" req-equal "$REQ_EQUAL" requirement "上流と同じ時刻の要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-03-01T00:00:00+09:00"
YAML
  # 文字列では上流（2026-03-01T00:00+09:00 = 2026-02-28T15:00Z）より古く見えるが、時刻では新しい。
  item "$repo" req-offset "$REQ_OFFSET" requirement "オフセット違いで新しい要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-28T16:00:00Z"
YAML
  # generated.at 以降の verified（actor は問わない）で基準時刻が上流より新しくなる。
  item "$repo" req-ver-after "$REQ_VER_AFTER" requirement "確認で基準時刻が進んだ要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
verified:
  - by: "claude-code/fixture"
    at: "2026-03-15T00:00:00+09:00"
YAML
  # generated.at より前の verified は基準時刻に効かない。
  item "$repo" req-ver-before "$REQ_VER_BEFORE" requirement "生成より前の確認しか無い要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
verified:
  - by: "human:fixture"
    at: "2026-01-15T00:00:00+09:00"
YAML
  # deprecated の上流だけを指す。
  item "$repo" req-dep-up "$REQ_DEP_UP" requirement "廃止した上流を指す要求" <<YAML
status: stable
derives_from:
  - "$UC_DEP"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
YAML
  # 自身が deprecated。
  item "$repo" req-dep-down "$REQ_DEP_DOWN" requirement "廃止した古い要求" <<YAML
status: deprecated
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
YAML
  # 新しい上流を 2 つ持つ。
  item "$repo" req-two "$REQ_TWO" requirement "新しい上流を 2 つ持つ要求" <<YAML
status: stable
derives_from:
  - "$UC_NEW"
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-02-01T00:00:00+09:00"
YAML
  # depends_on で指す要求（2026-04-01）より古いが、peer の relation は辿らない。derives_from の上流よりは新しい。
  item "$repo" req-peer "$REQ_PEER" requirement "依存先より古い要求" <<YAML
status: stable
derives_from:
  - "$UC"
depends_on:
  - "$REQ_FRESH"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-03-20T00:00:00+09:00"
YAML
  # justifies で指す要求（2026-04-01）より古いが、justifies は辿らない。
  item "$repo" adr "$ADR" adr "古い決定の記録" <<YAML
section: graph-model
status: stable
justifies:
  - "$REQ_FRESH"
generated:
  by: "claude-code/fixture"
  at: "2026-01-10T00:00:00+09:00"
YAML

  # risk() で作る risk はどれも上流（2026-04-01）より新しく、節 1 には出ない。
  risk "$repo" risk-none "$RISK_NONE" "確認の無い high の risk" high stable ""
  risk "$repo" risk-agent "$RISK_AGENT" "エージェントの確認だけの high の risk" high stable '
verified:
  - by: "claude-code/fixture"
    at: "2026-05-02T00:00:00+09:00"'
  risk "$repo" risk-human-before "$RISK_HUMAN_BEFORE" "生成より前に人が確認した high の risk" high stable '
verified:
  - by: "human:fixture"
    at: "2026-04-20T00:00:00+09:00"'
  risk "$repo" risk-human-after "$RISK_HUMAN_AFTER" "生成の後に人が確認した high の risk" high stable '
verified:
  - by: "claude-code/fixture"
    at: "2026-05-02T00:00:00+09:00"
  - by: "human:fixture"
    at: "2026-05-03T00:00:00+09:00"'
  risk "$repo" risk-human-equal "$RISK_HUMAN_EQUAL" "生成と同じ時刻に人が確認した high の risk" high stable '
verified:
  - by: "human:fixture"
    at: "2026-04-30T16:00:00Z"'
  risk "$repo" risk-medium "$RISK_MEDIUM" "確認の無い medium の risk" medium stable ""
  risk "$repo" risk-high-dep "$RISK_HIGH_DEP" "廃止した確認の無い high の risk" high deprecated ""

  # derives_from 以外の relation で新しい上流を指す下流。
  item "$repo" risk-old "$RISK_OLD" risk "要求より古い medium の risk" <<YAML
section: foundation
status: stable
threatens:
  - "$REQ_FRESH"
likelihood: medium
impact: medium
level: medium
quality_characteristic: reliability
generated:
  by: "claude-code/fixture"
  at: "2026-03-20T00:00:00+09:00"
YAML
  item "$repo" tc-old "$TC_OLD" test_condition "risk より古いテスト条件" <<YAML
status: stable
mitigates:
  - "$RISK_NONE"
generated:
  by: "claude-code/fixture"
  at: "2026-04-15T00:00:00+09:00"
YAML
  item "$repo" dsg-old "$DSG_OLD" design "要求より古い設計" <<YAML
section: product-scope
status: stable
satisfies:
  - "$REQ_FRESH"
generated:
  by: "claude-code/fixture"
  at: "2026-03-25T00:00:00+09:00"
YAML
  item "$repo" tp "$TP" test_plan "新しいテスト計画" <<YAML
status: stable
derives_from:
  - "$SOL"
generated:
  by: "claude-code/fixture"
  at: "2026-05-10T00:00:00+09:00"
YAML
  # covers の先は 2026-04-15、follows の先は 2026-05-10。
  item "$repo" case-old "$CASE_OLD" test_case "テスト条件とテスト計画より古いテストケース" <<YAML
status: stable
resource: "tests/fixture/dummy_test.go"
covers:
  - "$TC_OLD"
follows:
  - "$TP"
generated:
  by: "claude-code/fixture"
  at: "2026-04-01T00:00:00+09:00"
YAML
  item "$repo" sol-new "$SOL_NEW" solution "新しい根" <<'YAML'
status: stable
stale_after: "2027-06-01T00:00:00+09:00"
generated:
  by: "human:fixture"
  at: "2026-06-01T00:00:00+09:00"
YAML
  item "$repo" uc-old "$UC_OLD" use_case "根より古いユースケース" <<YAML
status: stable
refines:
  - "$SOL_NEW"
generated:
  by: "human:fixture"
  at: "2026-02-01T00:00:00+09:00"
YAML
}

# <リポジトリ> <ファイル名> <ID> <name> <level> <status> <verified の YAML>。generated.at は 2026-05-01T01:00:00+09:00。
risk() {
  local repo=$1 file=$2 id=$3 name=$4 level=$5 status=$6 verified=$7
  item "$repo" "$file" "$id" risk "$name" <<YAML
section: foundation
status: $status
threatens:
  - "$REQ_FRESH"
likelihood: $level
impact: $level
level: $level
quality_characteristic: reliability
generated:
  by: "claude-code/fixture"
  at: "2026-05-01T01:00:00+09:00"$verified
YAML
}

h_stale='## 再確認待ち（refines の上流の generated.at が基準時刻より新しい item）'
h_risk='## human: の verified が無い high の risk'
h_validation='## human: の verified が無い solution と use_case'
h_expired='## stale_after の期限切れ（stale_after が現在時刻より前の item）'
h_interval='## stale_after の間隔の超過（stale_after が起点 + 間隔の日数より先の item）'
h_candidates='## 見直しの候補（refines のほかの relation で、上流の generated.at が基準時刻より新しい item）'

# 型と日数の TSV を <パス> に書く。1 行目はヘッダで、残りの引数は「型:日数」。
write_intervals() {
  local path=$1 pair
  shift
  mkdir -p "$(dirname "$path")"
  {
    printf 'type\tdays\n'
    for pair in "$@"; do printf '%s\t%s\n' "${pair%%:*}" "${pair#*:}"; done
  } >"$path"
}

# 欠けの無いグラフの準備: 有効な solution と use_case に、generated.at 以降の human: の verified と、
# 現在時刻より後で起点から 90 日以内の stale_after を持たせ、既定のパスに solution の間隔の TSV を置く。
verify_upper() {
  local f
  for f in sol sol-new uc uc-new; do
    sed -i 's|^generated:$|verified:\n  - by: "human:fixture"\n    at: "2026-06-20T00:00:00+09:00"\ngenerated:|' "$1/docs/$f.md"
    sed -i '/^stale_after:/d; s|^status: \(.*\)$|status: \1\nstale_after: "2026-09-01T00:00:00+09:00"|' "$1/docs/$f.md"
  done
  write_intervals "$1/dev/tests/stale-after-intervals.tsv" solution:90
}

base="$work/base"
make_graph "$base"

# --- 1. 節 1: 再確認待ち --------------------------------------------------------

run_fresh env SARA_FRESH_ROOT="$base" sara-fresh
out="$stdout_capture"

assert_eq "列挙があれば exit 1" 1 "$status_capture"
assert_eq "見出しを 6 つ、この順に出す" "$(printf '%s\n' "$h_stale" "$h_risk" "$h_validation" "$h_expired" "$h_interval" "$h_candidates")" "$(grep '^## ' <<<"$out")"

sec_stale="$(section_body "$h_stale" "$out")"
assert_eq "refines で新しい上流を指す下流だけを再確認待ちに挙げる" \
  "$UC_OLD"$'\t'"根より古いユースケース"$'\t'"docs/uc-old.md"$'\t'"$SOL_NEW" "$sec_stale"

# --- 1b. 節 7: 見直しの候補 -----------------------------------------------------

sec_candidates="$(section_body "$h_candidates" "$out")"
assert_has "上流が新しい下流を挙げる" "^$REQ_STALE"$'\t' "$sec_candidates"
assert_lacks "上流が古い下流を挙げない" "^$REQ_FRESH" "$sec_candidates"
assert_lacks "上流と同じ時刻の下流を挙げない" "^$REQ_EQUAL" "$sec_candidates"
assert_lacks "UTC オフセットを揃えて比べる（文字列順では古く見える下流を挙げない）" "^$REQ_OFFSET" "$sec_candidates"
assert_lacks "generated.at 以降の verified で基準時刻が進んだ下流を挙げない" "^$REQ_VER_AFTER" "$sec_candidates"
assert_has "generated.at より前の verified は基準時刻に効かない" "^$REQ_VER_BEFORE"$'\t' "$sec_candidates"
assert_lacks "justifies の辺は挙げない" "^$ADR" "$sec_candidates"
assert_lacks "peer の relation（depends_on）の辺は挙げない" "^$REQ_PEER" "$sec_candidates"
assert_lacks "deprecated の上流しか指さない下流を挙げない" "^$REQ_DEP_UP" "$sec_candidates"
assert_lacks "deprecated の下流を挙げない" "^$REQ_DEP_DOWN" "$sec_candidates"
assert_lacks "上流より新しい根とユースケースを挙げない" "^($SOL|$UC)" "$sec_candidates"
assert_has "threatens で新しい上流を指す下流を挙げる" "^$RISK_OLD"$'\t' "$sec_candidates"
assert_has "mitigates で新しい上流を指す下流を挙げる" "^$TC_OLD"$'\t' "$sec_candidates"
assert_has "satisfies で新しい上流を指す下流を挙げる" "^$DSG_OLD"$'\t' "$sec_candidates"
assert_has "covers と follows で新しい上流を指す下流を挙げる" "^$CASE_OLD"$'\t' "$sec_candidates"
assert_lacks "refines で新しい上流を指す下流は挙げない" "^$UC_OLD" "$sec_candidates"
assert_eq "節 7 は 7 件" 7 "$(grep -c '' <<<"$sec_candidates")"

assert_eq "行が <フル ID>\\t<file>\\t<新しい上流の ID>\\t<記録のある上流の ID> の形" \
  "$REQ_STALE"$'\t'"docs/req-stale.md"$'\t'"$UC"$'\t' \
  "$(grep "^$REQ_STALE" <<<"$sec_candidates")"
assert_eq "新しい上流が複数なら ID 順にカンマ区切りで並べる" \
  "$REQ_TWO"$'\t'"docs/req-two.md"$'\t'"$UC,$UC_NEW"$'\t' \
  "$(grep "^$REQ_TWO" <<<"$sec_candidates")"

# --- 2. human: の verified が無い high の risk ----------------------------------

sec_risk="$(section_body "$h_risk" "$out")"
assert_has "verified の無い high の risk を挙げる" "^$RISK_NONE"$'\t' "$sec_risk"
assert_has "human: 以外の actor の verified だけの high の risk を挙げる" "^$RISK_AGENT"$'\t' "$sec_risk"
assert_has "generated.at より前の human: の verified だけの high の risk を挙げる" "^$RISK_HUMAN_BEFORE"$'\t' "$sec_risk"
assert_lacks "generated.at より後の human: の verified を持つ high の risk を挙げない" "^$RISK_HUMAN_AFTER" "$sec_risk"
assert_lacks "generated.at と同じ時刻の human: の verified を持つ high の risk を挙げない" "^$RISK_HUMAN_EQUAL" "$sec_risk"
assert_lacks "medium の risk を挙げない" "^$RISK_MEDIUM" "$sec_risk"
assert_lacks "deprecated の high の risk を挙げない" "^$RISK_HIGH_DEP" "$sec_risk"
assert_eq "high の risk の節の行は <フル ID>\\t<name>\\t<file> の形" \
  "$RISK_NONE"$'\t'"確認の無い high の risk"$'\t'"docs/risk-none.md" \
  "$(grep "^$RISK_NONE" <<<"$sec_risk")"

# --- 3. --json -----------------------------------------------------------------

run_fresh env SARA_FRESH_ROOT="$base" sara-fresh --json
json="$stdout_capture"

assert_eq "--json でも exit code は同じ（列挙あり = 1）" 1 "$status_capture"
assert_eq "--json は 6 つの節のキーを持つ" "expired,review_candidates,stale,stale_after_beyond_interval,unverified_high_risk,unverified_validation" \
  "$(jq -r 'keys | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "stale の要素のキーは file / id / name / upstreams" '["file,id,name,upstreams"]' \
  "$(jq -c '[.stale[] | keys | join(",")] | unique' <<<"$json" 2>/dev/null)"
assert_eq "upstreams の要素のキーは at / id / relation" '["at,id,relation"]' \
  "$(jq -c '[.stale[].upstreams[] | keys | join(",")] | unique' <<<"$json" 2>/dev/null)"
assert_eq "unverified_high_risk の要素のキーは file / id / name" '["file,id,name"]' \
  "$(jq -c '[.unverified_high_risk[] | keys | join(",")] | unique' <<<"$json" 2>/dev/null)"
assert_eq "review_candidates の要素のキーは file / id / upstreams" '["file,id,upstreams"]' \
  "$(jq -c '[.review_candidates[] | keys | join(",")] | unique' <<<"$json" 2>/dev/null)"
assert_eq "stale の ID は refines の下流だけ" "$UC_OLD" \
  "$(jq -r '[.stale[].id] | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "review_candidates の ID は text と同じ 7 件を ID 順に並べる" "$CASE_OLD,$DSG_OLD,$REQ_STALE,$REQ_VER_BEFORE,$REQ_TWO,$RISK_OLD,$TC_OLD" \
  "$(jq -r '[.review_candidates[].id] | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "upstreams は上流の ID・relation・generated.at の元の文字列を持つ" \
  "[{\"id\":\"$UC\",\"relation\":\"derives_from\",\"at\":\"2026-03-01T00:00:00+09:00\"}]" \
  "$(jq -c --arg id "$REQ_STALE" '.review_candidates[] | select(.id == $id) | .upstreams' <<<"$json" 2>/dev/null)"
assert_eq "upstreams の relation は宣言した relation の名前" "covers,follows,satisfies,threatens,mitigates" \
  "$(jq -r '[.review_candidates[] | select(.id | test("^(CASE|DSG|RISK|TC)-")) | .upstreams[].relation] | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "unverified_high_risk の ID は 3 件を ID 順に並べる" "$RISK_NONE,$RISK_AGENT,$RISK_HUMAN_BEFORE" \
  "$(jq -r '[.unverified_high_risk[].id] | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "--json の file は docs/ 前置" "docs/risk-none.md" \
  "$(jq -r '.unverified_high_risk[0].file' <<<"$json" 2>/dev/null)"

# --- 3b. human: の verified が無い solution と use_case ------------------------

sec_validation="$(section_body "$h_validation" "$out")"
assert_eq "verified の無い有効な solution と use_case を ID 順に挙げ、deprecated の use_case は挙げない" \
  "$(printf '%s\n' "$SOL" "$SOL_NEW" "$UC" "$UC_NEW" "$UC_OLD")" "$(cut -f1 <<<"$sec_validation")"
assert_eq "人の確認の節の行は <フル ID>\\t<name>\\t<file> の形" \
  "$SOL"$'\t'"根"$'\t'"docs/sol.md" "$(grep "^$SOL" <<<"$sec_validation")"
assert_eq "--json の unverified_validation は text と同じ 5 件で、要素のキーは file / id / name" \
  "$SOL,$SOL_NEW,$UC,$UC_NEW,$UC_OLD:[\"file,id,name\"]" \
  "$(jq -r '"\([.unverified_validation[].id] | join(",")):\([.unverified_validation[] | keys | join(",")] | unique | tojson)"' <<<"$json" 2>/dev/null)"

# 人の確認を持たせたうえで、エージェントの確認だけの solution と、generated.at より前の人の確認だけの use_case を作る。
validation="$work/validation"
make_graph "$validation"
verify_upper "$validation"
sed -i 's|^generated:$|verified:\n  - by: "human:fixture"\n    at: "2026-06-20T00:00:00+09:00"\ngenerated:|' "$validation/docs/uc-old.md"
sed -i 's|^  - by: "human:fixture"$|  - by: "claude-code/fixture"|' "$validation/docs/sol-new.md"
sed -i 's|^    at: "2026-06-20T00:00:00+09:00"$|    at: "2026-03-01T00:00:00+09:00"|' "$validation/docs/uc-new.md"
# generated.at（2026-03-01T00:00:00+09:00）と同じ時刻の人の確認は、確認として数える。
sed -i 's|^    at: "2026-06-20T00:00:00+09:00"$|    at: "2026-02-28T15:00:00Z"|' "$validation/docs/uc.md"
run_fresh env SARA_FRESH_ROOT="$validation" sara-fresh --json
assert_eq "エージェントの確認だけの solution と、generated.at より前の人の確認だけの use_case を挙げ、同じ時刻の人の確認を持つ use_case は挙げない" \
  "$SOL_NEW,$UC_NEW" "$(jq -r '[.unverified_validation[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"

# --- 3c. stale_after の期限切れ ------------------------------------------------

assert_eq "期限の切れた item も間隔の TSV も無いグラフでは 2 節とも空" "0:0" \
  "$(jq -r '"\(.expired | length):\(.stale_after_beyond_interval | length)"' <<<"$json" 2>/dev/null)"

# 現在時刻（2026-06-30T15:00:00Z）より前・同じ時刻・deprecated・solution 以外の型の stale_after を置く。
expiry="$work/expiry"
make_graph "$expiry"
sed -i 's|^stale_after: .*|stale_after: "2026-06-30T23:59:59+09:00"|' "$expiry/docs/sol.md"
sed -i 's|^stale_after: .*|stale_after: "2026-06-30T15:00:00Z"|' "$expiry/docs/sol-new.md"
sed -i 's|^status: deprecated$|status: deprecated\nstale_after: "2026-01-01T00:00:00+09:00"|' "$expiry/docs/uc-dep.md"
sed -i 's|^status: stable$|status: stable\nstale_after: "2026-05-01T00:00:00+09:00"|' "$expiry/docs/req-fresh.md"
run_fresh env SARA_FRESH_ROOT="$expiry" sara-fresh
assert_eq "stale_after が現在時刻より前の有効な item を型を問わず ID 順に挙げ、同じ時刻と deprecated は挙げない" \
  "$REQ_FRESH"$'\t'"上流より新しい要求"$'\t'"docs/req-fresh.md"$'\n'"$SOL"$'\t'"根"$'\t'"docs/sol.md" \
  "$(section_body "$h_expired" "$stdout_capture" | grep -v '^$')"
run_fresh env SARA_FRESH_ROOT="$expiry" SARA_FRESH_NOW="2026-05-02T00:00:00+09:00" sara-fresh --json
assert_eq "SARA_FRESH_NOW で現在時刻を差し替える" "$REQ_FRESH" \
  "$(jq -r '[.expired[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"
run_fresh env -u SARA_FRESH_NOW SARA_FRESH_ROOT="$expiry" sara-fresh --json
assert_eq "SARA_FRESH_NOW が無ければ実際の現在時刻と比べる（2026-06-30 の期限はどれも切れている）" "$REQ_FRESH,$SOL,$SOL_NEW" \
  "$(jq -r '[.expired[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"
run_fresh env SARA_FRESH_ROOT="$expiry" SARA_FRESH_NOW="2026-05-02T00:00:00+09:00" sara-fresh --json
assert_eq "--json の expired の要素のキーは file / id / name" '["file,id,name"]' \
  "$(jq -c '[.expired[] | keys | join(",")] | unique' <<<"$stdout_capture" 2>/dev/null)"

# --- 3d. stale_after の間隔の超過 ----------------------------------------------

SOL_ORIGIN="SOL-5011a003-0000-4000-8000-000000000055"
SOL_DEP="SOL-5011a004-0000-4000-8000-000000000056"
interval="$work/interval"
make_graph "$interval"
# 起点は generated.at（2026-01-01）。ちょうど 90 日後は挙げない。
sed -i 's|^stale_after: .*|stale_after: "2026-04-01T00:00:00+09:00"|' "$interval/docs/sol.md"
# 起点は generated.at 以降の最新の human: の verified（2026-06-20）。エージェントの確認と generated.at より前の確認は起点を動かさない。
sed -i 's|^stale_after: .*|stale_after: "2026-09-18T00:00:01+09:00"|' "$interval/docs/sol-new.md"
sed -i 's|^generated:$|verified:\n  - by: "human:fixture"\n    at: "2026-05-01T00:00:00+09:00"\n  - by: "human:fixture"\n    at: "2026-06-20T00:00:00+09:00"\n  - by: "claude-code/fixture"\n    at: "2026-08-01T00:00:00+09:00"\ngenerated:|' "$interval/docs/sol-new.md"
item "$interval" sol-origin "$SOL_ORIGIN" solution "人の確認で起点が進んだ根" <<'YAML'
status: stable
stale_after: "2026-08-30T00:00:00+09:00"
generated:
  by: "human:fixture"
  at: "2026-01-01T00:00:00+09:00"
verified:
  - by: "human:fixture"
    at: "2026-06-01T00:00:00+09:00"
YAML
item "$interval" sol-dep "$SOL_DEP" solution "廃止した根" <<'YAML'
status: deprecated
stale_after: "2030-01-01T00:00:00+09:00"
generated:
  by: "human:fixture"
  at: "2026-01-01T00:00:00+09:00"
YAML
# 間隔の行の無い型は検査しない。
sed -i 's|^status: stable$|status: stable\nstale_after: "2030-01-01T00:00:00+09:00"|' "$interval/docs/uc.md"
write_intervals "$work/intervals-solution.tsv" solution:90

run_fresh env SARA_FRESH_ROOT="$interval" SARA_FRESH_INTERVALS="$work/intervals-solution.tsv" sara-fresh
assert_eq "stale_after が起点 + N 日より先の有効な item だけを挙げる" \
  "$SOL_NEW"$'\t'"新しい根"$'\t'"docs/sol-new.md" \
  "$(section_body "$h_interval" "$stdout_capture" | grep -v '^$')"
run_fresh env SARA_FRESH_ROOT="$interval" SARA_FRESH_INTERVALS="$work/intervals-solution.tsv" sara-fresh --json
assert_eq "--json の stale_after_beyond_interval の要素のキーは file / id / name" '["file,id,name"]' \
  "$(jq -c '[.stale_after_beyond_interval[] | keys | join(",")] | unique' <<<"$stdout_capture" 2>/dev/null)"
write_intervals "$work/intervals-use-case.tsv" solution:90 use_case:30
run_fresh env SARA_FRESH_ROOT="$interval" SARA_FRESH_INTERVALS="$work/intervals-use-case.tsv" sara-fresh --json
assert_eq "行を足した型は検査する" "$SOL_NEW,$UC" \
  "$(jq -r '[.stale_after_beyond_interval[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"

# 既定のパスの TSV を読み、SARA_FRESH_INTERVALS はそれに代わり、ファイルが無ければ検査しない。
write_intervals "$interval/dev/tests/stale-after-intervals.tsv" solution:90
run_fresh env SARA_FRESH_ROOT="$interval" sara-fresh --json
assert_eq "既定のパスの間隔の TSV を読む" "$SOL_NEW" \
  "$(jq -r '[.stale_after_beyond_interval[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"
write_intervals "$work/intervals-header-only.tsv"
run_fresh env SARA_FRESH_ROOT="$interval" SARA_FRESH_INTERVALS="$work/intervals-header-only.tsv" sara-fresh --json
assert_eq "SARA_FRESH_INTERVALS のヘッダだけの TSV が既定のパスに代わる" "0" \
  "$(jq -r '.stale_after_beyond_interval | length' <<<"$stdout_capture" 2>/dev/null)"
run_fresh env SARA_FRESH_ROOT="$interval" SARA_FRESH_INTERVALS="$work/no-such.tsv" sara-fresh --json
assert_eq "SARA_FRESH_INTERVALS のファイルが無ければ間隔を検査しない" "0" \
  "$(jq -r '.stale_after_beyond_interval | length' <<<"$stdout_capture" 2>/dev/null)"

# --- 4. 列挙が空なら exit 0 ----------------------------------------------------

clean="$work/clean"
make_graph "$clean"
rm "$clean"/docs/{req-stale,req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,uc-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$clean"

run_fresh env SARA_FRESH_ROOT="$clean" sara-fresh
assert_eq "列挙が空なら exit 0" 0 "$status_capture"
assert_eq "空の節は「なし」と出す" 6 "$(grep -c '^なし$' <<<"$stdout_capture")"

run_fresh env SARA_FRESH_ROOT="$clean" sara-fresh --json
assert_eq "--json でも列挙が空なら exit 0 で 6 配列が空" '0:{"stale":[],"unverified_high_risk":[],"unverified_validation":[],"expired":[],"stale_after_beyond_interval":[],"review_candidates":[]}' \
  "$status_capture:$(jq -c '.' <<<"$stdout_capture" 2>/dev/null)"

# 見直しの候補だけが残っても exit 0 のまま、一覧には出す。
only_candidate="$work/only-candidate"
make_graph "$only_candidate"
rm "$only_candidate"/docs/{req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,uc-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$only_candidate"
run_fresh env SARA_FRESH_ROOT="$only_candidate" sara-fresh --json
assert_eq "見直しの候補だけなら exit 0" "0:$REQ_STALE" \
  "$status_capture:$(jq -r '[.review_candidates[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"

# 人の確認のあとに refines の上流が新しくなった use_case だけが残っても exit 1 になる。
only_stale="$work/only-stale"
make_graph "$only_stale"
rm "$only_stale"/docs/{req-stale,req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$only_stale"
sed -i 's|^generated:$|verified:\n  - by: "human:fixture"\n    at: "2026-03-01T00:00:00+09:00"\ngenerated:|' "$only_stale/docs/uc-old.md"
run_fresh env SARA_FRESH_ROOT="$only_stale" sara-fresh --json
assert_eq "再確認待ちだけで exit 1" "1:$UC_OLD" \
  "$status_capture:$(jq -r '[.[] | .[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"

# --- 4b. 据え置きの記録の読み取り -----------------------------------------------

kept="$work/kept"
make_graph "$kept"
keep_file="$kept/.mitodoke/keep.toml"
mkdir -p "$(dirname "$keep_file")"
# <下流の ID> <上流の ID> <上流の generated.at> の記録を出す。
keep_entry() {
  printf '[[records]]\nitem = "%s"\nupstream = "%s"\ngenerated_at = "%s"\nby = "claude-code/fixture"\nat = "2026-06-01T00:00:00+09:00"\nreason = "理由"\n' "$1" "$2" "$3"
}
# UC は同じ時刻を別のオフセットで書き、UC_NEW は上流がもう一度変わる前の時刻にする。外れた辺と、同じ上流を指す消えた item の記録も置く。
REQ_GONE="REQ-deadbeef-0000-4000-8000-000000000000"
{
  keep_entry "$REQ_TWO" "$UC" "2026-02-28T15:00:00Z"
  keep_entry "$REQ_TWO" "$UC_NEW" "2026-03-04T00:00:00+09:00"
  keep_entry "$REQ_TWO" "$SOL" "2026-01-01T00:00:00+09:00"
  keep_entry "$REQ_GONE" "$UC" "2026-03-01T00:00:00+09:00"
} >"$keep_file"
run_fresh env SARA_FRESH_ROOT="$kept" sara-fresh --json
assert_eq "上流の generated.at と同じ時刻の記録だけを kept に添え、候補は残す" \
  "[[\"$UC\",{\"by\":\"claude-code/fixture\",\"at\":\"2026-06-01T00:00:00+09:00\",\"reason\":\"理由\"}],[\"$UC_NEW\",null]]" \
  "$(jq -c --arg id "$REQ_TWO" '[.review_candidates[] | select(.id == $id) | .upstreams[] | [.id, .kept]]' <<<"$stdout_capture" 2>/dev/null)"
run_fresh env SARA_FRESH_ROOT="$kept" sara-fresh
assert_eq "text の行の末尾に、記録のある上流の ID を出す" \
  "$REQ_TWO"$'\t'"docs/req-two.md"$'\t'"$UC,$UC_NEW"$'\t'"$UC" "$(section_body "$h_candidates" "$stdout_capture" | grep "^$REQ_TWO")"
assert_eq "別の下流の記録は、同じ上流でも添えない" "$REQ_STALE"$'\t'"docs/req-stale.md"$'\t'"$UC"$'\t' \
  "$(section_body "$h_candidates" "$stdout_capture" | grep "^$REQ_STALE")"

# <ラベル> <記録のファイルの中身>。記録が 0 件のファイルは、記録の無いときと同じ結果になる。
run_fresh env SARA_FRESH_ROOT="$base" sara-fresh --json
no_records="$status_capture:$stdout_capture"
expect_no_records() {
  printf '%b' "$2" >"$keep_file"
  run_fresh env SARA_FRESH_ROOT="$kept" sara-fresh --json
  assert_eq "$1 は記録が 0 件として受け付ける" "$no_records" "$status_capture:$stdout_capture"
}
expect_no_records "空の据え置きの記録" ''
expect_no_records "コメントだけの据え置きの記録" '# 記録は無い\n'
expect_no_records "records が空の配列の据え置きの記録" 'records = []\n'

# 欠けの無いグラフで、人の確認の欠けだけが残っても exit 1 になる。
only_unverified="$work/only-unverified"
make_graph "$only_unverified"
rm "$only_unverified"/docs/{req-stale,req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,uc-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$only_unverified"
sed -i '/^verified:$/,/^    at:/d' "$only_unverified/docs/uc-new.md"
run_fresh env SARA_FRESH_ROOT="$only_unverified" sara-fresh --json
assert_eq "人の確認の無い use_case だけで exit 1" "1:$UC_NEW" \
  "$status_capture:$(jq -r '[.stale, .unverified_high_risk, .expired, .stale_after_beyond_interval, .unverified_validation | .[].id] | join(",")' <<<"$stdout_capture" 2>/dev/null)"

# 欠けの無いグラフで、期限切れだけ・間隔の超過だけが残っても exit 1 になる。
only_expired="$work/only-expired"
make_graph "$only_expired"
rm "$only_expired"/docs/{req-stale,req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,uc-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$only_expired"
sed -i 's|^stale_after: .*|stale_after: "2026-06-01T00:00:00+09:00"|' "$only_expired/docs/sol.md"
run_fresh env SARA_FRESH_ROOT="$only_expired" sara-fresh --json
assert_eq "期限切れだけで exit 1" "1:1:0" \
  "$status_capture:$(jq -r '"\(.expired | length):\(.stale_after_beyond_interval | length)"' <<<"$stdout_capture" 2>/dev/null)"
sed -i 's|^stale_after: .*|stale_after: "2026-12-31T00:00:00+09:00"|' "$only_expired/docs/sol.md"
run_fresh env SARA_FRESH_ROOT="$only_expired" sara-fresh --json
assert_eq "間隔の超過だけで exit 1" "1:0:1" \
  "$status_capture:$(jq -r '"\(.expired | length):\(.stale_after_beyond_interval | length)"' <<<"$stdout_capture" 2>/dev/null)"

# --- 5. exit 2 -----------------------------------------------------------------

expect_exit2() {
  local label=$1
  shift
  run_fresh "$@"
  if [[ "$status_capture" -eq 2 && -z "$stdout_capture" ]]; then
    pass "$label は一覧を出さずに exit 2"
  else
    fault "$label は一覧を出さずに exit 2（実際: exit=$status_capture stdout=$stdout_capture）"
  fi
}

broken="$work/broken"
make_graph "$broken"
item "$broken" broken TC-99990009-0000-4000-8000-00000000000b test_condition "壊れた参照を持つテスト条件" <<'YAML'
status: stable
mitigates:
  - "RISK-deadbeef-0000-4000-8000-00000000000c"
generated:
  by: "claude-code/fixture"
  at: "2026-05-01T00:00:00+09:00"
YAML
expect_exit2 "sara check が失敗するグラフ" env SARA_FRESH_ROOT="$broken" sara-fresh

no_generated="$work/no-generated"
make_graph "$no_generated"
sed -i '/^generated:$/,/^  at:/d' "$no_generated/docs/req-fresh.md"
expect_exit2 "generated.at を持たない item" env SARA_FRESH_ROOT="$no_generated" sara-fresh

bad_at="$work/bad-at"
make_graph "$bad_at"
sed -i 's/^  at: "2026-04-01T00:00:00+09:00"$/  at: "2026-04-01 00:00"/' "$bad_at/docs/req-fresh.md"
expect_exit2 "時刻として読めない at" env SARA_FRESH_ROOT="$bad_at" sara-fresh

not_list="$work/not-list"
make_graph "$not_list"
sed -i '/^verified:$/,$d' "$not_list/docs/req-ver-after.md"
printf 'verified: "human:fixture"\n---\n# 確認で基準時刻が進んだ要求\n' >>"$not_list/docs/req-ver-after.md"
expect_exit2 "verified がリストでない item" env SARA_FRESH_ROOT="$not_list" sara-fresh

bad_verified_at="$work/bad-verified-at"
make_graph "$bad_verified_at"
sed -i 's/^    at: "2026-03-15T00:00:00+09:00"$/    at: "soon"/' "$bad_verified_at/docs/req-ver-after.md"
expect_exit2 "verified の at を時刻として読めない item" env SARA_FRESH_ROOT="$bad_verified_at" sara-fresh
assert_has "verified の at を読めない item のファイル名を stderr に挙げる" '^  \./docs/req-ver-after\.md: verified の at' \
  "$(env SARA_FRESH_ROOT="$bad_verified_at" sara-fresh 2>&1 >/dev/null)"

bad_stale_after="$work/bad-stale-after"
make_graph "$bad_stale_after"
sed -i 's|^stale_after: .*|stale_after: "TBD"|' "$bad_stale_after/docs/sol.md"
expect_exit2 "stale_after を時刻として読めない item" env SARA_FRESH_ROOT="$bad_stale_after" sara-fresh
assert_has "stale_after を読めない item のファイル名を stderr に挙げる" '^  \./docs/sol\.md: stale_after' \
  "$(env SARA_FRESH_ROOT="$bad_stale_after" sara-fresh 2>&1 >/dev/null)"

# <ラベル> <記録のファイルの中身>。
expect_bad_keep() {
  printf '%s\n' "$2" >"$keep_file"
  expect_exit2 "$1" env SARA_FRESH_ROOT="$kept" sara-fresh
}
one_entry="$(keep_entry "$REQ_TWO" "$UC" "2026-03-01T00:00:00+09:00")"
expect_bad_keep "TOML として読めない据え置きの記録" '[[records]'
expect_bad_keep "YAML で書いた据え置きの記録" 'records: []'
expect_bad_keep "records が文字列の据え置きの記録" 'records = "x"'
expect_bad_keep "records が表 1 つの据え置きの記録" "$(sed 's/^\[\[records\]\]$/[records]/' <<<"$one_entry")"
expect_bad_keep "要素のキーが欠ける据え置きの記録" "$(grep -v '^reason' <<<"$one_entry")"
expect_bad_keep "item が空の据え置きの記録" "$(keep_entry "" "$UC" "2026-03-01T00:00:00+09:00")"
expect_bad_keep "upstream が空の据え置きの記録" "$(keep_entry "$REQ_TWO" "" "2026-03-01T00:00:00+09:00")"
expect_bad_keep "by が空の据え置きの記録" "$(sed 's/^by = .*/by = ""/' <<<"$one_entry")"
expect_bad_keep "理由が空の据え置きの記録" "$(sed 's/理由//' <<<"$one_entry")"
expect_bad_keep "理由が空白だけの据え置きの記録" "$(sed 's/理由/ 　\\n/' <<<"$one_entry")"
expect_bad_keep "理由が文字列でない据え置きの記録" "$(sed 's/"理由"/1/' <<<"$one_entry")"
expect_bad_keep "時刻を読めない据え置きの記録" "$(keep_entry "$REQ_TWO" "$UC" "soon")"
expect_bad_keep "at を時刻として読めない据え置きの記録" "$(sed 's/^at = .*/at = "soon"/' <<<"$one_entry")"
expect_bad_keep "generated_at が日時の型の据え置きの記録" "$(sed 's/^generated_at = "\(.*\)"$/generated_at = \1/' <<<"$one_entry")"
expect_bad_keep "at が日時の型の据え置きの記録" "$(sed 's/^at = "\(.*\)"$/at = \1/' <<<"$one_entry")"
expect_bad_keep "トップレベルに定めていないキーを持つ据え置きの記録" "$(printf 'note = "x"\n%s' "$one_entry")"
expect_bad_keep "records が無く、定めていないキーを持つ据え置きの記録" 'record = []'
expect_bad_keep "同じ下流と上流の組を 2 度持つ据え置きの記録" "$one_entry"$'\n'"$(keep_entry "$REQ_TWO" "$UC" "2026-03-02T00:00:00+09:00")"
assert_has "重なる組を stderr に挙げる" "item $REQ_TWO と upstream $UC" \
  "$(env SARA_FRESH_ROOT="$kept" sara-fresh 2>&1 >/dev/null)"
# 消えた item への記録も、形は確かめる。
expect_bad_keep "消えた item への記録に定めていないキーを持つ据え置きの記録" \
  "$one_entry"$'\n'"$(keep_entry "$REQ_GONE" "$UC" "2026-03-01T00:00:00+09:00")"$'\nnote = "x"'
bad_keep_err="$(env SARA_FRESH_ROOT="$kept" sara-fresh 2>&1 >/dev/null)"
assert_has "決まった形でない記録は stderr にファイルのパスを挙げる" '\.mitodoke/keep\.toml' "$bad_keep_err"
assert_has "決まった形でない記録は stderr に何件めかを挙げる" '^  2 件め' "$bad_keep_err"

expect_exit2 "時刻として読めない SARA_FRESH_NOW" env SARA_FRESH_ROOT="$base" SARA_FRESH_NOW="tomorrow" sara-fresh
assert_has "読めない SARA_FRESH_NOW は stderr でその旨を知らせる" 'SARA_FRESH_NOW' \
  "$(env SARA_FRESH_ROOT="$base" SARA_FRESH_NOW="tomorrow" sara-fresh 2>&1 >/dev/null)"

# 偽の sara で JSON の形の異常を再現する。shebang はサンドボックスに /usr/bin/env が無いため実行中の bash の絶対パスを埋め込む。
fake_sara() {
  {
    printf '#!%s\n' "$BASH"
    printf "printf %%s '%s'\n" "$2"
  } >"$1"
  chmod +x "$1"
}

# sara check が受け付けても yq が読めない frontmatter は、偽の sara で item として渡して再現する。
bad_yaml="$work/bad-yaml"
mkdir -p "$bad_yaml/docs"
printf -- '---\nverified: [\n---\n# 壊れた frontmatter\n' >"$bad_yaml/docs/bad.md"
fake_sara "$work/fake-bad-yaml" '{"valid": true, "items": [{"id": "SOL-5011a001-0000-4000-8000-000000000001", "type": "solution", "name": "x", "file": "./docs/bad.md", "relations": {}, "fields": {"status": "stable"}}]}'
expect_exit2 "frontmatter を YAML として読めない item" env SARA_FRESH_ROOT="$bad_yaml" SARA_FRESH_SARA="$work/fake-bad-yaml" sara-fresh
yaml_err="$(env SARA_FRESH_ROOT="$bad_yaml" SARA_FRESH_SARA="$work/fake-bad-yaml" sara-fresh 2>&1 >/dev/null)"
assert_has "YAML として読めない item は stderr でその旨を知らせる" 'YAML として読めない' "$yaml_err"
assert_has "YAML として読めない item の名前を stderr に挙げる" '^  \./docs/bad\.md$' "$yaml_err"

fake_sara "$work/fake-noitems" '{}'
expect_exit2 ".items 配列が無い JSON" env SARA_FRESH_ROOT="$base" SARA_FRESH_SARA="$work/fake-noitems" sara-fresh

fake_sara "$work/fake-invalid" '{"items": [], "valid": false}'
expect_exit2 "exit 0 でも valid: false の JSON" env SARA_FRESH_ROOT="$base" SARA_FRESH_SARA="$work/fake-invalid" sara-fresh

fake_sara "$work/fake-empty" '{"items": [], "valid": true}'
run_fresh env SARA_FRESH_ROOT="$base" SARA_FRESH_SARA="$work/fake-empty" sara-fresh --json
assert_eq "item が 0 件なら exit 0" '0:{"stale":[],"unverified_high_risk":[],"unverified_validation":[],"expired":[],"stale_after_beyond_interval":[],"review_candidates":[]}' \
  "$status_capture:$(jq -c '.' <<<"$stdout_capture" 2>/dev/null)"

# --- 6. 走査先をリポジトリルート基準で解決する ---------------------------------

gitrepo="$work/gitrepo"
make_graph "$gitrepo"
git -C "$gitrepo" init -q
mkdir -p "$gitrepo/sub"
sub_status=0
(cd "$gitrepo/sub" && sara-fresh >/dev/null 2>&1) || sub_status=$?
assert_eq "サブディレクトリから叩いても git ルートのグラフを対象にする（列挙あり = exit 1）" 1 "$sub_status"

# --- 7. 節 2: --base との差分で generated の更新漏れ -----------------------------

h_gen='## generated の更新漏れ（base との差分で本文が変わったのに generated.at が変わっていない item）'

# 利用者の git 設定（署名・既定ブランチ）に左右されないようにする。
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
# g は $grepo の git を叩く。
g() { git -C "$grepo" -c user.name=fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false "$@"; }

# 節 1・節 3 が空のグラフで、節 2 だけが exit code を決める側を確かめる。
grepo="$work/diffclean"
make_graph "$grepo"
rm "$grepo"/docs/{req-stale,req-ver-before,req-two,risk-old,tc-old,case-old,dsg-old,uc-old,risk-none,risk-agent,risk-human-before}.md
verify_upper "$grepo"
printf '\n本文 の 行。\n' >>"$grepo/docs/req-fresh.md"
g init -q -b main
g add -A
g commit -q -m base
run_fresh env SARA_FRESH_ROOT="$grepo" sara-fresh --base main
assert_eq "--base で全節が空なら exit 0" 0 "$status_capture"
assert_eq "--base で空の 7 節は「なし」と出す" 7 "$(grep -c '^なし$' <<<"$stdout_capture")"
run_fresh env SARA_FRESH_ROOT="$grepo" sara-fresh --base main --json
assert_eq "--base の --json で全節が空なら exit 0 で 7 配列が空" '0:{"stale":[],"generated_not_updated":[],"unverified_high_risk":[],"unverified_validation":[],"expired":[],"stale_after_beyond_interval":[],"review_candidates":[]}' \
  "$status_capture:$(jq -c '.' <<<"$stdout_capture" 2>/dev/null)"
printf '本文を足した。\n' >>"$grepo/docs/req-fresh.md"
run_fresh env SARA_FRESH_ROOT="$grepo" sara-fresh --base main
assert_eq "節 2 だけが空でなければ exit 1" 1 "$status_capture"

diffrepo="$work/diffrepo"
grepo="$diffrepo"
make_graph "$diffrepo"
for f in req-stale req-fresh req-equal req-offset req-ver-before req-dep-up req-dep-down risk-old risk-medium tc-old; do
  printf '\n本文 の 行。\n' >>"$diffrepo/docs/$f.md"
done
printf '\n```bash\n# 例のコメント\n```\n' >>"$diffrepo/docs/uc-new.md"
printf '\n```text\nコード\n```\n# 閉じたフェンスの後ろの見出し\n' >>"$diffrepo/docs/req-offset.md"
printf -- '- ステータス: stable\n' >>"$diffrepo/docs/req-ver-after.md"
g init -q -b main
g add -A
g commit -q -m base
g checkout -q -b topic

# コミット済みの変更。
printf '本文を足した。\n' >>"$diffrepo/docs/req-stale.md"
printf '本文を足した。\n' >>"$diffrepo/docs/req-fresh.md"
sed -i 's/^  at: "2026-04-01T00:00:00+09:00"$/  at: "2026-04-02T00:00:00+09:00"/' "$diffrepo/docs/req-fresh.md"
sed -i 's|^  by: "claude-code/fixture"$|  by: "claude-code/other"|' "$diffrepo/docs/req-equal.md"
sed -i 's/^# オフセット違いで新しい要求$/# 見出しだけ変えた要求/' "$diffrepo/docs/req-offset.md"
sed -i 's/^# 閉じたフェンスの後ろの見出し$/# 閉じたフェンスの後ろで変えた見出し/' "$diffrepo/docs/req-offset.md"
sed -i 's/^- ステータス: stable$/- ステータス: deprecated/' "$diffrepo/docs/req-ver-after.md"
sed -i 's/^本文 の 行。$/  本文の行。  /' "$diffrepo/docs/req-ver-before.md"
printf '\n\n' >>"$diffrepo/docs/req-ver-before.md"
sed -i 's/^# 例のコメント$/# 変えたコメント/' "$diffrepo/docs/uc-new.md"
printf '本文を足した。\n' >>"$diffrepo/docs/req-dep-down.md"
REQ_NEW="REQ-aaaa000b-0000-4000-8000-00000000001a"
item "$diffrepo" req-new "$REQ_NEW" requirement "新しく足した要求" <<YAML
status: stable
derives_from:
  - "$UC"
$req_spec
generated:
  by: "claude-code/fixture"
  at: "2026-01-01T00:00:00+09:00"
YAML
printf '\n新しい本文。\n' >>"$diffrepo/docs/req-new.md"
g rm -q docs/req-two.md
g mv docs/req-dep-up.md docs/req-moved.md
printf '改名で本文も変えた。\n' >>"$diffrepo/docs/req-moved.md"
g add -A
g commit -q -m topic

# 分岐のあとに base 側だけで本文を変える。比べる相手は base の先端でなく merge-base。
g checkout -q main
printf 'base 側で本文を足した。\n' >>"$diffrepo/docs/risk-medium.md"
g commit -q -am 'base moves on'
g checkout -q topic

# 未コミットの変更（作業ツリーの改名を含む）。
printf '未コミットの本文。\n' >>"$diffrepo/docs/risk-old.md"
mv "$diffrepo/docs/tc-old.md" "$diffrepo/docs/tc-moved.md"
printf '未コミットの改名で本文も変えた。\n' >>"$diffrepo/docs/tc-moved.md"

run_fresh env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base main
out="$stdout_capture"
assert_eq "--base で更新漏れがあれば exit 1" 1 "$status_capture"
assert_eq "--base では見出しを 7 つ、節の番号順に出す" "$(printf '%s\n' "$h_stale" "$h_gen" "$h_risk" "$h_validation" "$h_expired" "$h_interval" "$h_candidates")" "$(grep '^## ' <<<"$out")"

sec_gen="$(section_body "$h_gen" "$out")"
assert_has "本文を変えて generated.at を据え置いた item を挙げる" "^$REQ_STALE"$'\t' "$sec_gen"
assert_lacks "本文と generated.at を両方変えた item を挙げない" "^$REQ_FRESH" "$sec_gen"
assert_lacks "frontmatter だけ変えた item を挙げない" "^$REQ_EQUAL" "$sec_gen"
assert_lacks "H1 だけ変えた item を挙げない（閉じたフェンスの後ろの H1 を含む）" "^$REQ_OFFSET" "$sec_gen"
assert_lacks "- ステータス: の行だけ変えた item を挙げない" "^$REQ_VER_AFTER" "$sec_gen"
assert_lacks "空白だけ変えた item を挙げない" "^$REQ_VER_BEFORE" "$sec_gen"
assert_lacks "新規の item を挙げない" "^$REQ_NEW" "$sec_gen"
assert_lacks "削除した item を挙げない" "^$REQ_TWO" "$sec_gen"
assert_lacks "deprecated の item を挙げない" "^$REQ_DEP_DOWN" "$sec_gen"
assert_lacks "分岐のあとに base 側だけで変えた item を挙げない（merge-base と比べる）" "^$RISK_MEDIUM" "$sec_gen"
assert_has "コードフェンスの中の # の行だけ変えた item を挙げる" "^$UC_NEW"$'\t' "$sec_gen"
assert_eq "改名して本文を変えた item を新しいパスで挙げる" \
  "$REQ_DEP_UP"$'\t'"廃止した上流を指す要求"$'\t'"docs/req-moved.md" \
  "$(grep "^$REQ_DEP_UP" <<<"$sec_gen")"
assert_has "未コミットの本文の変更を挙げる" "^$RISK_OLD"$'\t' "$sec_gen"
assert_has "未コミットの改名で本文を変えた item を挙げる" "^$TC_OLD"$'\t'".*"$'\t'"docs/tc-moved.md$" "$sec_gen"
assert_eq "節 2 の行は <フル ID>\\t<name>\\t<file> の形" \
  "$REQ_STALE"$'\t'"上流より古い要求"$'\t'"docs/req-stale.md" \
  "$(grep "^$REQ_STALE" <<<"$sec_gen")"

run_fresh env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base main --json
json="$stdout_capture"
assert_eq "--base の --json は generated_not_updated のキーを足す" "expired,generated_not_updated,review_candidates,stale,stale_after_beyond_interval,unverified_high_risk,unverified_validation" \
  "$(jq -r 'keys | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "generated_not_updated は 5 件を ID 順に並べる" "$REQ_STALE,$REQ_DEP_UP,$RISK_OLD,$TC_OLD,$UC_NEW" \
  "$(jq -r '[.generated_not_updated[].id] | join(",")' <<<"$json" 2>/dev/null)"
assert_eq "generated_not_updated の要素のキーは file / id / name" '["file,id,name"]' \
  "$(jq -c '[.generated_not_updated[] | keys | join(",")] | unique' <<<"$json" 2>/dev/null)"

run_fresh env SARA_FRESH_ROOT="$diffrepo" sara-fresh
assert_eq "--base が無ければ節 2 を出さない" "$(printf '%s\n' "$h_stale" "$h_risk" "$h_validation" "$h_expired" "$h_interval" "$h_candidates")" "$(grep '^## ' <<<"$stdout_capture")"

expect_exit2 "解決できない --base の ref" env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base no-such-ref
assert_has "解決できない ref は stderr に ref を挙げる" 'no-such-ref' \
  "$(env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base no-such-ref 2>&1 >/dev/null)"
g branch lonely "$(g commit-tree "$(g mktree </dev/null)" -m lonely)"
expect_exit2 "HEAD との merge-base が無い --base の ref" env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base lonely
assert_has "merge-base が無いときは stderr でその旨を知らせる" 'merge-base' \
  "$(env SARA_FRESH_ROOT="$diffrepo" sara-fresh --base lonely 2>&1 >/dev/null)"

# --- 7b. 節 2: test_condition の対の JSON ----------------------------------------

cfd_json='{"technique":"cfd","causes":[{"name":"入力","classes":[{"name":"文字","kind":"valid"},{"name":"空","kind":"invalid"}]}],"effects":[{"name":"受理","valid":true},{"name":"拒否","valid":false}],"flows":[{"path":[{"cause":"入力","class":"文字"}],"effect":"受理"},{"path":[{"cause":"入力","class":"空"}],"effect":"拒否"}],"coverage":"すべての経路"}'

# <リポジトリ> <slug> <ID> <technique> の test_condition を書く。technique が空なら書かない。
tcond() {
  item "$1" "$2" "$3" test_condition "対の JSON の $2" <<YAML
status: stable
${4:+technique: $4}
mitigates:
  - "$RISK_NONE"
generated:
  by: "claude-code/fixture"
  at: "2026-04-15T00:00:00+09:00"
YAML
}

# <リポジトリ> <slug> の対の JSON を、標準入力の jq のフィルタで cfd_json から作る。
tjson() { jq "$(cat)" <<<"$cfd_json" >"$1/docs/$2.test-design.json"; }

jrepo="$work/jsonrepo"
grepo="$jrepo"
make_graph "$jrepo"
TC_J_EDIT="TC-33330002-0000-4000-8000-000000000060"
TC_J_GEN="TC-33330003-0000-4000-8000-000000000061"
TC_J_ADD="TC-33330004-0000-4000-8000-000000000062"
TC_J_DEL="TC-33330005-0000-4000-8000-000000000063"
TC_J_FMT="TC-33330006-0000-4000-8000-000000000064"
TC_J_ORDER="TC-33330007-0000-4000-8000-000000000065"
TC_J_REN="TC-33330008-0000-4000-8000-000000000066"
TC_J_UNTRACKED="TC-33330009-0000-4000-8000-000000000067"
TC_J_RENEDIT="TC-3333000a-0000-4000-8000-000000000068"
TC_J_MDONLY="TC-3333000b-0000-4000-8000-000000000069"
for t in edit:$TC_J_EDIT:cfd gen:$TC_J_GEN:cfd add:$TC_J_ADD: del:$TC_J_DEL:cfd fmt:$TC_J_FMT:cfd \
  order:$TC_J_ORDER:cfd ren:$TC_J_REN:cfd untracked:$TC_J_UNTRACKED: renedit:$TC_J_RENEDIT:cfd mdonly:$TC_J_MDONLY:cfd; do
  IFS=: read -r slug id tech <<<"$t"
  tcond "$jrepo" "tc-j-$slug" "$id" "$tech"
  [[ -z "$tech" ]] || tjson "$jrepo" "tc-j-$slug" <<<'.'
done
g init -q -b main
g add -A
g commit -q -m base
g checkout -q -b topic

tjson "$jrepo" tc-j-edit <<<'.coverage = "経路の半分"'
tjson "$jrepo" tc-j-gen <<<'.coverage = "経路の半分"'
sed -i 's/^  at: "2026-04-15T00:00:00+09:00"$/  at: "2026-04-16T00:00:00+09:00"/' "$jrepo/docs/tc-j-gen.md"
sed -i 's/^status: stable$/status: stable\ntechnique: cfd/' "$jrepo/docs/tc-j-add.md"
tjson "$jrepo" tc-j-add <<<'.'
# tc-j-add と同じ中身の JSON を消し、git が改名とみなす組でも消した側を数えることを確かめる。
sed -i '/^technique: cfd$/d' "$jrepo/docs/tc-j-del.md"
g rm -q docs/tc-j-del.test-design.json
jq --tab '{coverage, flows, effects, causes, technique}' "$jrepo/docs/tc-j-fmt.test-design.json" >"$jrepo/docs/fmt.tmp"
mv "$jrepo/docs/fmt.tmp" "$jrepo/docs/tc-j-fmt.test-design.json"
tjson "$jrepo" tc-j-order <<<'.flows |= reverse'
g add -A
g commit -q -m topic
g mv docs/tc-j-ren.md docs/tc-j-renamed.md
g mv docs/tc-j-ren.test-design.json docs/tc-j-renamed.test-design.json
g mv docs/tc-j-renedit.md docs/tc-j-renedited.md
g mv docs/tc-j-renedit.test-design.json docs/tc-j-renedited.test-design.json
tjson "$jrepo" tc-j-renedited <<<'.coverage = "経路の半分"'
g mv docs/tc-j-mdonly.md docs/tc-j-mdmoved.md
# test_condition でない item の隣の JSON は数えない。
tjson "$jrepo" req-equal <<<'.'
sed -i 's/^status: stable$/status: stable\ntechnique: cfd/' "$jrepo/docs/tc-j-untracked.md"
tjson "$jrepo" tc-j-untracked <<<'.'

run_fresh env SARA_FRESH_ROOT="$jrepo" sara-fresh --base main
sec_gen="$(section_body "$h_gen" "$stdout_capture")"
assert_has "対の JSON だけを変えた test_condition を挙げる" "^$TC_J_EDIT"$'\t' "$sec_gen"
assert_lacks "対の JSON を変えて generated.at も変えた test_condition を挙げない" "^$TC_J_GEN" "$sec_gen"
assert_has "対の JSON を加えた test_condition を挙げる" "^$TC_J_ADD"$'\t' "$sec_gen"
assert_has "対の JSON を消した test_condition を挙げる" "^$TC_J_DEL"$'\t' "$sec_gen"
assert_lacks "対の JSON のキーの順と空白だけを変えた test_condition を挙げない" "^$TC_J_FMT" "$sec_gen"
assert_has "対の JSON の配列の順を変えた test_condition を挙げる" "^$TC_J_ORDER"$'\t' "$sec_gen"
assert_lacks "Markdown と対の JSON を一緒に改名して中身が同じ test_condition を挙げない" "^$TC_J_REN" "$sec_gen"
assert_has "git が追跡していない対の JSON を置いた test_condition を挙げる" "^$TC_J_UNTRACKED"$'\t' "$sec_gen"
assert_has "Markdown と対の JSON を一緒に改名して JSON の中身を変えた test_condition を挙げる" "^$TC_J_RENEDIT"$'\t' "$sec_gen"
assert_has "Markdown だけを改名して対の JSON を旧パスに残した test_condition を挙げる" "^$TC_J_MDONLY"$'\t' "$sec_gen"
assert_lacks "test_condition でない item の隣の JSON を数えない" "^$REQ_EQUAL" "$sec_gen"

printf '{"technique":' >"$jrepo/docs/tc-j-fmt.test-design.json"
expect_exit2 "JSON として読めない対の JSON" env SARA_FRESH_ROOT="$jrepo" sara-fresh --base main
assert_has "読めない対の JSON は stderr にパスを挙げる" 'tc-j-fmt\.test-design\.json' \
  "$(env SARA_FRESH_ROOT="$jrepo" sara-fresh --base main 2>&1 >/dev/null)"
: >"$jrepo/docs/tc-j-fmt.test-design.json"
expect_exit2 "空の対の JSON" env SARA_FRESH_ROOT="$jrepo" sara-fresh --base main
printf '{}{}' >"$jrepo/docs/tc-j-fmt.test-design.json"
expect_exit2 "値を 2 つ持つ対の JSON" env SARA_FRESH_ROOT="$jrepo" sara-fresh --base main

# merge-base 側の対の JSON が読めない。
grepo="$work/jsonbroken"
make_graph "$grepo"
tcond "$grepo" tc-j-broken "$TC_J_EDIT" cfd
printf '{"technique":' >"$grepo/docs/tc-j-broken.test-design.json"
g init -q -b main
g add -A
g commit -q -m base
tjson "$grepo" tc-j-broken <<<'.'
expect_exit2 "merge-base 側で JSON として読めない対の JSON" env SARA_FRESH_ROOT="$grepo" sara-fresh --base main
assert_has "merge-base 側の読めない対の JSON は stderr にパスを挙げる" 'merge-base の docs/tc-j-broken\.test-design\.json' \
  "$(env SARA_FRESH_ROOT="$grepo" sara-fresh --base main 2>&1 >/dev/null)"

# base と比べない対の JSON は、読めなくても読まない。Markdown だけを変えた item で確かめる。
TC_J_IDLE="TC-3333000c-0000-4000-8000-00000000006a"
grepo="$work/jsonidle"
make_graph "$grepo"
tcond "$grepo" tc-j-idle "$TC_J_IDLE" cfd
printf '{"technique":' >"$grepo/docs/tc-j-idle.test-design.json"
g init -q -b main
g add -A
g commit -q -m base
printf '\n本文 の 行。\n' >>"$grepo/docs/tc-j-idle.md"
run_fresh env SARA_FRESH_ROOT="$grepo" sara-fresh --base main
assert_eq "base と比べない対の JSON は読めなくても exit 2 にせず、列挙があるので exit 1 で終える" 1 "$status_capture"
assert_has "Markdown だけを変えた test_condition は、変わっていない対の JSON を読まずに挙げる" "^$TC_J_IDLE"$'\t' \
  "$(section_body "$h_gen" "$stdout_capture")"

# --- 8. 引数 -------------------------------------------------------------------

run_fresh sara-fresh --help
assert_eq "--help は exit 0" 0 "$status_capture"

usage_status=0
usage_err="$(sara-fresh --bogus 2>&1 >/dev/null)" || usage_status=$?
assert_eq "未知の引数は exit 2" 2 "$usage_status"
assert_has "未知の引数では usage を出す" '^usage: sara-fresh' "$usage_err"

run_fresh sara-fresh --json extra
assert_eq "引数過多は exit 2" 2 "$status_capture"

base_status=0
base_err="$(sara-fresh --base 2>&1 >/dev/null)" || base_status=$?
assert_eq "--base に値が無ければ exit 2" 2 "$base_status"
assert_has "--base に値が無ければ usage を出す" '^usage: sara-fresh' "$base_err"

exit "$fail"
