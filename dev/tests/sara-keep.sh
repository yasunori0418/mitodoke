#!/usr/bin/env bash
# sara-keep（見直しの候補を更新せずそのままにする判断を記録するコマンド）の検証。
# 一時ディレクトリに git init したリポジトリで動かし、実物の docs/model.yaml を重ねる。
#
# 実行:
#   nix develop '.#sara' -c bash dev/tests/sara-keep.sh
set -uo pipefail

fail=0
pass() { printf 'ok   - %s\n' "$1"; }
fault() {
  printf 'FAIL - %s\n' "$1"
  fail=1
}

assert_eq() {
  if [[ "$2" == "$3" ]]; then
    pass "$1"
  else
    fault "$1（期待: $2 実際: $3）"
  fi
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

contract_root="$(git rev-parse --show-toplevel 2>/dev/null || printf '.')"
model_yaml="$contract_root/docs/model.yaml"
if [[ ! -f "$model_yaml" ]]; then
  fault "docs/model.yaml を解決できない（model.yaml=$model_yaml）"
  exit 1
fi

# 手元の git の設定を持ち込まず、fixture の stale_after が期限切れにならないよう現在時刻を固定する。
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export SARA_FRESH_NOW="2026-07-01T00:00:00+09:00"
export SARA_NEW_GENERATED_BY="claude-code/fixture"

# --- グラフの組み立て ----------------------------------------------------------

SOL="SOL-5011a001-0000-4000-8000-000000000001"
UC_1="UC-0ca11001-0000-4000-8000-000000000001"
UC_2="UC-0ca11002-0000-4000-8000-000000000002"
REQ_TWO="REQ-aaaa0001-0000-4000-8000-000000000001"
REQ_FRESH="REQ-aaaa0002-0000-4000-8000-000000000002"

# <ファイル名> <ID> <型> <name> <generated.at> の item を書く。frontmatter の残りは標準入力から受ける。
item() {
  {
    printf -- '---\nid: "%s"\ntype: %s\nname: "%s"\nstatus: stable\n' "$2" "$3" "$4"
    cat
    printf -- 'generated:\n  by: "claude-code/fixture"\n  at: "%s"\n---\n# %s\n' "$5" "$4"
  } >"$repo/docs/$1.md"
}

# UC_1 は SOL の変更で再確認待ち、REQ_TWO は 2 本の上流が新しい見直しの候補、REQ_FRESH はどちらでもない。
make_repo() {
  repo=$1
  mkdir -p "$repo/docs/sub"
  cp "$model_yaml" "$repo/model.yaml"
  cat >"$repo/sara.toml" <<'TOML'
model_schema = "model.yaml"

[repositories]
paths = ["./docs"]

[validation]
strict_mode = true
TOML
  item sol "$SOL" solution "根" "2026-04-01T00:00:00+09:00" <<<'stale_after: "2027-01-01T00:00:00+09:00"'
  item uc-1 "$UC_1" use_case "ユースケース 1" "2026-03-01T00:00:00+09:00" <<<"refines:
  - \"$SOL\""
  item uc-2 "$UC_2" use_case "ユースケース 2" "2026-05-01T00:00:00+09:00" <<<"refines:
  - \"$SOL\""
  item req-two "$REQ_TWO" requirement "上流が 2 本とも新しい要件" "2026-02-01T00:00:00+09:00" <<<"section: product-scope
derives_from:
  - \"$UC_2\"
  - \"$UC_1\""
  item req-fresh "$REQ_FRESH" requirement "上流より新しい要件" "2026-06-01T00:00:00+09:00" <<<"section: product-scope
derives_from:
  - \"$UC_1\""
  git -C "$repo" init -q -b main
  git -C "$repo" add -A
  git -C "$repo" -c user.name=f -c user.email=f@example.invalid commit -qm base
}

# <ディレクトリ> <sara-keep の引数...>。stdout・stderr・exit code を取る。
run_keep() {
  local dir=$1
  shift
  out="$(cd "$dir" && sara-keep "$@" 2>"$work/err")" && status=0 || status=$?
  err="$(<"$work/err")"
}

keep_text() { cat "$repo/.mitodoke/keep.toml"; }
# <yq の式>。REQ_TWO の記録の一覧に当てる。
record_of() { ID=$REQ_TWO yq -p=toml -o=json -I=0 "[.records[] | select(.item == strenv(ID))] | $1" "$repo/.mitodoke/keep.toml"; }
candidates() { SARA_FRESH_ROOT="$repo" sara-fresh --json 2>/dev/null; }

# --- 書き込み -------------------------------------------------------------------

make_repo "$work/write"
TZ=JST-9 run_keep "$repo" "$REQ_TWO" --reason $'理由の "文" # と: \\n \'\'\' 2 行目\n\t続き\\'
assert_eq "候補のある item は exit 0" 0 "$status"
assert_eq "書いたファイルのパスを出す" "file: .mitodoke/keep.toml" "$out"
assert_eq "トップレベルのキーは records だけ" '["records"]' "$(yq -p=toml -o=json -I=0 'keys' "$repo/.mitodoke/keep.toml")"
assert_eq "候補の上流のすべてを、上流の ID の順に書く" "[\"$UC_1\",\"$UC_2\"]" "$(record_of '[.[].upstream]')"
assert_eq "要素は item・upstream・generated_at・by・at・reason を持つ" '["item","upstream","generated_at","by","at","reason"]' "$(record_of '.[0] | keys')"
assert_eq "時刻を日時の型でなく文字列で書く" 4 "$(keep_text | grep -cE '^(generated_at|at) = "')"
assert_eq "generated_at は上流の generated.at の値" '["2026-03-01T00:00:00+09:00","2026-05-01T00:00:00+09:00"]' \
  "$(record_of '[.[].generated_at]')"
assert_eq "by は SARA_NEW_GENERATED_BY の値" '"claude-code/fixture"' "$(record_of '.[0].by')"
assert_eq "reason は引用符・バックスラッシュ・# ・改行・タブを含めて渡した文のまま" \
  $'理由の "文" # と: \\n \'\'\' 2 行目\n\t続き\\' "$(record_of '.[1].reason' | jq -r .)"
if record_of '.[0].at' | grep -Eq '^"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\+09:00"$'; then
  pass "at はローカルの UTC オフセットを付けた秒までの ISO 8601"
else
  fault "at はローカルの UTC オフセットを付けた秒までの ISO 8601（実際: $(record_of '.[0].at')）"
fi
assert_eq "コミットせず、書いたファイルのほかを変えない" "?? .mitodoke/" "$(git -C "$repo" status --porcelain)"
assert_eq "sara-fresh が書いた記録を候補に添える" "claude-code/fixture claude-code/fixture" \
  "$(candidates | jq -r --arg id "$REQ_TWO" '[.review_candidates[] | select(.id == $id) | .upstreams[].kept.by] | join(" ")')"

# 当たる記録がそろっていれば、書く候補が無いので拒み、ファイルを変えない。
before="$(keep_text)"
run_keep "$repo" "$REQ_TWO" --reason "上書きしたい理由"
assert_eq "どの候補にも当たる記録がある item は exit 2 で、ファイルを変えない" "2::$before" \
  "$status:$out:$(keep_text)"
all_kept_err=$err

# 上流の 1 本だけがもう一度変わると、当たらなくなった記録だけを置き換え、別の者の当たる記録は変えない。
# UC_1 の側は、同じ時刻を別のオフセットで書き直しても当たり続ける。
first="$(record_of '.[0]')"
sed -i 's/2026-05-01/2026-05-02/' "$repo/docs/uc-2.md"
sed -i 's/2026-03-01T00:00:00+09:00/2026-02-28T15:00:00Z/' "$repo/docs/uc-1.md"
SARA_NEW_GENERATED_BY="claude-code/other" run_keep "$repo/docs/sub" ../req-two.md --reason "2 度目"
assert_eq "実行したディレクトリからのファイルのパスで指せる" 0 "$status"
assert_eq "まだ当たっている記録は、書かれたまま残す" "$first" "$(record_of '.[0]')"
assert_eq "当たらなくなった同じ上流の記録を、新しい記録で置き換える" \
  "[2,\"$UC_2\",\"2026-05-02T00:00:00+09:00\",\"claude-code/other\",\"2 度目\"]" \
  "$(record_of '[length, .[1].upstream, .[1].generated_at, .[1].by, .[1].reason]')"

# 外れた上流の記録は、次に書くときに落とす。ほかの item の記録は、当たらないものも消えた item のものも変えない。
# ファイルは、item の順が崩れていても、item、upstream の順に書き直す。
REQ_FIRST="REQ-00000000-0000-4000-8000-000000000000"
REQ_LAST="REQ-ffffffff-0000-4000-8000-00000000000f"
other_entry() {
  printf '[[records]]\nitem = "%s"\nupstream = "%s"\ngenerated_at = "2026-01-01T00:00:00Z"\nby = "human:someone"\nat = "2026-01-02T00:00:00+00:00"\nreason = "別の \\"理由\\""\n' "$1" "$2"
}
mine="$(keep_text)"
{
  printf '# 残らないコメント\n'
  other_entry "$REQ_LAST" "$UC_2"
  other_entry "$REQ_LAST" "$UC_1"
  printf '%s\n' "$mine"
  other_entry "$REQ_FRESH" "$UC_1"
  other_entry "$REQ_FIRST" "$UC_1"
} >"$repo/.mitodoke/keep.toml"
sed -i "/$UC_1/d" "$repo/docs/req-two.md"
sed -i 's/2026-05-02/2026-05-03/' "$repo/docs/uc-2.md"
run_keep "$repo" "$REQ_TWO" --reason "3 度目"
assert_eq "候補でなくなった上流の記録を落とす" "[[\"$UC_2\",\"3 度目\"]]" "$(record_of '[.[] | [.upstream, .reason]]')"
assert_eq "ほかの item の記録を変えず、item、upstream の順に空行なしで並べ、コメントを残さない" \
  "$(other_entry "$REQ_FIRST" "$UC_1")
$(keep_text | sed -n '/^item = "'"$REQ_TWO"'"$/,/^reason/p' | sed '1i [[records]]')
$(other_entry "$REQ_FRESH" "$UC_1")
$(other_entry "$REQ_LAST" "$UC_1")
$(other_entry "$REQ_LAST" "$UC_2")" "$(keep_text)"

# 同じ上流を 2 つの relation で指す item。docs/model.yaml の型では作れないため、fixture のモデルに relation を足す。
make_repo "$work/two-relations"
yq -i '(.item_types[] | select(.id == "requirement") | .allowed_targets) += [{"relation": "satisfies", "targets": ["use_case"]}]' "$repo/model.yaml"
sed -i "s/^derives_from:$/satisfies:\n  - \"$UC_1\"\nderives_from:/" "$repo/docs/req-two.md"
run_keep "$repo" "$REQ_TWO" --reason "文"
assert_eq "同じ上流を 2 つの relation で指しても、記録は上流ごとに 1 つ" "0:[\"$UC_1\",\"$UC_2\"]" "$status:$(record_of '[.[].upstream]')"
assert_eq "sara-fresh は、同じ上流のどちらの relation の要素にも記録を添える" \
  "[[\"$UC_1\",\"derives_from\",\"文\"],[\"$UC_1\",\"satisfies\",\"文\"],[\"$UC_2\",\"derives_from\",\"文\"]]" \
  "$(candidates | jq -c --arg id "$REQ_TWO" '[.review_candidates[] | select(.id == $id) | .upstreams[] | [.id, .relation, .kept.reason]]')"

# --- 拒否 -----------------------------------------------------------------------

make_repo "$work/reject"
expect_reject() {
  local label=$1
  shift
  run_keep "$repo" "$@"
  assert_eq "$label は exit 2 で何も書かない" "2::" "$status:$out:$(git -C "$repo" status --porcelain)"
}
expect_reject "見直しの候補の無い item" "$REQ_FRESH" --reason "文"
no_candidate_err=${err//"$REQ_FRESH"/}
expect_reject "refines の再確認待ちだけの item" "$UC_1" --reason "文"
expect_reject "見つからない item" docs/no-such.md --reason "文"
assert_eq "見つからない item は、見直しの候補の無い item と同じ文で拒む" "$no_candidate_err" "${err//docs\/no-such.md/}"
if [[ -n "$all_kept_err" && "${all_kept_err//"$REQ_TWO"/}" != "$no_candidate_err" ]]; then
  pass "どの候補にも当たる記録がある item は、別の文で拒む"
else
  fault "どの候補にも当たる記録がある item は、別の文で拒む（実際: $all_kept_err）"
fi
expect_reject "--reason の無い実行" "$REQ_TWO"
expect_reject "空の --reason" "$REQ_TWO" --reason ""
expect_reject "空白だけの --reason" "$REQ_TWO" --reason $' \n\t　'
expect_reject "制御文字を含む --reason" "$REQ_TWO" --reason $'文\x01'
expect_reject "値の無い --reason" "$REQ_TWO" --reason
expect_reject "item の無い実行" --reason "文"
expect_reject "2 つの item" "$REQ_TWO" "$REQ_FRESH" --reason "文"
expect_reject "未知のオプション" "$REQ_TWO" --reason "文" --force
SARA_NEW_GENERATED_BY="human:someone" expect_reject "human: で始まる記録した者" "$REQ_TWO" --reason "文"
SARA_NEW_GENERATED_BY="" expect_reject "空の記録した者" "$REQ_TWO" --reason "文"
SARA_NEW_GENERATED_BY='a"b' expect_reject "二重引用符を含む記録した者" "$REQ_TWO" --reason "文"
SARA_NEW_GENERATED_BY='a\b' expect_reject "バックスラッシュを含む記録した者" "$REQ_TWO" --reason "文"
SARA_NEW_GENERATED_BY=$'a\tb' expect_reject "制御文字を含む記録した者" "$REQ_TWO" --reason "文"

printf 'x\n' >"$repo/.mitodoke"
run_keep "$repo" "$REQ_TWO" --reason "文"
assert_eq "記録の置き場所に書けないと exit 2 で、いまあるファイルを変えない" "2::x" "$status:$out:$(cat "$repo/.mitodoke")"
rm "$repo/.mitodoke"

mkdir -p "$repo/.mitodoke"
printf '[[records]\n' >"$repo/.mitodoke/keep.toml"
run_keep "$repo" "$REQ_TWO" --reason "文"
assert_eq "読めない記録があると exit 2 で、そのファイルを変えない" "2:[[records]" "$status:$(keep_text)"

# 空のファイルには、記録が 0 件のファイルとして書き足す。
: >"$repo/.mitodoke/keep.toml"
run_keep "$repo" "$REQ_TWO" --reason "文"
assert_eq "空の記録のファイルには書ける" "0:2" "$status:$(record_of 'length')"

exit "$fail"
