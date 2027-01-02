#!/usr/bin/env bash
# 再確認待ちの item、generated の更新漏れ、人の確認が無い high の risk と solution・use_case、
# stale_after の期限切れと間隔の超過、見直しの候補を列挙する。
#
#   sara-fresh [--json] [--base <ref>]
#
# exit code は 0 = 見直しの候補のほかに列挙なし / 1 = 列挙あり / 2 = 引数の誤り・sara check の失敗・JSON の形の異常・
# frontmatter を読めない item・読めない据え置きの記録・対の JSON を読めない・SARA_FRESH_NOW を時刻として読めない・
# --base の ref を解決できないか merge-base が無い。

set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: sara-fresh [--json] [--base <ref>]

sara ドキュメントグラフの item を generated / verified で確かめ、次の節で出す:
  1. 再確認待ち: refines で指している上流の generated.at が、自身の基準時刻より新しい item
  2. generated の更新漏れ（--base を渡したときだけ）: git merge-base <ref> HEAD のコミットと
     作業ツリーを比べ、本文が変わったのに generated.at が変わっていない item。本文は frontmatter の外の
     行から、"# " で始まる H1 の行・"- ステータス:" で始まる行・空白だけの差を除いたもの。
     test_condition では、同じ slug の <slug>.test-design.json の中身の変化と、その JSON を
     加えたこと・消したことも本文の変化に数える。JSON はキーの順と空白の差を数えず、配列の順の差は
     数える。未追跡の JSON も数える。新規と削除の item は比べず、改名した item は同じ ID を持つ
     旧パスの内容と、その旧パスの対の JSON と比べる
  3. level が high の risk のうち、generated.at 以降の human: の verified を持たないもの
  4. solution と use_case のうち、generated.at 以降の human: の verified を持たないもの
  5. stale_after が現在時刻より前の item（期限切れ）
  6. 間隔の TSV に行のある型の item のうち、stale_after が「起点 + N 日」より先のもの（間隔の超過）。
     起点は generated.at 以降の最新の human: の verified の時刻で、無ければ generated.at
  7. 見直しの候補: derives_from / satisfies / threatens / mitigates / covers / follows で指している
     上流の generated.at が、自身の基準時刻より新しい item。情報として出し、exit code に影響しない。
     .mitodoke/keep.toml に、上流のいまの generated.at に対する据え置きの記録があれば添える

基準時刻は generated.at と、generated.at 以降の verified[].at のうち最も新しい時刻。
status が deprecated の item はどの節でも扱わない。
現在時刻は SARA_FRESH_NOW（UTC オフセット付きの ISO 8601）で差し替えられる。間隔は型と日数の 2 列の
TSV（1 行目はヘッダ）から読む。パスは既定で <リポジトリの根>/dev/tests/stale-after-intervals.tsv で、
SARA_FRESH_INTERVALS で差し替えられる。ファイルが無ければ節 6 の検査をしない。

exit code:
  0  節 1〜6 のうち出力したものがどれも空
  1  節 1〜6 のいずれかが空でない
  2  引数の誤り・sara check の失敗・JSON の形の異常・frontmatter を読めない item・読めない据え置きの記録・
     --base で比べる対の JSON を JSON として読めない・SARA_FRESH_NOW を時刻として読めない・
     --base の ref を解決できないか HEAD との merge-base が無い
EOF
}

json_out=0
base_ref=''
base_set=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    -h | --help)
      usage
      exit 0
      ;;
    --json) json_out=1 ;;
    --base)
      if [ "$#" -lt 2 ]; then
        usage
        exit 2
      fi
      base_set=1
      base_ref=$2
      shift
      ;;
    *)
      usage
      exit 2
      ;;
  esac
  shift
done

# sara.toml のあるリポジトリルートで sara を実行する。
# SARA_FRESH_ROOT はテストが一時ディレクトリのグラフを指すための seam。
repo_root=${SARA_FRESH_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null || printf '.')}
cd "$repo_root" || {
  echo "sara-fresh: リポジトリルートへ移動できない: $repo_root" >&2
  exit 2
}

# 一覧を出す前に、比べる 2 点の片方（merge-base のコミット）を決める。
merge_base=''
if [ "$base_set" -eq 1 ]; then
  if ! base_commit=$(git rev-parse --verify --quiet "${base_ref}^{commit}"); then
    echo "sara-fresh: --base の ref を解決できない: $base_ref" >&2
    exit 2
  fi
  if ! merge_base=$(git merge-base "$base_commit" HEAD); then
    echo "sara-fresh: --base の $base_ref と HEAD の merge-base が無い" >&2
    exit 2
  fi
fi

# 型ごとの stale_after の間隔の TSV。ファイルが無ければ間隔を検査しない。
intervals_file=${SARA_FRESH_INTERVALS:-$repo_root/dev/tests/stale-after-intervals.tsv}
intervals=''
if [ -f "$intervals_file" ]; then
  intervals=$(<"$intervals_file")
fi

# sara 呼び出しの seam（テストが JSON の形の異常を再現するため）。
sara_cmd=${SARA_FRESH_SARA:-sara}

# グラフが invalid の間は列挙しない（壊れたグラフから作る一覧は信用できないため）。
if ! graph=$("$sara_cmd" check --format json); then
  echo "sara-fresh: sara check が失敗した（先にグラフを valid にすること）" >&2
  exit 2
fi

if ! printf '%s' "$graph" | jq -e '(.items | type) == "array"' >/dev/null; then
  echo "sara-fresh: sara check の JSON に .items 配列が無い（sara の出力形状が変わった可能性）" >&2
  exit 2
fi
if ! printf '%s' "$graph" | jq -e '.valid == true' >/dev/null; then
  echo "sara-fresh: sara check が invalid を報告した（先にグラフを valid にすること）" >&2
  exit 2
fi

# generated と verified は sara の fields に出ないため、各 item の frontmatter から読む。
# yq の --front-matter は先頭のファイルにしか効かないので、frontmatter を awk で
# multi-document の 1 本にまとめ、ファイル名を __fresh_file キーで添えて yq を 1 回だけ呼ぶ。
mapfile -t files < <(printf '%s' "$graph" | jq -r '.items[].file')
frontmatter=''
if [ "${#files[@]}" -gt 0 ]; then
  if ! frontmatter=$(awk '
      function quote(s) { gsub(/\047/, "\047\047", s); return "\047" s "\047" }
      FNR == 1 {
        print "---"
        print "__fresh_file: " quote(FILENAME)
        if ($0 != "---") nextfile
        next
      }
      $0 == "---" { nextfile }
      { print }
    ' "${files[@]}" | yq -o=json -I=0 '{"file": .__fresh_file, "generated": .generated, "verified": .verified}'); then
    echo "sara-fresh: frontmatter を YAML として読めない item がある:" >&2
    for f in "${files[@]}"; do
      yq --front-matter=extract '.' "$f" >/dev/null 2>&1 || echo "  $f" >&2
    done
    exit 2
  fi
fi

# 据え置きの記録を JSON で読む。無いか空のファイルは null になる。
# yq は日時の型の値も JSON の文字列にするため、tag が空になるその値を false に替え、文字列でない値として拒む。
keep_file=.mitodoke/keep.toml
keep_doc=null
if [ -e "$keep_file" ] && ! keep_doc=$(yq -p=toml -o=json -I=0 '(.. | select(tag == "")) = false' "$keep_file"); then
  echo "sara-fresh: 据え置きの記録を TOML として読めない: $keep_file" >&2
  exit 2
fi

# frontmatter は item 数に比例して大きく、引数長の上限を超えるため、ファイルとして渡す。
if ! result=$(printf '%s' "$graph" | jq --slurpfile fm <(printf '%s\n' "$frontmatter") \
  --slurpfile keep <(printf '%s' "$keep_doc") \
  --arg now_raw "${SARA_FRESH_NOW-}" --arg intervals "$intervals" '
  # UTC オフセット付きの ISO 8601 を epoch 秒へ直す。読めない値は null。
  def epoch:
    if type != "string" then null
    else (capture("^(?<d>[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2})(?<f>\\.[0-9]+)?(?<z>Z|(?<s>[+-])(?<h>[0-9]{2}):(?<m>[0-9]{2}))$")
          | (try ((.d + "Z") | fromdateiso8601) catch null) as $t
          | if $t == null then null
            else $t + ("0" + (.f // "") | tonumber)
              - (if .z == "Z" then 0
                 else ((.h | tonumber) * 3600 + (.m | tonumber) * 60) * (if .s == "+" then 1 else -1 end) end)
            end) // null
    end;
  # 再確認待ちは refines だけで判定し、ほかの伝播する relation は見直しの候補にする。
  def stale_relations: ["refines"];
  def candidate_relations: ["derives_from", "satisfies", "threatens", "mitigates", "covers", "follows"];

  ($now_raw | if . == "" then now else epoch end) as $now_ep
  | ([$intervals | split("\n") | .[1:][] | split("\t") | select(.[0] != "")
      | {key: .[0], value: (.[1] | tonumber)}] | from_entries) as $interval_days
  | ($fm | map({key: .file, value: .}) | from_entries) as $by_file
  | [.items[]
     | select(.fields.status? != "deprecated")
     | ($by_file[.file] // {}) as $f
     | . + {
         gen_at: $f.generated.at?,
         gen_ep: ($f.generated.at? | epoch),
         verified_raw: $f.verified,
         stale_at: .fields.stale_after?,
         stale_ep: (.fields.stale_after? | epoch)
       }
     | . + {verified: (if (.verified_raw | type) == "array"
                       then [.verified_raw[] | {by: (.by? // ""), at: .at?, ep: (.at? | epoch)}]
                       else null end)}] as $items
  | [$items[]
     | (if .gen_ep == null then "\(.file): generated.at を時刻として読めない（実際: \(.gen_at // "無し")）" else empty end),
       (if .verified_raw != null and .verified == null then "\(.file): verified がリストでない" else empty end),
       (.file as $file | .verified // [] | .[] | select(.ep == null) | "\($file): verified の at を時刻として読めない（実際: \(.at // "無し")）"),
       (if .stale_at != null and .stale_ep == null then "\(.file): stale_after を時刻として読めない（実際: \(.stale_at)）" else empty end)
    ] as $errors
  # 記録の形は、表の配列 records だけを持ち、各表のキーが決まった 6 つで、2 つの時刻を読め、item と upstream の組ごとに 1 つであること。
  | ($keep[0] // {}) as $keep_doc
  | (if $keep_doc | has("records") then $keep_doc.records else [] end) as $keep_records
  | ([$keep_doc | keys[] | select(. != "records") | "定めていないキー: \(.)"]
     + (if ($keep_records | type) != "array" or any($keep_records[]; type != "object") then ["records が表の配列でない"]
        else [$keep_records | to_entries[]
              | select(.value | (keys == ["at", "by", "generated_at", "item", "reason", "upstream"]
                  and ([.item, .upstream, .by, .reason] | all(type == "string" and . != ""))
                  and (.reason | test("\\S"))
                  and (.generated_at | epoch) != null and (.at | epoch) != null) | not)
              | "\(.key + 1) 件めの記録のキーか値"]
             + [$keep_records | group_by([.item, .upstream])[] | select(length > 1)
                | "\(length) 度ある組: item \(.[0].item) と upstream \(.[0].upstream)"]
        end)) as $keep_errors
  | if $now_ep == null then {now_error: $now_raw}
    elif ($errors | length) > 0 then {errors: $errors}
    elif ($keep_errors | length) > 0 then {keep_errors: $keep_errors}
    else
      ($items | map(.gen_ep as $g | . + {base_ep: ([$g] + [(.verified // [])[] | .ep | select(. >= $g)]) | max})
       | map({key: .id, value: .}) | from_entries) as $by_id
      | def row: {id, name, file: (.file | ltrimstr("./"))};
      # 基準時刻より新しい上流を持つ item を、上流の一覧とともに ID の順に並べる。
      def newer($relations): [$by_id[]
          | . as $down
          | [$relations[] as $rel
             | ($down.relations[$rel]? // [])[]
             | $by_id[.] // empty
             | select(.gen_ep > $down.base_ep)
             | {id, relation: $rel, at: .gen_at}] | sort_by(.id, .relation)
          | select(length > 0) as $ups
          | $down | row + {upstreams: $ups}] | sort_by(.id);
      {
        stale: newer(stale_relations),
        unverified_high_risk: ([$by_id[]
          | select(.type == "risk" and .fields.level? == "high")
          | .gen_ep as $g
          | select([(.verified // [])[] | select((.by | startswith("human:")) and .ep >= $g)] | length == 0)
          | row] | sort_by(.id)),
        unverified_validation: ([$by_id[]
          | select(.type == "solution" or .type == "use_case")
          | .gen_ep as $g
          | select([(.verified // [])[] | select((.by | startswith("human:")) and .ep >= $g)] | length == 0)
          | row] | sort_by(.id)),
        expired: ([$by_id[]
          | select(.stale_ep != null and .stale_ep < $now_ep)
          | row] | sort_by(.id)),
        stale_after_beyond_interval: ([$by_id[]
          | .type as $t
          | select(.stale_ep != null and ($interval_days | has($t)))
          | .gen_ep as $g
          | ([$g] + [(.verified // [])[] | select((.by | startswith("human:")) and .ep >= $g) | .ep] | max) as $origin
          | select(.stale_ep > $origin + $interval_days[$t] * 86400)
          | row] | sort_by(.id)),
        # 記録は、上流の generated.at が記録と同じ時刻のときだけ候補に当たる。当たっても候補は残す。
        review_candidates: (newer(candidate_relations) | map(del(.name) | .id as $down | .upstreams |= map(
          . as $up
          | ([$keep_records[]
              | select(.item == $down and .upstream == $up.id and (.generated_at | epoch) == ($up.at | epoch))][0]) as $rec
          | if $rec then . + {kept: ($rec | {by, at, reason})} else . end)))
      }
    end'); then
  echo "sara-fresh: sara check の JSON と frontmatter を突き合わせられない" >&2
  exit 2
fi

if printf '%s' "$result" | jq -e 'has("now_error")' >/dev/null; then
  echo "sara-fresh: SARA_FRESH_NOW を時刻として読めない: ${SARA_FRESH_NOW-}" >&2
  exit 2
fi

if printf '%s' "$result" | jq -e 'has("errors")' >/dev/null; then
  echo "sara-fresh: frontmatter を読めない item がある:" >&2
  printf '%s' "$result" | jq -r '.errors[] | "  " + .' >&2
  exit 2
fi

if printf '%s' "$result" | jq -e 'has("keep_errors")' >/dev/null; then
  echo "sara-fresh: 据え置きの記録が決まった形でない: $keep_file" >&2
  printf '%s' "$result" | jq -r '.keep_errors[] | "  " + .' >&2
  exit 2
fi

# 節 2 で比べる本文: frontmatter の外の行から、コードフェンスの外の H1 の行と、位置を問わず "- ステータス:" の行を除き、空白を取り去る。
body_of() {
  awk '
    NR == 1 && $0 == "---" { fm = 1; next }
    fm { if ($0 == "---") fm = 0; next }
    /^ *(```|~~~)/ { fence = !fence }
    (!fence && /^# /) || /^- ステータス:/ { next }
    { gsub(/[[:space:]]+/, ""); if ($0 != "") print }
  '
}

# 標準入力の JSON 1 つを、キーを並べ替えて空白を除いた形で出す。配列の順は保つ。値が 1 つでなければ失敗する。
json_norm() {
  jq -S -c -s 'if length == 1 then .[0] else error("not a single JSON value") end' 2>/dev/null
}

# 標準入力の item の generated.at を値の文字列のまま出す。
generated_at_of() {
  awk 'NR == 1 { if ($0 != "---") exit; next } $0 == "---" { exit } { print }' | yq '.generated.at // ""'
}

if [ "$base_set" -eq 1 ]; then
  if ! base_paths=$(git ls-tree -r -z --name-only "$merge_base" | tr '\0' '\n') ||
    ! changed_paths=$(git diff -z --no-renames --name-only "$merge_base" -- | tr '\0' '\n'); then
    echo "sara-fresh: merge-base $merge_base と作業ツリーの差分を取れない" >&2
    exit 2
  fi
  declare -A in_base=() changed=()
  while IFS= read -r p; do [ -n "$p" ] && in_base[$p]=1; done <<<"$base_paths"
  while IFS= read -r p; do [ -n "$p" ] && changed[$p]=1; done <<<"$changed_paths"

  rows=''
  while IFS=$'\t' read -r id name file type; do
    [ -n "$id" ] || continue
    if [ -n "${in_base[$file]-}" ]; then
      old=$file
    else
      # base に同じパスが無い item は、同じ ID を持つ base のファイルを旧パスとみなす。見つからなければ新規。
      old=$(git grep -l -E "^id: *\"?${id}\"? *\$" "$merge_base" -- '*.md' || true)
      old=${old%%$'\n'*}
      old=${old#"${merge_base}:"}
      [ -n "$old" ] || continue
    fi
    json_changed=0
    if [ "$type" = test_condition ]; then
      old_json=${old%.md}.test-design.json new_json=${file%.md}.test-design.json
      # 未追跡の JSON は git diff に出ないため、base に無く作業ツリーにあるものも比べる。
      if [ "$old_json" != "$new_json" ] || [ -n "${changed[$new_json]-}" ] ||
        { [ -z "${in_base[$old_json]-}" ] && [ -f "$new_json" ]; }; then
        old_norm='' new_norm=''
        if [ -n "${in_base[$old_json]-}" ] &&
          ! old_norm=$(git show "${merge_base}:${old_json}" | json_norm); then
          echo "sara-fresh: merge-base の $old_json を JSON として読めない" >&2
          exit 2
        fi
        if [ -f "$new_json" ] && ! new_norm=$(json_norm <"$new_json"); then
          echo "sara-fresh: $new_json を JSON として読めない" >&2
          exit 2
        fi
        [ "$old_norm" = "$new_norm" ] || json_changed=1
      fi
    fi
    [ "$json_changed" -eq 1 ] || [ "$old" != "$file" ] || [ -n "${changed[$file]-}" ] || continue
    if ! old_content=$(git show "${merge_base}:${old}"); then
      echo "sara-fresh: merge-base の $old を読めない" >&2
      exit 2
    fi
    new_content=$(<"$file")
    [ "$json_changed" -eq 1 ] || [ "$(body_of <<<"$old_content")" != "$(body_of <<<"$new_content")" ] || continue
    if ! old_at=$(generated_at_of <<<"$old_content") || ! new_at=$(generated_at_of <<<"$new_content"); then
      echo "sara-fresh: frontmatter を YAML として読めない item がある:" >&2
      echo "  $file" >&2
      exit 2
    fi
    [ "$old_at" = "$new_at" ] || continue
    rows+="${id}"$'\t'"${name}"$'\t'"${file}"$'\n'
  done < <(printf '%s' "$graph" | jq -r '.items[] | select(.fields.status? != "deprecated") | [.id, .name, (.file | ltrimstr("./")), .type] | @tsv')

  # result は引数長の上限を超えうるため標準入力で渡す。
  result=$(printf '%s' "$result" | jq --rawfile rows <(printf '%s' "$rows") '
    ([$rows | split("\n")[] | select(. != "") | split("\t") | {id: .[0], name: .[1], file: .[2]}] | sort_by(.id)) as $gen
    | {stale, generated_not_updated: $gen, unverified_high_risk, unverified_validation, expired, stale_after_beyond_interval,
       review_candidates}')
fi

if [ "$json_out" -eq 1 ]; then
  printf '%s' "$result" | jq '.'
else
  printf '%s' "$result" | jq -r '
    def section(title; rows):
      ["## " + title]
      + (if (rows | length) == 0 then ["なし"] else rows end);
    section("再確認待ち（refines の上流の generated.at が基準時刻より新しい item）";
      [.stale[] | "\(.id)\t\(.name)\t\(.file)\t\([.upstreams[].id] | unique | join(","))"])
    + (if has("generated_not_updated") then
        [""]
        + section("generated の更新漏れ（base との差分で本文が変わったのに generated.at が変わっていない item）";
          [.generated_not_updated[] | "\(.id)\t\(.name)\t\(.file)"])
      else [] end)
    + [""]
    + section("human: の verified が無い high の risk";
      [.unverified_high_risk[] | "\(.id)\t\(.name)\t\(.file)"])
    + [""]
    + section("human: の verified が無い solution と use_case";
      [.unverified_validation[] | "\(.id)\t\(.name)\t\(.file)"])
    + [""]
    + section("stale_after の期限切れ（stale_after が現在時刻より前の item）";
      [.expired[] | "\(.id)\t\(.name)\t\(.file)"])
    + [""]
    + section("stale_after の間隔の超過（stale_after が起点 + 間隔の日数より先の item）";
      [.stale_after_beyond_interval[] | "\(.id)\t\(.name)\t\(.file)"])
    + [""]
    + section("見直しの候補（refines のほかの relation で、上流の generated.at が基準時刻より新しい item）";
      [.review_candidates[] | "\(.id)\t\(.file)\t\([.upstreams[].id] | unique | join(","))\t\([.upstreams[] | select(.kept) | .id] | unique | join(","))"])
    | .[]'
fi

# 見直しの候補は情報なので数えない。
if printf '%s' "$result" | jq -e '[.stale, .generated_not_updated // [], .unverified_high_risk, .unverified_validation,
  .expired, .stale_after_beyond_interval | length] | add > 0' >/dev/null; then
  exit 1
fi
