#!/usr/bin/env bash
# 見直しの候補を更新せずそのままにする判断を、据え置きの記録として書く。
#
#   SARA_NEW_GENERATED_BY=<actor> sara-keep <item> --reason <文>
#
# exit code は 0 = 書いた / 2 = 引数か actor の誤り・sara-fresh の失敗・書く候補が無い item・
# 記録のファイルを書けない。

set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: sara-keep <item> --reason <文>

<item>（ID かファイルのパス）の見直しの候補のうち、当たる記録の無い上流のすべてに、更新せずそのままにする判断を
1 度に記録する。まだ当たっている記録は変えない。理由を直したいときは、その記録の表をファイルから消してから書く。
見直しの候補は sara-fresh の review_candidates で、refines の再確認待ちには書かない。

リポジトリの根の .mitodoke/keep.toml に書き、この item の当たらない記録を落とす。ほかの item の記録は変えない。記録 1 つが
item・upstream・generated_at・by・at・reason を持つ表 [[records]] 1 つで、item、upstream の順に並ぶ。ファイルの中の
コメントは残らない。書いたあとコミットはしない。
記録した者は環境変数 SARA_NEW_GENERATED_BY から取る。human: で始まる値は拒む。

exit code:
  0  記録を書いた
  2  引数の誤り・SARA_NEW_GENERATED_BY が無いか使えない・sara-fresh の失敗・見直しの候補が無いか、どの候補にも
     当たる記録がある item・記録のファイルを書けない。何も書かない
EOF
}

die() {
  echo "sara-keep: $1" >&2
  exit 2
}

item='' reason='' reason_set=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    -h | --help)
      usage
      exit 0
      ;;
    --reason)
      if [ "$#" -lt 2 ] || [ "$reason_set" -eq 1 ]; then
        usage
        exit 2
      fi
      reason=$2 reason_set=1
      shift
      ;;
    -*)
      usage
      exit 2
      ;;
    *)
      if [ -n "$item" ]; then
        usage
        exit 2
      fi
      item=$1
      ;;
  esac
  shift
done
if [ -z "$item" ]; then
  usage
  exit 2
fi
# sara-fresh が記録を読むときと同じ式で、空白だけの理由を拒む。
jq -en --arg reason "$reason" '$reason | test("\\S")' >/dev/null || die "--reason に理由の文が要る"
# yq は TOML 1.0 に無い \x の形で制御文字を書く。
if [[ "${reason//[$'\n\t']/}" == *[[:cntrl:]]* ]]; then
  die "--reason に改行とタブのほかの制御文字は使えない"
fi

by=${SARA_NEW_GENERATED_BY-}
case "$by" in
  '') die "環境変数 SARA_NEW_GENERATED_BY に記録する者を設定する" ;;
  human:*) die "SARA_NEW_GENERATED_BY の human: で始まる値では記録できない" ;;
  *[[:cntrl:]]* | *'"'* | *\\*) die "SARA_NEW_GENERATED_BY が制御文字・二重引用符・バックスラッシュを含む" ;;
esac

root=$(git rev-parse --show-toplevel 2>/dev/null) || die "git のリポジトリの中で実行すること"
# パスは、実行したディレクトリから見たものをリポジトリの根からの相対にする。
path=$(realpath -m --relative-to="$root" -- "$item")

# 候補の判定は sara-fresh に任せる。exit 1 は列挙ありを表す。
status=0
fresh=$(SARA_FRESH_ROOT=$root sara-fresh --json) || status=$?
[ "$status" -le 1 ] || die "sara-fresh が失敗した"

candidate=$(printf '%s' "$fresh" | jq -c --arg item "$item" --arg path "$path" \
  '[.review_candidates[] | select(.id == $item or .file == $path)][0] // empty')
[ -n "$candidate" ] || die "見直しの候補が無い item: $item"
if printf '%s' "$candidate" | jq -e 'all(.upstreams[]; .kept)' >/dev/null; then
  die "どの見直しの候補にも据え置きの記録がある item: $item"
fi

file=.mitodoke/keep.toml
# 形は sara-fresh が確かめている。無いか空のファイルは null にする。
old=null
if [ -e "$root/$file" ]; then
  old=$(yq -p=toml -o=json -I=0 '.' "$root/$file")
fi
at=$(date --iso-8601=seconds)
# ほかの item の記録と、sara-fresh が kept を添えた上流の記録は、値をそのまま残す。
# 記録の全体は引数長の上限を超えうるため、ファイルとして渡す。
records=$(printf '%s' "$candidate" | jq -c --slurpfile old <(printf '%s' "$old") \
  --arg by "$by" --arg at "$at" --arg reason "$reason" '
  .id as $item
  | ($old[0].records // []) as $old
  | {records: ([$old[] | select(.item != $item)]
      + (.upstreams | unique_by(.id) | map(
          . as $up
          | if .kept then ($old[] | select(.item == $item and .upstream == $up.id))
            else {$item, upstream: .id, generated_at: .at, $by, $at, $reason} end))
      | sort_by(.item, .upstream)
      | map({item, upstream, generated_at, by, at, reason}))}')

if ! mkdir -p "$root/.mitodoke" || ! tmp=$(mktemp "$root/.mitodoke/.keep.XXXXXX"); then
  die "一時ファイルを作れない: $file"
fi
trap 'rm -f "$tmp"' EXIT
if ! printf '%s' "$records" | yq -p=json -o=toml '.' >"$tmp" || ! chmod 644 "$tmp" || ! mv "$tmp" "$root/$file"; then
  die "記録を書けない: $file"
fi
trap - EXIT
printf 'file: %s\n' "$file"
