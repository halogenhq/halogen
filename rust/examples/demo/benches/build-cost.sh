#!/usr/bin/env bash
# The Forge's build cost, which bench.yml's build suite measures on a hosted runner (P74 T74.21): the LLVM lines of its
# library, the time and peak memory of a check and of a build of the library alone, and what one more minimal resource
# (a copy of the tags') and one more full one (a copy of the posts') add to each. A check is the macros' expansion and
# the type and borrow checks of what they emit; a build adds LLVM. Times are the median of RUNS runs, without
# incremental compilation, in CI's profile.
#
#   rust/examples/demo/benches/build-cost.sh <checkout> <output directory>
#
# It writes report.md, the LLVM lines as llvm-lines.txt and with the full copy as llvm-lines-full.txt, and
# per-resource.txt, the functions whose LLVM lines the full copy adds, which shows what each resource compiles again.
set -euo pipefail
shopt -s inherit_errexit

checkout=$(cd "$1" && pwd)
out=$(mkdir -p "$2" && cd "$2" && pwd)
runs=${RUNS:-3}
here=$(cd "$(dirname "$0")" && pwd)
export CARGO_INCREMENTAL=0
cd "$checkout/rust"
forge=examples/demo
args=(-p halogen-demo --lib --profile ci --locked)

# The median seconds and the peak megabytes of RUNS runs of `cargo $1` over the library alone.
measure() {
    local times=() peak=0 time rss
    for _ in $(seq "$runs"); do
        touch "$forge/src/lib.rs"
        /usr/bin/time -f '%e %M' -o "$out/time" cargo "$1" "${args[@]}" --quiet
        read -r time rss <"$out/time"
        times+=("$time")
        ((rss > peak)) && peak=$rss
    done
    printf '%s %d\n' "$(printf '%s\n' "${times[@]}" | sort -n | sed -n "$(((runs + 1) / 2))p")" $((peak / 1024))
}

# Copies the resource of `$1.rs` as `Measured$2`, and registers it in the admin panel beside the posts.
add_resource() {
    local file=$1 type=$2 anchor='.resource::<resources::PostResource>()'
    sed "s/\b$type\b/Measured$type/g" "$forge/src/admin/resources/$file.rs" >"$forge/src/admin/resources/measured.rs"
    echo 'pub(crate) mod measured;' >>"$forge/src/admin/resources/mod.rs"
    grep -qF "$anchor" "$forge/src/admin/mod.rs"
    sed -i "s/$anchor/$anchor.resource::<resources::measured::Measured$type>()/" "$forge/src/admin/mod.rs"
}

remove_resource() {
    rm "$forge/src/admin/resources/measured.rs"
    git checkout -- "$forge/src/admin/resources/mod.rs" "$forge/src/admin/mod.rs"
}

lines() {
    cargo llvm-lines "${args[@]}" --quiet >"$out/$1"
}

cargo build "${args[@]}" --quiet
cargo check "${args[@]}" --quiet
measured=$(measure check)
read -r check check_peak <<<"$measured"
measured=$(measure build)
read -r build build_peak <<<"$measured"
lines llvm-lines.txt

add_resource tags TagResource
measured=$(measure check)
read -r minimal_check _ <<<"$measured"
measured=$(measure build)
read -r minimal_build _ <<<"$measured"
remove_resource

add_resource posts PostResource
measured=$(measure check)
read -r full_check _ <<<"$measured"
measured=$(measure build)
read -r full_build _ <<<"$measured"
lines llvm-lines-full.txt
remove_resource

python3 -I "$here/build-cost.py" "$out/llvm-lines.txt" "$out/llvm-lines-full.txt" >"$out/per-resource.txt"
measured=$(python3 -I "$here/build-cost.py" "$out/llvm-lines.txt")
read -r total copies <<<"$measured"
measured=$(python3 -I "$here/build-cost.py" "$out/llvm-lines-full.txt")
read -r full_total _ <<<"$measured"

delta() { awk -v a="$1" -v b="$2" 'BEGIN { printf "%.2f", b - a }'; }

cat >"$out/report.md" <<EOF
| $(git -C "$checkout" rev-parse --short HEAD) | Check | Build |
|---|--:|--:|
| The Forge's library | $check s, $check_peak MB | $build s, $build_peak MB |
| One more minimal resource | $(delta "$check" "$minimal_check") s | $(delta "$build" "$minimal_build") s |
| One more full resource | $(delta "$check" "$full_check") s | $(delta "$build" "$full_build") s |

- LLVM lines: $total in $copies functions; the full copy adds $((full_total - total)).
EOF
cat "$out/report.md"
