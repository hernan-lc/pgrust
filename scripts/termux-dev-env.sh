# Source this file for local Termux development:
#   . scripts/termux-dev-env.sh
#
# These settings trade the repository's vendored/reproducible native-library
# build for a faster device-local iteration build. Do not use them for release
# artifacts or for validating vendor-specific build problems.

# OpenSSL is otherwise compiled from openssl-src even in feature-minimal dev
# builds because auth, LDAP/TLS, OAuth validation, pgclient and be_secure all
# reach openssl-sys. Termux's pkg openssl is new enough for local iteration.
if [ -n "${PREFIX:-}" ] && [ -e "$PREFIX/lib/libssl.so" ]; then
    export OPENSSL_NO_VENDOR=1
    export OPENSSL_DIR="$PREFIX"
fi

# zstd-sys can use pkg-config. Termux's zstd version matches the bundled
# zstd-sys source closely enough for dev builds; release builds stay vendored.
export ZSTD_SYS_USE_PKG_CONFIG=1

# The root profile disables incremental compilation because some upstream
# workflows use fresh worktrees. A persistent Termux checkout usually benefits
# from it; override before sourcing if an experiment says otherwise.
: "${CARGO_INCREMENTAL:=1}"
export CARGO_INCREMENTAL

# Six parallel jobs are a conservative starting point on an 8-core/8 GiB
# device. Measure 4/6/8 with scripts/dev-build-matrix.py rather than assuming.
: "${CARGO_BUILD_JOBS:=6}"
export CARGO_BUILD_JOBS

# Experimental opt-in: Rust 1.99's unstable parallel frontend almost halves
# the measured metadata-compile time of gravity_lowerv4 on Termux (53.9s ->
# 28.3s with four frontend jobs). The pinned repository toolchain is older, so
# this is never enabled by default. Set PGRUST_PARALLEL_FRONTEND=1 before
# sourcing this file to route rustc through scripts/rustc-parallel-frontend.sh.
# The wrapper applies the unstable flag only to PGRUST_PARALLEL_FRONTEND_CRATES
# (default: gravity_lowerv4); it is incompatible with an existing RUSTC_WRAPPER
# because this script does not implement wrapper chaining.
if [ "${PGRUST_PARALLEL_FRONTEND:-0}" = "1" ]; then
    if [ -z "${RUSTC_WRAPPER:-}" ] && [ -n "${BASH_SOURCE:-}" ]; then
        _pgrust_env_dir=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
        export RUSTC_WRAPPER="$_pgrust_env_dir/rustc-parallel-frontend.sh"
        unset _pgrust_env_dir
    elif [ -z "${RUSTC_WRAPPER:-}" ]; then
        echo "termux-dev-env: PGRUST_PARALLEL_FRONTEND needs bash source semantics" >&2
    else
        echo "termux-dev-env: RUSTC_WRAPPER already set; parallel frontend not enabled" >&2
    fi
fi

# Optional: sccache (pkg install sccache). Measured on Termux: wall-clock
# neutral (fresh builds are link-bound; incremental touch rebuilds slightly
# slower through the cache), CPU roughly halved on fresh target dirs. Opt in
# per shell with:  CARGO_BUILD_RUSTC_WRAPPER=sccache . scripts/termux-dev-env.sh
# (.cargo/config.toml sets SCCACHE_ALLOW_INCREMENTAL=cache so the wrapper
# accepts cargo's incremental rustc invocations.)

# RE2 is optional in dev. Prefer installing it so regex behavior matches the
# normal native build:
#   pkg install libre2
# If regex work is irrelevant and libre2 is unavailable, uncomment:
# export PGRUST_FORCE_NO_RE2=1
