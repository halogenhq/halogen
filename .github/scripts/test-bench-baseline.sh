#!/usr/bin/env bash
set -euo pipefail
script="$PWD/.github/scripts/bench-baseline.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export GITHUB_REPOSITORY=example/panel GITHUB_ENV="$work/env" ENGINE=sqlite JOB='bench on SQLite'
export BENCH_ROWS=10000,1000000 WITHOUT_BASELINE=false
export report='{"engine":"sqlite","bundle":[{}],"scales":[{"rows":10000,"cases":[{}]},{"rows":1000000,"cases":[{}]}]}'

gh() {
    case $2 in
        list) echo '[{"databaseId":5,"event":"push"},{"databaseId":4,"event":"push"},{"databaseId":3,"event":"push"},{"databaseId":2,"event":"push"},{"databaseId":1,"event":"workflow_dispatch"}]' ;;
        view)
            [[ $3 != 5 ]] || return 1
            if [[ $3 == 4 ]]; then
                echo '{"jobs":[{"name":"bench on MySQL","conclusion":"success"}]}'
            else
                echo '{"jobs":[{"name":"bench on SQLite","conclusion":"success"}]}'
            fi ;;
        download)
            [[ $3 != 3 ]] || return 1
            mkdir -p "${!#}"
            if [[ $3 == 2 ]]; then
                echo "${report/sqlite/mysql}" > "${!#}/sqlite.json"
            else
                echo "$report" > "${!#}/sqlite.json"
            fi ;;
        *) return 1 ;;
    esac
}
export -f gh

bash "$script"
grep -Fx "BENCH_BASELINE=$work/baseline/1/sqlite.json" "$GITHUB_ENV"
: > "$GITHUB_ENV"
export report='{"engine":"sqlite","bundle":[{}],"scales":[]}'
if bash "$script" > missing; then exit 1; fi
grep -q "No complete sqlite report" missing
WITHOUT_BASELINE=true bash "$script" > bootstrap
grep -q "initial sqlite baseline" bootstrap
[[ ! -s $GITHUB_ENV ]]
