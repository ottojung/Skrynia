$id-6212596314252106
title: Generic Rust execution kernel
date: 2026/11/12
source: @ottojung
kind: requirement

Skrynia's generic HTTP transport and WASM execution kernel shall be implemented exclusively in Rust. Preserve filesystem durability and defined machine semantics. Report invalid WASM, invalid API operands and actual host I/O failures correctly. Do not enforce discretionary security or resource policies; see userland-resource-metering.md. Application-level persistent schemas, journals and recovery belong to userland programs, not the native kernel. The kernel must pass transport, filesystem, execution, crash and concurrency qualification.

$id-0381283944881954
title: Rust source quality
date: 2026/11/12
source: @ottojung
kind: requirement

Adopt the Ivanka structural linter: at most 50 nonblank, noncomment Rust code lines per source file; at most 10 direct entries per directory in Rust source/lint/test trees; sibling-only local imports. Use unmodified default rustfmt and enforce these requirements with CI, tests, and strict Clippy correctness, suspicious, performance, and complexity checks. The Clippy `perf` category is retained as static code-quality lint, not as a benchmark or performance goal. The server must avoid blocking asynchronous executor workers with durable filesystem work. Performance is not a goal; do not retain or add
benchmarks as live sources. See the current performance non-goal below.

$id-8052543016377230
title: Filesystem-aware complexity and resource accounting
date: 2026/11/16
source: @ottojung
kind: requirement

Analyze the generic kernel using a filesystem-aware resource model.
Distinguish CPU, peak RAM, live/peak disk, file operations, kernel VM work,
concurrency and crash recovery. State the host, filesystem and
representation assumptions under which complexity bounds hold. Do not
equate filesystem operations with constant-time access. This is an
analysis requirement, not a mandate to measure throughput, profile,
optimize or perform native per-program accounting. Runtime metering is
outside the kernel contract; see userland-resource-metering.md. Preserve
durability and machine correctness.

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
title: Performance is not a kernel goal
date: 2026/11/30
source: @ottojung
kind: correction

Do not treat performance, throughput, latency or benchmarking as project
goals. Do not add benchmarks, profiling or optimization work unless the
owner explicitly changes this intent. Keep ordinary correctness,
durability, source-quality and asynchronous-executor requirements.
Semantics-preserving alternative FFI implementations remain part of the
defined generic API, not a performance target.
