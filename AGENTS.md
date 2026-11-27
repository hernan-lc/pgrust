# Build and verification notes

This workspace is very large: hundreds of internal microcrates dominate build cost. Do not use the broad `--all-targets` workspace lane for ordinary iteration.

Useful lanes:

```bash
cargo check-fast   # feature-minimal main_main without native-code/TPDE
cargo lint-fast    # clippy for the same lane
cargo check-libs   # workspace libs only, no test/bench/example targets
cargo check-dev    # broad workspace + all targets; pre-merge validation
cargo lint         # broad clippy + all targets; pre-merge validation
```

For crate-local iteration prefer:

```bash
cargo check -p <crate> --lib --locked
cargo check -p <crate> --all-targets --locked
cargo test -p <crate> --locked
```

On Termux, source `scripts/termux-dev-env.sh` before large builds. It uses system OpenSSL/zstd, enables incremental compilation and chooses conservative parallelism. Install `libre2` with `pkg install libre2` when regex behavior matters. Without `OPENSSL_NO_VENDOR=1`, openssl-src requires Perl and a slow vendored OpenSSL build.

Measure build lanes with:

```bash
python3 scripts/dev-build-matrix.py --inventory
python3 scripts/dev-build-matrix.py --run main-fast --target-dir target/dev
```

Workspace hygiene check:

```bash
python3 scripts/check-workspace-deps.py --enforce
```

Test suites that use `autotests = false` have a `tests/registered.rs` guard. New integration-test files must be added either to the suite root or as an explicit `[[test]]` target. Do not merge tests that use global allocators, process-wide seam state, environment mutation, `/proc`, cwd changes, custom harnesses, or incompatible pool/memory configuration.

Termux currently uses the system Rust toolchain rather than the pinned rustup toolchain. As a result, `cargo lint` on a newer compiler can fail on newly introduced upstream lints or standard-library deprecations that do not exist under the pinned toolchain; treat that separately from compile validation. `cargo check --workspace --exclude fuzzgen --all-targets --locked` is the important broad compile gate available in Termux.
