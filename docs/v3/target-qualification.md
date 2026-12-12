# Skrynia target qualification plan (K0)

This plan defines what may count as evidence for the owner-approved target in
current `docs/intent-records` (ABI 3.3, 2026-12-12). It does not assert that the target is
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
   descriptor or filesystem policy limits added by the kernel; accept existing
   dependency defaults and do not circumvent them with extra code. No
   superseded API claims presented as current, and no old shared-RAM-pointer
   ABI shims.
2. **ABI conformance:** fixed 21-function inventory from `target-abi.md`;
   new versioned namespace, private linear-memory `u64` buffer validation,
   bulk read/write including EOF and partial progress, scalar read1/write1;
   signed relative seek and forward input skips; atomic bounded truncation of
   disk and RAM including opened file aliases and concurrent size changes;
   RAM growth with backing and zeroes before success, atomic failure and tail
   discard; byte atomicity and
   disjoint writes under concurrency; sequentially consistent single-byte CAS
   with release/acquire publication; root `open_directory("user/.")` / `open_directory("operator/.")` plus `sync`;
   generic direct-ABI `eval` with the root entrypoint, imports and FFI, fresh
   child stores and private memory, the same request descriptor table returned
   in the state the child left it on return or trap (including cursor changes,
   opens and closes), explicit input/output descriptors, nested eval;
   private eval code snapshots; arbitrary typed named FFI with discovery and no replay.
3. **Failure and durability:** bounds, EOF, invalid operands, descriptor and
   path errors, trap recovery, crash/restart durability of directory
   mutations, actual out-of-resource failures and supported valid operations.
   Do not require exceeding existing dependency defaults, exhaustion of the
   host or benchmarks.
4. **Integration:** exact kernel head, generic typed-discovery and execution
   interoperability tests on a disposable instance, and independent review.
   The copy signature remains owner-unresolved and is not a gate artifact.

## Explicit non-goals

No production deployment, DNS/TLS/secret mutation, data migration on real
data, or reuse of old fuel/compile-time quota gates as target acceptance.
Downstream design and release qualification are outside this plan.
