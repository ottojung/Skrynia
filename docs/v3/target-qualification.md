# Skrynia target qualification plan (K0)

This plan defines what may count as evidence for the owner-approved target in
current `docs/intent-records` (ABI 3.1, 2026-11-27). It does not assert that the target is
qualified. Old-ABI qualification results, pins and release gates are
historical evidence only; they are not reused as new acceptance.

## Exact-head discipline

Every claim names the repository, branch, commit `HEAD`, tree, parent and the
commands run at that exact checkout. Checks are rerun after a rebase or a new
head. No result is reported from a dirty or unpushed checkout.

## Gates before target release candidate

1. **Static boundary:** `make source-check`, `cargo fmt --all -- --check`,
   source linter (50 code lines/file, 10 entries/dir, sibling-only imports),
   strict Clippy (`correctness`, `suspicious`, `perf`, `complexity`).
   No obsolete imports, no artificial compilation, execution, transport, FFI,
   descriptor or filesystem policy limits (including dependency defaults);
   review the intent record and distinguish actual host/ABI bounds. No
   superseded API claims presented as current, and no old shared-RAM-pointer
   ABI shims.
2. **ABI conformance:** fixed 21-function inventory from `target-abi.md`;
   new versioned namespace, private linear-memory `u64` buffer validation,
   bulk read/write including EOF and partial progress, scalar read1/write1;
   signed relative seek, forward input skips, shared RAM and dynamic resize; byte atomicity and
   disjoint writes under concurrency; sequentially consistent single-byte CAS
   with release/acquire publication; root `open_directory("user/.")` / `open_directory("operator/.")` plus `sync`;
   generic zero-or-one function `eval` with exact type validation, originating
   context execution, fresh child stores, no implicit imports or mandatory
   child memory; private eval code snapshots; arbitrary typed named FFI with discovery and no replay.
3. **Failure and durability:** bounds, EOF, invalid operands, descriptor and
   path errors, trap recovery, crash/restart durability of directory
   mutations, actual out-of-resource failures and unrestricted valid operations.
   Exercise representative valid modules, streams and syscall signatures that
   exceed former artificial limits where practical. Do not require exhaustion
   of the host or benchmarks.
4. **Integration:** exact kernel head, generic typed-discovery and execution
   interoperability tests on a disposable instance, and independent review.
   The copy signature remains owner-unresolved and is not a gate artifact.

## Explicit non-goals

No production deployment, DNS/TLS/secret mutation, data migration on real
data, or reuse of old fuel/compile-time quota gates as target acceptance.
Downstream design and release qualification are outside this plan.
