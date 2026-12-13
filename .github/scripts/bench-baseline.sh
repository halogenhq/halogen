#!/usr/bin/env bash
set -euo pipefail

runs=$(gh run list --repo "$GITHUB_REPOSITORY" --workflow bench.yml --branch main --status completed \
    --limit 50 --json databaseId,event | jq -r '.[] | select(.event == "push" or .event == "workflow_dispatch") | .databaseId')
for run in $runs; do
    jobs=$(gh run view "$run" --repo "$GITHUB_REPOSITORY" --json jobs) || continue
    jq -e 'any(.jobs[]; .name == env.JOB and .conclusion == "success")' <<< "$jobs" >/dev/null || continue

    # A download can fail partway through, so each candidate has a directory of its own.
    dir="$PWD/baseline/$run"
    if gh run download "$run" --repo "$GITHUB_REPOSITORY" --name "bench-$ENGINE" --dir "$dir" &&
        jq -e '
            .engine == env.ENGINE and
            (.bundle | length > 0) and
            ([.scales[].rows] == (env.BENCH_ROWS | split(",") | map(tonumber))) and
            all(.scales[]; (.cases | length > 0) and (.failed | length == 0))
        ' "$dir/$ENGINE.json" >/dev/null; then
        echo "::notice::Using the $ENGINE report from main run $run."
        echo "BENCH_BASELINE=$dir/$ENGINE.json" >> "$GITHUB_ENV"
        exit 0
    fi
done
if [[ $WITHOUT_BASELINE == true ]]; then
    echo "::warning::Creating the initial $ENGINE baseline under the bench-without-baseline label."
    exit 0
fi
echo "::error::No complete $ENGINE report from a passing bench in the last 50 main runs. Run bench on main or use bench-without-baseline for an initial baseline."
exit 1
