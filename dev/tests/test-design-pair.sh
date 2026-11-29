#!/usr/bin/env bash
# technique を持つ test_condition と、同じ slug の対の JSON（<slug>.test-design.json）の構造の契約を確かめる。
# 一時ディレクトリに組み立てたグラフで検査を自己検証してから、実物の docs/ を検査する。
#
# 実行:
#   nix develop '.?dir=dev#sara' -c bash dev/tests/test-design-pair.sh

# 1 回の実行で全失敗を報告するため -e は使わない。
set -uo pipefail

fail=0
pass() { printf 'ok   - %s\n' "$1"; }
fault() {
  printf 'FAIL - %s\n' "$1"
  fail=1
}

# shellcheck source=dev/scripts/lib-testdoc.sh
. "$(dirname "$0")/../scripts/lib-testdoc.sh"

require_commands "test-design-pair.sh（nix develop '.?dir=dev#sara' から実行する）" yq jq check-jsonschema find sort diff || exit 1
require_yq_go test-design-pair.sh || exit 1

schema="$(cd "$(dirname "$0")/../schemas" && pwd)/test-design.schema.json"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# --- 検査 ---------------------------------------------------------------------

# 基点の下の対の違反を「<種別>\t<基点を含むパス>」で出し、違反があれば 1 を返す。
# 種別は orphan（孤立した JSON）・missing（JSON の欠け）・mismatch（technique の不一致）・
# unreadable（JSON として読めない）・schema（Schema に合わない）。Schema に合わない理由は stderr へ出す。
check_pairs() {
  local root=$1 out
  out=$({
    scan_json "$root"
    scan_md "$root"
  } | LC_ALL=C sort)
  [ -z "$out" ] && return 0
  printf '%s\n' "$out"
  return 1
}

# frontmatter のキーの値を出す。キーが無いか frontmatter を読めないときは空にする。
fm() { yq --front-matter=extract ".$2 // \"\"" "$1" 2>/dev/null; }

# 対の test_condition の technique を出す。対が無いか technique を持たないときは空にする。
pair_technique() {
  [ -f "$1" ] && [ "$(fm "$1" type)" = test_condition ] && fm "$1" technique
}

scan_json() {
  local root=$1 json rel own paired reason
  while IFS= read -r -d '' json; do
    rel=${json#./}
    if ! jq -e -s 'length == 1' "$json" >/dev/null 2>&1; then
      printf 'unreadable\t%s\n' "$rel"
      continue
    fi
    if ! reason=$(check-jsonschema --schemafile "$schema" "$json" 2>&1); then
      printf 'schema\t%s\n' "$rel"
      printf '%s\n' "$reason" >&2
    fi
    paired=$(pair_technique "${json%.test-design.json}.md")
    own=$(jq -r 'if type == "object" and (.technique | type) == "string" then .technique else "" end' "$json")
    if [ -z "$paired" ]; then
      printf 'orphan\t%s\n' "$rel"
    elif [ -n "$own" ] && [ "$own" != "$paired" ]; then
      printf 'mismatch\t%s\n' "$rel"
    fi
  done < <(find "$root" -name '*.test-design.json' -type f -print0)
}

scan_md() {
  local root=$1 md
  while IFS= read -r -d '' md; do
    [ -n "$(pair_technique "$md")" ] && [ ! -f "${md%.md}.test-design.json" ] && printf 'missing\t%s\n' "${md#./}"
  done < <(find "$root" -name '*.md' -type f -print0)
}

# --- 自己検証 -----------------------------------------------------------------

self="$work/self"

# test_condition の item を書く。第 2 引数の technique は省ける。
tc() {
  mkdir -p "$(dirname "$1")"
  {
    printf -- '---\ntype: test_condition\n'
    [ -n "${2-}" ] && printf 'technique: %s\n' "$2"
    printf -- '---\n# 条件\n'
  } >"$1"
}
put() {
  mkdir -p "$(dirname "$1")"
  printf '%s\n' "$2" >"$1"
}

ep='{"technique":"equivalence_partitioning","factors":[{"name":"年齢","classes":[{"name":"0 以上","valid":true},{"name":"負","valid":false}]}]}'
bva='{"technique":"boundary_value_analysis","factors":[{"name":"年齢","min":0,"max":120}]}'
dt='{"technique":"decision_table","conditions":["会員","クーポン"],"actions":["割引"],"rules":[{"when":{"会員":"Y","クーポン":"-"},"then":["割引"]}]}'
st='{"technique":"state_transition","states":["未ログイン","ログイン済み"],"initial":"未ログイン","events":["ログイン","ログアウト"],"transitions":[{"from":"未ログイン","event":"ログイン","to":"ログイン済み","guard":"パスワードが正しい"},{"from":"ログイン済み","event":"ログアウト","to":"未ログイン"}]}'
comb='{"technique":"combinatorial","factors":[{"name":"OS","levels":["Linux","macOS"]},{"name":"ブラウザ","levels":["Firefox","Chrome"]}],"constraints":[],"strength":2}'
cfd='{"technique":"cfd","causes":[{"name":"入力","classes":[{"name":"数字","kind":"valid"},{"name":"空","kind":"invalid"},{"name":"記号","kind":"other"}]}],"effects":[{"name":"受理","valid":true},{"name":"拒否","valid":false}],"flows":[{"path":[{"cause":"入力","class":"数字"}],"effect":"受理"},{"path":[{"cause":"入力","class":"空"}],"effect":"拒否"}],"coverage":"原因の同値クラスをすべて通す"}'

# 6 つの技法の正しい対と、technique を持たず JSON も無い test_condition は成功にする。
v="$self/valid/docs/test/unit"
tc "$v/ep.md" equivalence_partitioning && put "$v/ep.test-design.json" "$ep"
tc "$v/bva.md" boundary_value_analysis && put "$v/bva.test-design.json" "$bva"
tc "$v/dt.md" decision_table && put "$v/dt.test-design.json" "$dt"
tc "$v/st.md" state_transition && put "$v/st.test-design.json" "$st"
tc "$v/comb.md" combinatorial && put "$v/comb.test-design.json" "$comb"
tc "$v/cfd.md" cfd && put "$v/cfd.test-design.json" "$cfd"
tc "$v/plain.md"

out=$(cd "$self/valid" && check_pairs .)
rc=$?
if [ "$rc" -eq 0 ] && [ -z "$out" ]; then
  pass "自己検証: 6 つの技法の正しい対を成功にする"
else
  fault "自己検証: 6 つの技法の正しい対を失敗にした（exit $rc）"
  printf '%s\n' "$out"
fi

# 失敗の各ケースを組み立てる。期待は「<種別>\t<相対パス>」の行で、ケースごとに 1 種別だけが出る。
declare -A expect=()
d="$self/orphan"
put "$d/no-md.test-design.json" "$dt"
tc "$d/no-technique.md" && put "$d/no-technique.test-design.json" "$dt"
printf -- '---\ntype: requirement\ntechnique: decision_table\n---\n# 要件\n' >"$d/other-type.md" && put "$d/other-type.test-design.json" "$dt"
expect[orphan]=$(printf 'orphan\t%s\n' no-md.test-design.json no-technique.test-design.json other-type.test-design.json)

d="$self/missing"
tc "$d/lonely.md" decision_table
expect[missing]=$(printf 'missing\tlonely.md')

d="$self/mismatch"
tc "$d/swapped.md" state_transition && put "$d/swapped.test-design.json" "$dt"
expect[mismatch]=$(printf 'mismatch\tswapped.test-design.json')

d="$self/unreadable"
tc "$d/broken.md" decision_table && put "$d/broken.test-design.json" '{"technique": "decision_table",'
tc "$d/empty.md" decision_table && : >"$d/empty.test-design.json"
tc "$d/two-values.md" decision_table && put "$d/two-values.test-design.json" "$dt$dt"
expect[unreadable]=$(printf 'unreadable\t%s\n' broken.test-design.json empty.test-design.json two-values.test-design.json)

d="$self/schema"
tc "$d/empty-table.md" boundary_value_analysis && put "$d/empty-table.test-design.json" '{"technique":"boundary_value_analysis","factors":[]}'
tc "$d/empty-name.md" decision_table &&
  put "$d/empty-name.test-design.json" '{"technique":"decision_table","conditions":[""],"actions":["割引"],"rules":[{"when":{},"then":["割引"]}]}'
tc "$d/extra-key.md" combinatorial && put "$d/extra-key.test-design.json" "${comb%\}},\"note\":\"未宣言\"}"
tc "$d/other-keys.md" decision_table && put "$d/other-keys.test-design.json" "${ep/equivalence_partitioning/decision_table}"
tc "$d/not-object.md" cfd && put "$d/not-object.test-design.json" '["cfd"]'
expect[schema]=$(printf 'schema\t%s\n' empty-name.test-design.json empty-table.test-design.json extra-key.test-design.json \
  not-object.test-design.json other-keys.test-design.json)

for kind in orphan missing mismatch unreadable schema; do
  out=$(cd "$self/$kind" && check_pairs . 2>/dev/null)
  rc=$?
  if [ "$rc" -eq 1 ] && [ "$out" = "${expect[$kind]}" ]; then
    pass "自己検証: $kind を失敗として検出する"
  else
    fault "自己検証: $kind の検出が期待と食い違う（exit $rc）"
    diff <(printf '%s\n' "${expect[$kind]}") <(printf '%s\n' "$out")
  fi
done

if [ "$fail" -ne 0 ]; then
  echo
  printf 'test-design-pair: 自己検証に失敗したため実物のグラフの検査へ進まない\n' >&2
  exit 1
fi

# --- 実物のグラフ -------------------------------------------------------------

cd "$(testdoc_repo_root)" || exit 1

pairs=$(find docs -name '*.test-design.json' -type f | wc -l)
out=$(check_pairs docs)
rc=$?
if [ "$rc" -eq 0 ]; then
  pass "実物のグラフ: 対の違反が無い（対の JSON ${pairs} 件）"
else
  fault "実物のグラフ: 対の違反がある"
  printf '%s\n' "$out"
fi

echo
if [ "$fail" -eq 0 ]; then
  printf 'test-design-pair: 全アサーション通過\n'
  exit 0
fi
printf 'test-design-pair: 失敗あり\n' >&2
exit 1
