# Skrynia v3 kernel contract

The kernel executes independently supplied WASM on a single node and provides
generic storage and machine operations. The [machine ABI](v3/target-abi.md)
defines the fixed signatures and scalar conventions; [typed FFI](v3/typed-ffi.md)
defines optional named imports. The [intent records](intent-records) are the
source of architectural requirements. Derivative implementation choices are
not additional owner requirements.

## Root and transport

At startup the kernel loads, validates and compiles the operator-supplied
`SKRYNIA_ROOT_WASM`. No root program is built in. The required entrypoint is
`skrynia_main(input_fd: i32, output_fd: i32) -> i32`; there is no mandatory
linear memory export. Only exact fixed kernel imports in namespace `skrynia_v3_3`
and configured typed named functions in namespace `syscall` are resolved.
Unknown namespaces, unresolved imports and wrong types reject startup.

The only execution endpoint is `POST /` with an opaque binary body.
`POST /version` returns build version, commit, ABI identifier and discovered typed syscall
metadata without invoking the root. Other methods/paths do not dispatch
application operations.

Each request creates a fresh root instance and an independent descriptor
table. The kernel supplies a read-only input stream and write-only output
stream. Input is pulled incrementally through bounded transport buffers; it
is not copied into global RAM or WASM memory. All HTTP request transfer encodings use
the same streaming input descriptor; no whole-body admission preflight.
Output bytes are streamed
incrementally, with bounded backpressure. The root may explicitly close
either descriptor; all request-local descriptors are released when the
invocation finishes.

A root return of zero means success; negative values are errors and a positive
value is invalid. Successful completion returns HTTP 200 with the exact
uninterpreted output bytes. A VM failure before response commitment produces
an error status; a failure after commitment terminates the body stream with
an error, not fabricated EOF. Neither an uncertain effect nor partial output
is retried by the kernel. Application-level failures are userland response
bytes, not kernel routing decisions.

The kernel does not add request size, inactivity, deadline or concurrent-
invocation policy. The ordinary upstream HTTP transport and executor defaults
apply. Backpressure must not fabricate EOF or truncate successful output.
A genuine transport error is not EOF.

## Memory and execution boundary

There are three distinct memory domains:

- Private WASM linear memory, if a module has any, is for that module's
  computations and explicit fixed-ABI buffers. Calls taking a pointer require
  an ordinary exported memory named `memory`.
- Kernel-owned memory holds implementation metadata, compiled modules,
  descriptor tables and transient I/O buffers. Its pointers are not exposed.
- Shared RAM is one process-global volatile byte-addressable object, initially
  empty. Access is explicit via descriptors, including bulk and byte I/O.
  Descriptor offsets remain 64-bit. RAM is not implicitly populated with HTTP bodies
  or module private memory. Its allocation and protection are userland
  protocols, not per-program kernel partitions.

An evaluated module has the same entrypoint, fixed kernel imports and
configured FFI as the root, and its own private memory. It shares the request
descriptor table. On return or trap, the parent gets the table back in the
state the child left it, including cursor changes and any opens or closes.
Eval itself does not open, close or rewind descriptors. The child instance
is destroyed after evaluation. The kernel guarantees neither termination nor
bounded resource consumption. Compilation,
execution and all other resource/security policy belong to software; the
kernel does not add artificial limits or circumvent existing dependency defaults.
See the [intent record](intent-records/userland-resource-metering.md).

## Filesystem and durability

The reference implementation exposes the operator-configured virtual storage
roots. The machine storage boundary is not program authorization; no forced
permission hardening or artificial resource ceilings apply. Filesystem paths are
qualified UTF-8 paths of the form `user/...` or `operator/...`, with no NUL,
absolute path, parent traversal, empty segments or trailing slash. No artificial length ceiling is imposed. `user/.` and `operator/.` name the two root directories. Confinement
uses descriptor-relative traversal and rejects symlink traversal; lexical
validation alone is insufficient.

Both configured roots are private storage. Every file created through the ABI
is private; creating or modifying a file does not publish it. The operator
must not mount either ABI storage tree in a public file server or serve
directly from it. A public directory entry for an ABI file must be created
separately as the explicit effect of a call through configured named FFI.
Authorization and publication effects are defined outside the kernel, which
has no built-in publication operation. See the [private storage intent
record](intent-records/kernel-only.md).

Descriptors are opaque nonnegative i32 handles; stale or closed handles
must not alias a live resource. Each descriptor has its own cursor. Bulk read/write use private linear buffers;
read1/write1 require no buffer. The machine ABI defines relative
seek, supported operations, EOF, shared-RAM resize and CAS. File/directory
mutation and ordinary disk writes are not automatically durable. Rename
uses the host's atomic same-filesystem operation where supported. For
durability, sync the affected file and parent directories, including the
storage root for top-level mutations. Directory iteration does not promise
a snapshot under concurrent mutations. It returns exact host name bytes,
including names that cannot be expressed as UTF-8 path operands.

Root selection must be explicit and consistent across reads, writes,
existence checks, directory iteration, rename and sync. Qualification must
include actual persisted userland writes followed by reads and restart,
not only host-preseeded read fixtures. Selection uses the explicit namespace
for every path operation; read/write mode does not select a different root.
Each rename operand selects its own root. Rename uses the host's atomic
operation; a genuine cross-device failure is not emulated by copying.
Genuine absence is distinct from a bad descriptor or an I/O failure
(see the machine ABI).

The kernel does not implement application authentication, grants, storage
schemas, quotas, accounting, program IDs, subscriptions or Web Push. Such
policies and any HTTP application method handling belong to userland.
