$id-6212596314252106
title: Generic Rust execution kernel
date: 2026/11/12
source: @ottojung
kind: requirement
superseded-in-part: 2026/11/30 by $id-20261130-rust-server-perf-supersession (performance framing/goal only; requirements below remain)

Skrynia's generic HTTP transport and WASM execution kernel shall be implemented exclusively in Rust. Preserve filesystem durability and defined machine semantics. Report invalid WASM, invalid API operands and actual host I/O failures correctly. Do not enforce discretionary security or resource policies; see userland-resource-metering.md. Application-level persistent schemas, journals and recovery belong to userland programs, not the native kernel. The kernel must pass transport, filesystem, execution, crash and concurrency qualification.

$id-0381283944881954
title: Rust source quality
date: 2026/11/12
source: @ottojung
kind: requirement
superseded-in-part: 2026/11/30 by $id-20261130-rust-server-perf-supersession (verified-throughput/benchmarking clauses only; source-quality, lint, durability, and executor requirements remain)

Adopt the Ivanka structural linter: at most 50 nonblank, noncomment Rust code lines per source file; at most 10 direct entries per directory in Rust source/lint/test trees; sibling-only local imports. Use unmodified default rustfmt and enforce these requirements with CI, tests, and strict Clippy correctness, suspicious, performance, and complexity checks. The Clippy `perf` category is retained as static code-quality lint, not as a benchmark or performance goal. The server must avoid blocking asynchronous executor workers with durable filesystem work. Superseded (2026/11/30, @ottojung): "Report measured throughput and latency using reproducible workloads on the same hardware and filesystem when evaluating optimizations; accept performance changes only when they improve measured results without sacrificing durability or authority." Performance is not a goal; do not retain or add obsolete benchmarks as live sources.

$id-8052543016377230
title: Filesystem-aware complexity and resource accounting
date: 2026/11/16
source: @ottojung
kind: requirement
superseded-in-part: 2026/11/30 by $id-20261130-rust-server-perf-supersession (benchmark/performance-target clauses only; filesystem-aware analysis, durability, machine correctness, and userland policy boundaries remain)

Analyze the actual generic WASM kernel using a filesystem-aware resource
model. Count CPU, peak RAM, live/peak disk, file operations, kernel VM work,
concurrency and crash recovery separately. State the assumptions under which
complexity bounds hold. Avoid silently equating filesystem operations with
constant-time access. Superseded (2026/11/30, @ottojung): "distinguish measured
results from targets" and "benchmark requirements"; performance is not a goal
and obsolete benchmarks must not be retained as live sources. These are
engineering analysis requirements, not a mandate for native per-program resource
accounting or execution limits. Runtime metering is outside the kernel
contract; see userland-resource-metering.md. Do not add application object, grant,
notification, or quota semantics to the native kernel in pursuit of an
optimization. Preserve durability and machine correctness.

$id-4160689473985217
title: Operator-extensible kernel syscalls
date: 2026/11/23
source: @ottojung
kind: requirement

The main repository shall provide libskrynia for semantics-preserving
optimizations of the reference implementation. The supplied root may import
arbitrary advertised names from the syscall namespace with arbitrary
integer signatures (i32 and i64 parameters/results). See
ffi-ram-descriptors.md for the current typed ABI requirement. The operational prescription uses a separate HTTP server
configured by SKRYNIA_SYSCALL_URL, discovered through GET
<base>/syscalls_list, and called through POST <base>/<name>. The kernel
must not understand capability-specific argument or result formats.
A custom kernel may eliminate HTTP entirely while preserving the
same syscall names, values and observable effects. There is no
independent class of syscalls or kernel fallback rule; software selects
optional implementations before execution. Resolve
imports once at startup. Evaluated children must not receive direct
custom imports. POST /version shall expose build version, commit and
the supported syscall names and signatures.

$id-20261130-rust-server-perf-supersession
title: Performance/benchmark clauses superseded
date: 2026/11/30
source: @ottojung
kind: correction

Founder correction (2026/11/30): "performance is not what you were supposed to be
testing. that was not a goal."

The performance/throughput/benchmark goals and requirements in earlier records in
this file are superseded as goals. Obsolete benchmarks must not be retained as
live sources; git history preserves old designs. This correction does not remove
or weaken: Rust-only kernel implementation; source quality and structural lint
requirements; unmodified default rustfmt; strict Clippy correctness, suspicious,
performance, and complexity checks (the Clippy `perf` category is static
code-quality lint, not a benchmark or performance goal); not blocking
asynchronous executor workers with durable filesystem work; filesystem
durability and machine semantics; correct handling of invalid root
WASM/invalid operands/host I/O; userland-owned application persistent schemas,
journals, and recovery; transport/filesystem/execution/crash/concurrency
qualification; filesystem-aware resource analysis assumptions and
durability/machine-correctness requirements; no native per-program resource accounting
or execution limits mandate; runtime metering is outside the kernel contract;
and named FFI/syscall equivalence/design requirements, including
semantics-preserving optimizations and same syscall names, values, and
observable effects. No runtime behavior change is implied by this record.
