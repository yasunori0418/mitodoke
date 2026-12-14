#!/usr/bin/env bash
# テスト資産を列挙する。資産は `#[test]` を持つ Rust のファイルで、`src` の下は種別 unit、
# `tests` の直下は種別 acceptance とする。
# cargo を呼ばず、git ls-files で並べたファイルを行の検索で読む。
#
#   dev/scripts/test-inventory.sh --static   # ファイル粒度（契約テストが使う）
#   dev/scripts/test-inventory.sh --full     # テスト名粒度（対応表生成が使う）
#
# 出力（TSV・資産識別子でソート）:
#   --static: <資産>\t<種別>
#   --full:   <資産>\t<種別>\t<テスト名>
#
# exit code は 0 = 列挙できた / 2 = 引数の誤り。

set -uo pipefail

usage() {
  cat >&2 <<'EOF'
usage: test-inventory.sh (--static | --full)

  --static  ファイル粒度で列挙する
  --full    テスト名粒度で列挙する

出力は TSV。詳細はスクリプト冒頭のコメントを参照。
EOF
}

if [ "$#" -ne 1 ]; then
  usage
  exit 2
fi

case "$1" in
  -h | --help)
    usage
    exit 0
    ;;
  --static | --full) ;;
  *)
    usage
    exit 2
    ;;
esac

mode=$1

# git が追跡する src の .rs と tests の直下の .rs を並べる。tests の下のディレクトリ（補助と fixture）は含めない。
mapfile -t files < <(git ls-files -- 'src/*.rs' ':(glob)tests/*.rs' | LC_ALL=C sort)

for f in "${files[@]}"; do
  case "$f" in
    tests/*) kind=acceptance ;;
    *) kind=unit ;;
  esac
  # #[test] の次に現れる fn の名前を出す。間にある属性の行は読み飛ばす。
  # fn の名前を取れなかった #[test] は、ファイルと行番号を stderr に出す。
  names=$(awk '
    /^[[:space:]]*#\[test\][[:space:]]*$/ { pending = FNR; next }
    /#\[test\]/ && !/^[[:space:]]*\/\// {
      printf "test-inventory.sh: %s:%d: #[test] を読めない\n", FILENAME, FNR > "/dev/stderr"
    }
    pending && /^[[:space:]]*#\[/ { next }
    pending {
      if (match($0, /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?fn[[:space:]]+[A-Za-z_][A-Za-z0-9_]*/)) {
        s = substr($0, RSTART, RLENGTH)
        sub(/.*fn[[:space:]]+/, "", s)
        print s
      } else {
        printf "test-inventory.sh: %s:%d: #[test] の次に fn が無い\n", FILENAME, pending > "/dev/stderr"
      }
      pending = 0
    }
  ' "$f")
  # fn の名前を 1 つも取れなかったファイルは資産にしない。
  [ -n "$names" ] || continue
  if [ "$mode" = --static ]; then
    printf '%s\t%s\n' "$f" "$kind"
  else
    printf '%s\n' "$names" | LC_ALL=C sort | while IFS= read -r name; do
      printf '%s\t%s\t%s\n' "$f" "$kind" "$name"
    done
  fi
done

exit 0
