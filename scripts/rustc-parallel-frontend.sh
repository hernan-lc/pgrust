#!/bin/sh
# Opt-in rustc wrapper for local development on toolchains with the unstable
# parallel frontend (Termux's system Rust 1.99 does; the repository's pinned
# Rust 1.96 does not). Cargo invokes a RUSTC_WRAPPER as:
#   wrapper <rustc> <rustc arguments...>
# This wrapper enables the frontend only for the large serial workspace crates
# named in PGRUST_PARALLEL_FRONTEND_CRATES, leaving dependency and small-crate
# invocations untouched so Cargo's existing cross-crate parallelism is not
# multiplied by a frontend thread pool in every rustc process.

rustc=$1
shift

crate=
prev=
for arg in "$@"; do
    if [ "$prev" = "--crate-name" ]; then
        crate=$arg
        break
    fi
    prev=$arg
done

# Comma-separated crate names. gravity_lowerv4 is the measured default: direct
# rustc metadata compilation on Termux took 53.9s serial and 28.3s with four
# frontend jobs. Additional candidates can be enabled without editing the
# script, for example:
#   PGRUST_PARALLEL_FRONTEND_CRATES=gravity_lowerv4,gravity_exec,gravity_hosts
crates=${PGRUST_PARALLEL_FRONTEND_CRATES:-gravity_lowerv4}
jobs=${PGRUST_JOBS_FRONTEND:-4}

case ",$crates," in
    *",$crate,"*)
        # --jobs-frontend is unstable-options on Rust 1.99. Keep RUSTC_BOOTSTRAP
        # scoped to this rustc invocation; do not opt the whole build into
        # unstable compiler behavior for crates that do not need the flag.
        RUSTC_BOOTSTRAP=1
        export RUSTC_BOOTSTRAP
        exec "$rustc" -Z unstable-options "--jobs-frontend=$jobs" "$@"
        ;;
esac

exec "$rustc" "$@"
