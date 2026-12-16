#!/usr/bin/env bash
# The gate's own cargo home (scripts/setup-workarea.sh makes it, offline, with no
# automatic cleaning of its package cache). The gate never uses ~/.cargo: another
# program's lock on that package cache is a wait the gate's stall rule cannot tell
# from a hang, and a download mid-gate is an input nobody recorded.
#
#   cargo-home.sh fetch HOME     # every committed lock file's crates into HOME (online),
#                                # with a record: each lock file's sha256, the sources,
#                                # the crate count and a sha256 over their sums; then
#                                # the sources into HOME/vendor and the build home
#   cargo-home.sh runs HOME N    # N homes for runs side by side, printed dir
#
# Layout of HOME:
#   registry/, git/  the download cache `cargo fetch --locked` fills; no build reads it
#   vendor/          every dependency's sources (`cargo vendor`), at this one path
#   build/           the builds' CARGO_HOME: only a config.toml (offline, sources
#                    replaced by vendor/)
#   runs/sN/         the same config.toml, one home per run side by side
#
# Cargo takes the package cache's lock while it resolves, even offline, so runs side
# by side in one home wait on each other: each gets a home of its own. Cargo also
# fingerprints a dependency by the absolute path of its sources, so every home must
# read the sources at the same path, or each run would rebuild every dependency the
# build compiled: the homes hold no sources, all of them read vendor/.
# Run from the repository's top directory.
set -euo pipefail
cmd=${1:?usage: cargo-home.sh fetch HOME | runs HOME N}
home=${2:?usage: cargo-home.sh fetch HOME | runs HOME N}
[ -f "$home/config.toml" ] || { echo "cargo-home: $home has no config.toml (run scripts/setup-workarea.sh)" >&2; exit 2; }

# The fetch key: the lock files and what HOME holds (registry crate files, git checkouts).
fetch_key() {
    {
        git ls-files -z '*Cargo.lock' | xargs -0r sha256sum
        # A home with no git checkouts (or never fetched) is still a home: missing parts list nothing.
        (cd "$home" && find registry/cache git/checkouts -mindepth 2 -maxdepth 3 2>/dev/null | LC_ALL=C sort) || :
        cat "$home/.crate-sums" 2>/dev/null || :
    } | sha256sum | cut -c1-64
}

# The config every build and run home holds: offline, sources replaced by vendor/, and
# HOME's path remapped to `cargo-home` in everything rustc writes (panic locations,
# debug info), so no shipped binary holds this machine's path to a dependency's
# sources (scripts/check-shipped-paths.sh). The gate and every build in these homes
# read the same flags; trim-paths would do it per profile but is unstable on the
# pinned toolchain. A lane that sets its target's own RUSTFLAGS replaces these.
home_config() {
    local real flags
    real=$(cd "$home" && pwd -P)
    case "$home$real" in *'"'* | *\\*) echo "cargo-home: $home: a quote or backslash in the path" >&2; exit 2 ;; esac
    flags="\"--remap-path-prefix=${home%/}=cargo-home\""
    [ "$real" = "${home%/}" ] || flags="$flags, \"--remap-path-prefix=$real=cargo-home\""
    # With the rust-src component installed, rustc points the standard library's
    # /rustc/<hash> paths back at the sysroot's copy, and std code built into a binary
    # carries the toolchain's path under HOME: map it back.
    local sysroot hash
    sysroot=$(rustc --print sysroot)
    hash=$(rustc -vV | sed -n 's/^commit-hash: //p')
    case "$sysroot" in *'"'* | *\\*) echo "cargo-home: $sysroot: a quote or backslash in the path" >&2; exit 2 ;; esac
    [ -z "$hash" ] || flags="$flags, \"--remap-path-prefix=$sysroot/lib/rustlib/src/rust=/rustc/$hash\""
    printf '%s\n' "# Written by scripts/cargo-home.sh: a home of the gate's cargo home $home." \
        "[net]" "offline = true" "[cache]" 'auto-clean-frequency = "never"' \
        "[build]" "rustflags = [$flags]" ""
    cat "$home/vendor.toml"
}

case "$cmd" in
fetch)
    rc=0
    mapfile -t locks < <(git ls-files '*Cargo.lock')
    [ ${#locks[@]} -gt 0 ] || { echo "fetch: no committed Cargo.lock"; exit 1; }
    echo "fetch: CARGO_HOME=$home"
    syncs=()
    for lock in "${locks[@]}"; do
        echo "fetch: $lock sha256 $(sha256sum "$lock" | cut -d' ' -f1)"
        CARGO_HOME=$home cargo fetch --locked --config net.offline=false \
            --manifest-path "$(dirname "$lock")/Cargo.toml" || { echo "fetch: $lock: cargo fetch failed"; rc=1; }
        [ "$lock" = Cargo.lock ] || syncs+=(--sync "$(dirname "$lock")/Cargo.toml")
    done
    [ $rc = 0 ] || exit $rc
    echo "fetch: sources: $(sed -n 's/^source = "\([a-z]*+[^?#"]*\)[^#"]*\(#[0-9a-f]*\)\{0,1\}".*/\1\2/p' "${locks[@]}" | sort -u | tr '\n' ' ')"
    (cd "$home/registry/cache" 2>/dev/null && find . -name '*.crate' -print0 | LC_ALL=C sort -z | xargs -0r sha256sum) \
        >"$home/.crate-sums" || : >"$home/.crate-sums"
    echo "fetch: $(grep -c . "$home/.crate-sums") registry crate files, sha256 over their sums $(sha256sum <"$home/.crate-sums" | cut -c1-64)"
    echo "fetch: $(find "$home/git/checkouts" -mindepth 2 -maxdepth 2 -type d 2>/dev/null | wc -l) git checkouts"
    key=$(fetch_key)
    echo "fetch: key $key"
    # The sources, vendored again only when the fetch changed what HOME holds: the
    # files then keep their times, so nothing built from them goes stale.
    if [ "$(cat "$home/vendor/.fetch-key" 2>/dev/null)" != "$key" ]; then
        rm -rf "$home/vendor.new"
        CARGO_HOME=$home cargo vendor --frozen --versioned-dirs "${syncs[@]}" "$home/vendor.new" \
            >"$home/vendor.toml.new" || { echo "fetch: cargo vendor failed"; exit 1; }
        sed -i "s|$home/vendor.new|$home/vendor|" "$home/vendor.toml.new"
        echo "$key" >"$home/vendor.new/.fetch-key"
        rm -rf "$home/vendor"
        mv "$home/vendor.new" "$home/vendor"
        mv "$home/vendor.toml.new" "$home/vendor.toml"
    fi
    echo "fetch: $(find "$home/vendor" -mindepth 1 -maxdepth 1 -type d | wc -l) packages in $home/vendor"
    mkdir -p "$home/build"
    home_config >"$home/build/config.toml"
    echo "fetch: build home $home/build" ;;
runs)
    n=${3:?usage: cargo-home.sh runs HOME N}
    [ -f "$home/vendor.toml" ] || { echo "cargo-home: $home is not fetched (no vendor.toml)" >&2; exit 2; }
    for i in $(seq 1 "$n"); do
        mkdir -p "$home/runs/s$i"
        home_config >"$home/runs/s$i/config.toml"
    done
    echo "$home/runs" ;;
*)
    echo "cargo-home: unknown command $cmd" >&2; exit 2 ;;
esac
