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

# RE2 is optional in dev. Prefer installing it so regex behavior matches the
# normal native build:
#   pkg install libre2
# If regex work is irrelevant and libre2 is unavailable, uncomment:
# export PGRUST_FORCE_NO_RE2=1
