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

Termux's system Rust 1.99 has an unstable parallel rustc frontend. Direct measurement of the serial `gravity_lowerv4` metadata compile was 53.9s normally and 28.3s with four frontend jobs. It is opt-in because the pinned repository toolchain does not support the flag:

```bash
PGRUST_PARALLEL_FRONTEND=1 . scripts/termux-dev-env.sh
# Optional: comma-separated crate names and thread count
# export PGRUST_PARALLEL_FRONTEND_CRATES=gravity_lowerv4,gravity_exec
# export PGRUST_JOBS_FRONTEND=4
```

Do not enable this when `RUSTC_WRAPPER` is already needed for another tool; `scripts/rustc-parallel-frontend.sh` does not implement wrapper chaining.

Workspace hygiene check:

```bash
python3 scripts/check-workspace-deps.py --enforce
```

Test suites that use `autotests = false` have a `tests/registered.rs` guard. New integration-test files must be added either to the suite root or as an explicit `[[test]]` target. Do not merge tests that use global allocators, process-wide seam state, environment mutation, `/proc`, cwd changes, custom harnesses, or incompatible pool/memory configuration.

Termux currently uses the system Rust toolchain rather than the pinned rustup toolchain. As a result, `cargo lint` on a newer compiler can fail on newly introduced upstream lints or standard-library deprecations that do not exist under the pinned toolchain; treat that separately from compile validation. `cargo check --workspace --exclude fuzzgen --all-targets --locked` is the important broad compile gate available in Termux.


DRY test infrastructure:

- New `autotests = false` integration suites must use `test_registry` for registration guards and process-isolated child runners. Do not copy `standalone_reason`, `pub_statics`, `process_module_stems`, or coordinator implementations into a suite.
- `gravity_lowerv4_it` uses the same `test_registry` implementation with a cross-package `RegistryPaths` layout. Its guard intentionally remains a standalone `registered` target, and its `StandalonePolicy::RootOnly` means process-wide state must use `PROCESS_MODULES`; only crate-root requirements such as a global allocator or `current_exe` may justify standalone targets.
- Use `pg_errno` for new Unix/Windows-libc errno access instead of adding another `__errno`/`__errno_location`/`__error` cfg copy. Existing raw bindings in `common/ip`, `init_small::oom`, and `adt_float` are platform/FFI-special cases; migrate them only with target-specific validation.
- Run `python3 scripts/check-test-registry-dry.py` after touching consolidated test suites.
