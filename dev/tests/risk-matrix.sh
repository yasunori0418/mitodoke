#!/usr/bin/env bash
# docs/risks/*.md の level が、採点の軸の値の組から導出表（dev/tests/risk-matrix.tsv）で導く値と一致するかの契約テスト。
# 軸は表の 1 行目から読む。3 軸の表のフィクスチャで検査を自己検証してから、実物の docs/risks を検査する。
#
# 実行:
#   nix develop '.?dir=dev#sara' -c bash dev/tests/risk-matrix.sh
#
# enum の妥当性は sara check が見る。ここは軸と level の関係だけを見て、値が引けなければ FAIL にする。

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

require_commands "risk-matrix.sh（nix develop '.?dir=dev#sara' から実行する）" yq find sort diff mktemp || exit 1
require_yq_go risk-matrix.sh || exit 1

here="$(cd "$(dirname "$0")" && pwd)"
fixture="$here/fixtures/risk-matrix/three-axes"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# --- 検査 ---------------------------------------------------------------------

VALUES=(high medium low)
is_value() { [[ "$1" == high || "$1" == medium || "$1" == low ]]; }

# 導出表と risk の違反を「<種別>\t<対象>」で出し、違反があれば 1 を返す。表の違反があれば item を見ない。
# 表の種別は no-header・header・columns・value・duplicate・missing-combo、
# item の種別は none・unreadable・missing-field・enum・mismatch。
check_matrix() {
  local tsv=$1 risks_dir=$2 out
  out=$(scan_matrix "$tsv" && scan_risks "$risks_dir")
  [ -z "$out" ] && return 0
  printf '%s\n' "$out"
  return 1
}

# 表を読んで AXES（軸の名前）と LEVELS（軸の値を : でつないだ組 → level）を埋める。違反があれば 1 を返す。
scan_matrix() {
  local tsv=$1 name=${1##*/} line lineno=0 header=0 bad=0 key i combo
  local -a cells
  local -A seen_name=()
  AXES=()
  LEVELS=()
  while IFS= read -r line || [ -n "$line" ]; do
    lineno=$((lineno + 1))
    [[ "$line" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r -a cells <<<"$line"
    if [ "$header" -eq 0 ]; then
      header=1
      if [ "${cells[-1]}" != level ]; then
        local all=1 c
        for c in "${cells[@]}"; do is_value "$c" || all=0; done
        if [ "$all" -eq 1 ]; then
          printf 'no-header\t%s:%s\n' "$name" "$lineno"
          return 1
        fi
        printf 'header\t%s:%s last=%s\n' "$name" "$lineno" "${cells[-1]}"
        bad=1
      fi
      for c in "${cells[@]:0:${#cells[@]}-1}"; do
        if [[ ! "$c" =~ ^[a-z_][a-z0-9_]*$ || "$c" == level ]]; then
          printf 'header\t%s:%s name=%s\n' "$name" "$lineno" "$c"
          bad=1
        elif [ -n "${seen_name[$c]:-}" ]; then
          printf 'header\t%s:%s duplicate=%s\n' "$name" "$lineno" "$c"
          bad=1
        fi
        seen_name[$c]=1
        AXES+=("$c")
      done
      for c in likelihood impact; do
        [ -n "${seen_name[$c]:-}" ] || {
          printf 'header\t%s:%s missing=%s\n' "$name" "$lineno" "$c"
          bad=1
        }
      done
      [ "$bad" -eq 0 ] || return 1
      continue
    fi
    if [ "${#cells[@]}" -ne $((${#AXES[@]} + 1)) ]; then
      printf 'columns\t%s:%s\n' "$name" "$lineno"
      bad=1
      continue
    fi
    for i in "${!cells[@]}"; do
      is_value "${cells[$i]}" || {
        printf 'value\t%s:%s %s=%s\n' "$name" "$lineno" "${AXES[$i]:-level}" "${cells[$i]}"
        bad=1
      }
    done
    key=$(IFS=:; printf '%s' "${cells[*]:0:${#AXES[@]}}")
    if [ -n "${LEVELS[$key]:-}" ]; then
      printf 'duplicate\t%s:%s %s\n' "$name" "$lineno" "$key"
      bad=1
      continue
    fi
    LEVELS[$key]=${cells[-1]}
  done <"$tsv"
  [ "$header" -eq 1 ] || {
    printf 'no-header\t%s\n' "$name"
    return 1
  }
  [ "$bad" -eq 0 ] || return 1
  # 軸が n 本なら 3 の n 乗の組をすべて作り、表に無い組を出す。
  local -a combos=("")
  for i in "${!AXES[@]}"; do
    local -a next=()
    for combo in "${combos[@]}"; do
      for key in "${VALUES[@]}"; do next+=("${combo:+$combo:}$key"); done
    done
    combos=("${next[@]}")
  done
  for combo in "${combos[@]}"; do
    [ -n "${LEVELS[$combo]:-}" ] || {
      printf 'missing-combo\t%s %s\n' "$name" "$combo"
      bad=1
    }
  done
  return "$bad"
}

# risk の item の軸と level を、scan_matrix が読んだ表と比べる。対象は frontmatter に type: risk を持つファイルだけ。
scan_risks() {
  local risks_dir=$1 f name expr axis i key want fields bad
  local -a risk_files vals
  mapfile -t risk_files < <(find "$risks_dir" -maxdepth 1 -type f -name '*.md' \
    -exec grep -lE '^type:[[:space:]]*"?risk"?[[:space:]]*$' {} + | LC_ALL=C sort)
  if [ "${#risk_files[@]}" -eq 0 ]; then
    printf 'none\t%s\n' "${risks_dir##*/}"
    return
  fi
  expr=""
  for axis in "${AXES[@]}" level; do expr+="${expr:+, }(.$axis // \"\")"; done
  for f in "${risk_files[@]}"; do
    name=${f##*/}
    if ! fields=$(yq --front-matter=extract -r "[$expr] | @tsv" "$f" 2>/dev/null); then
      printf 'unreadable\t%s\n' "$name"
      continue
    fi
    IFS=$'\t' read -r -a vals <<<"$fields"
    bad=0
    for i in "${!AXES[@]}"; do
      if [ -z "${vals[$i]:-}" ]; then
        printf 'missing-field\t%s %s\n' "$name" "${AXES[$i]}"
        bad=1
      elif ! is_value "${vals[$i]}"; then
        printf 'enum\t%s %s=%s\n' "$name" "${AXES[$i]}" "${vals[$i]}"
        bad=1
      fi
    done
    [ -n "${vals[${#AXES[@]}]:-}" ] || {
      printf 'missing-field\t%s level\n' "$name"
      bad=1
    }
    [ "$bad" -eq 0 ] || continue
    key=$(IFS=:; printf '%s' "${vals[*]:0:${#AXES[@]}}")
    want=${LEVELS[$key]}
    [ "${vals[-1]}" = "$want" ] || printf 'mismatch\t%s %s→%s level=%s\n' "$name" "$key" "$want" "${vals[-1]}"
  done
}

declare -a AXES=()
declare -A LEVELS=()

# --- 自己検証 -----------------------------------------------------------------

# 3 軸のフィクスチャを <ディレクトリ> へ複製する。失敗のケースは複製を 1 か所ずつ壊して作る。
make_fixture() {
  mkdir -p "$1"
  cp -r "$fixture"/. "$1"
}

# 2 軸の item を <パス> に書く。
risk2() { printf -- '---\ntype: risk\nlikelihood: %s\nimpact: %s\nlevel: %s\n---\n' "$2" "$3" "$4" >"$1"; }

# <ケース名> <期待> <ディレクトリ>: 表は <ディレクトリ>/risk-matrix.tsv、item は <ディレクトリ>/risks。
expect_case() {
  local label=$1 want=$2 dir=$3 out rc want_rc=0
  [ -z "$want" ] || want_rc=1
  out=$(check_matrix "$dir/risk-matrix.tsv" "$dir/risks")
  rc=$?
  if [ "$out" = "$want" ] && [ "$rc" -eq "$want_rc" ]; then
    pass "自己検証: $label"
  else
    fault "自己検証: $label が期待と食い違う（exit $rc）"
    diff <(printf '%s\n' "$want") <(printf '%s\n' "$out")
  fi
}

self="$work/self"

make_fixture "$self/three-axes"
expect_case "3 軸 27 行の表と 3 軸の item を成功にする" "" "$self/three-axes"

d="$self/two-axes"
mkdir -p "$d/risks"
cp "$here/risk-matrix.tsv" "$d/risk-matrix.tsv"
risk2 "$d/risks/high.md" high medium high
risk2 "$d/risks/low.md" low medium low
expect_case "2 軸 9 行の表と 2 軸の item を成功にする" "" "$d"

if [ "$fail" -ne 0 ]; then
  echo
  printf 'risk-matrix: 自己検証に失敗したため実物の docs/risks の検査へ進まない\n' >&2
  exit 1
fi

# --- 実物の docs/risks --------------------------------------------------------

repo_root=$(testdoc_repo_root)
matrix_tsv="$here/risk-matrix.tsv"

# 走査対象 docs/risks は RISK_DOCS_DIR を優先し、無ければリポジトリルート基準で引く。
risks_dir="${RISK_DOCS_DIR:-}"
[[ -d "$risks_dir" ]] || risks_dir="$repo_root/docs/risks"

out=$(check_matrix "$matrix_tsv" "$risks_dir")
rc=$?
if [ "$rc" -eq 0 ]; then
  pass "実物の docs/risks: level が導出表と一致する"
else
  fault "実物の docs/risks: 導出表との違反がある"
  printf '%s\n' "$out"
fi

echo
if [ "$fail" -eq 0 ]; then
  printf 'risk-matrix: 全アサーション通過\n'
  exit 0
fi
printf 'risk-matrix: 失敗あり\n' >&2
exit 1
