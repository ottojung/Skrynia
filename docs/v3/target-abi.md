# Skrynia target ABI — normative integration specification

> **Status:** normative ABI for the target kernel implementation.
> Whole-stack acceptance is governed separately by the qualification plan.
>
> **Authority:** current `docs/intent-records/*.md`, revised by owner approval
> 2026-11-27 for private linear-memory buffers and bulk I/O. Items marked
> **[K0-CHOICE]** are explicit integration
> decisions needed to make the target executable; they are not owner decisions
> and are open to owner override. Items marked **[UNRESOLVED]** must not be
> guessed or encoded as owner intent.

## 1. Fixed function inventory (21 functions; ABI 3.3)

All fixed ABI buffer pointers and lengths are `u64`, independent of WASM
linear-memory width. A pointer addresses the calling instance's ordinary
(non-shared) exported linear memory named `memory`. A caller that uses only
scalar functions need not export or define memory. Scalar descriptors,
table indices and byte values are ordinary integers. Descriptor offsets
(including cas1) address the descriptor, not linear memory.

**[K0-CHOICE] ABI versioning.** Fixed imports use namespace `skrynia_v3_3`.
The old namespace is not linked; a module importing old fixed functions
must be rebuilt. POST /version includes `"abi":"skrynia_v3_3"`. The root and
every evaluated program use the same entrypoint, kernel imports and named
syscall namespace. There is no old-ABI compatibility mode.

Buffer-based operations validate the complete requested range before any
descriptor/file/RNG effect: missing or nonordinary exported memory is -3;
u64 addition overflow is -6; a range outside the current memory is -7.
A zero-length buffer must still refer to a valid memory position
(including one-past-end). Buffer lengths must fit a nonnegative i64 count.
No borrowed view survives a host call or reentry into WASM. No implicit
allocation, copying between instances, or memory growth is performed.

    i32 open_ram();
    i32 open_disk(u64 path, u64 len, u32 mode);
    i32 close(i32 fd);
    i64 read(i32 fd, u64 ptr, u64 size);
    i64 write(i32 fd, u64 ptr, u64 size);
    i32 read1(i32 fd);
    i32 write1(i32 fd, u32 byte);
    i64 seek(i32 fd, i64 shift);
    i32 truncate(i32 fd, i64 min, i64 max);
    i32 sync(i32 fd);
    i32 mkdir(u64 path, u64 len, u32 mode);
    i32 exists(u64 path, u64 len);
    i32 is_dir(u64 path, u64 len);
    i32 delete(u64 path, u64 len);
    i32 rename(u64 old, u64 old_len, u64 new, u64 new_len);
    i32 open_directory(u64 path, u64 len);
    i32 next_entry(i32 fd, u64 dst, u64 capacity);
    i32 cas1(i32 fd, u64 offset, u32 expected, u32 desired);
    i64 now();
    i32 secure_random_bits(u64 dst, u64 bits);
    i64 eval(u64 code, u64 code_size, i32 input_fd, i32 output_fd);

Operator-defined named FFI imports in namespace `syscall` are additional
functions with provider-defined integer signatures (section 6).

`secure_random_bits(dst, bits)` uses the full unsigned bit count and validates
the complete destination range before requesting entropy. On success it clears
unused high bits of the final byte. Actual allocation or entropy-source failure
is -5; no artificial scratch allocation ceiling is part of the contract.

## 2. Descriptor bytes, errors, EOF and relative seek

`read1` and `write1` transfer exactly one byte and need no linear memory.
Bytes are `0..255`; a byte operand outside that range is invalid.

`read` and `write` transfer between the descriptor and private linear
memory. A successful call returns the actual number of bytes transferred
(0..size); a partial transfer is valid, and the caller may continue at the
updated cursor. A positive-length read returns 0 at EOF, not -1. An error
before progress returns a negative code; if some progress was made, return
its count. The cursor advances by the returned count, and a read only
changes the corresponding destination prefix. A zero-length call validates
the descriptor's access mode and the buffer and makes no transfer.
Bulk RAM access is only byte-atomic; it is not a transaction or snapshot.
Writes to RAM do not implicitly resize it. At the end of the allocated RAM
a nonempty write with no progress reports a bounds error; a short write
that reaches the end returns its count. A read at or beyond RAM EOF (e.g.
after a concurrent shrink) returns 0. Transport-level errors may have
irreversibly consumed input; they are not successful reads. Ordinary disk write durability still requires sync.

**[K0-CHOICE] Scalar encoding.** Negative results are errors, nonnegative
results are values or success status. Codes: `-1` EOF, `-2` EBADF, `-3` EINVAL
(including byte/operand out of range), `-4` ENOTSUP, `-5` EIO, `-6` ERANGE
(overflow/underflow), `-7` bounds violation, `-8` ENOENT (genuine absence of a
qualified path only; distinct from `-2` EBADF and `-5` EIO). Status-only operations return `0`.
Descriptor identities are not reused within one invocation: the existing
nonnegative i32 handle representation and non-aliasing semantics imply
exhaustion only after all representable identities have been issued, not
a separate count of live resources. A closed or unknown descriptor returns
`-2`; a live descriptor that does not
support the requested operation returns `-4` (after any required buffer or
operand preflight). In particular, directory iteration requires a directory,
and truncation is unsupported on directories and transport streams.
`read1` returns the byte `0..255` on success and `-1` at EOF. `write1` returns
`0` on success. Descriptors are linear byte streams with a per-descriptor
cursor; a successful byte transfer advances it by one; an error leaves it
unchanged (except the documented skip clamp below).

**[K0-CHOICE] Relative seek.** `seek(fd, shift)` returns the new absolute
cursor position (`>= 0`) on success or a negative error. A failed seek on
forward-only input may already have consumed bytes; those cannot be rewound.
Other failed seeks do not move the cursor. `shift = 0` is a no-op that
returns the current position, including after a concurrent shrink.
Nonzero signed seeks on regular file and RAM descriptors stay inside `[0, len]`;
`position + shift` outside that interval is `-6`. Forward-only input streams accept
`shift >= 0` only: a positive shift discards that many input bytes, a short
skip clamps the cursor to end-of-stream (subsequent `read1` is `-1`), and a
negative shift is `-4`. Output-only streams accept only `shift = 0`; a nonzero
shift is `-4` (no implicit zero-fill or partial side effects).

**Bounded truncate.** `truncate(fd, min, max)` atomically clamps the current
length of an ordinary disk file or shared RAM into the inclusive interval and
returns `0` on success. A bound of `-1` is omitted; minimum only grows,
maximum only shrinks, and equal bounds set an exact size. Both omitted, or
the current length already in range, leaves the object unchanged but still
validates the descriptor and write permission. A bound below `-1`, or an
explicit minimum larger than the explicit maximum, is `-3`. Truncation does
not move any descriptor cursor.

Disk truncation is atomic with respect to other truncations (including
open-time truncation) and scalar/bulk disk writes through this kernel
process, on every descriptor referring to the same opened file. Different
names for that file do not bypass this guarantee. Direct filesystem changes
and other processes are outside this guarantee. Disk writes keep their
ordinary behavior and may still extend the file; use `sync` for durability.

## 3. Shared RAM and single-byte CAS

There is exactly one unpartitioned, dynamically resizable shared RAM object.
`truncate` grows by backing and zero-initializing the newly in-range bytes
before reporting success. Later writes and CAS do not allocate RAM pages or
page-table storage. Shrinking discards the tail. A reported backing allocation
failure is `-5` and leaves the previous length and retained bytes unchanged.
The largest representable explicit bound is `i64::MAX`, not a separate
resource quota. The kernel cannot report a failure if the host terminates
the process during resource exhaustion.
Ordinary reads/writes guarantee individual byte atomicity and disjoint
writes do not erase one another; no global RAM mutex is required. Allocation,
protection and synchronization protocols belong to software.

**[K0-CHOICE] CAS.** `cas1(fd, offset, expected, desired)` returns the observed
byte `0..255`, including when the comparison fails; it does not return a
separate status. `expected` and `desired` must be `0..255`, otherwise `-3`.
The operation is sequentially consistent and acts on exactly one byte at any
valid offset without alignment requirements: success is a release operation
that publishes prior ordinary RAM writes to a later acquiring observation;
failed observations also acquire. No CAS buffer and no multi-byte CAS.

**[K10-IMPLEMENTATION-CHOICE] Explicit confined roots.** Every path passed to
`open_disk`, `mkdir`, `exists`, `is_dir`, `delete`, `rename` and
`open_directory` must begin with exactly one namespace token, `user/` or
`operator/`. The token alone selects that root; the kernel strips it and
applies the UTF-8 relative-path grammar (no absolute paths, `..`, `//`,
trailing slash or NUL). Path lengths are not artificially capped; actual host
filesystem and representation limits apply. Unqualified paths and token
escapes are rejected with `-3`; there is no implicit default, overlay or
fallback between the two physically distinct roots. Both rename operands
select their own roots; the host's single atomic rename operation is used.
An actual host cross-device error (EXDEV) returns `-4`, never an emulated
copy. A native filesystem caller may supply an explicit matching root
argument for both operands; it cannot redirect either namespace token. Never
treat `-8` (the only genuine ENOENT code), `-5` EIO or `-2` EBADF as absence of
a path. `open_directory("user/.")` or `open_directory("operator/.")` opens that
namespace root, and `sync` on that descriptor requests directory durability
for top-level creation, deletion and rename, with no relaxation of path
confinement or parent traversal. `open_disk` requires read or write access;
create, exclusive or truncate flags without either access flag return `-3`
without changing disk state. An empty mode returns `-4`. `next_entry` returns
the length of the raw host name bytes, excluding `.` and `..`, or zero at end.
A too-small buffer returns `-7` without consuming the entry. Host names not
valid UTF-8 can be listed but cannot be used as ABI path operands.
This is a recorded implementation choice,
not a separate owner approval.

## 4. Generic direct-ABI eval

`eval` is the only kernel execution primitive. Every evaluated program has
exactly the same interface as the root: it exports
`skrynia_main(input_fd, output_fd) -> i32`, imports only the fixed kernel
functions in namespace `skrynia_v3_3` and configured operator-defined FFI in
namespace `syscall`, and validates exactly like the root before instantiation.
There is no supplied-function callback, selector, binding array, prescribed
import name, or application protocol. Kernel buffer operations in the child
address the child's own private linear memory; no memory is shared or copied
implicitly between evaluator and child.

Code bytes are read from the evaluator's exported linear memory at
`(code, code_size)` and snapshotted before validation and execution. No
borrowed memory view survives instantiation.

**[K0-CHOICE] Eval conventions.** `eval(code, code_size, input_fd, output_fd)`
invokes the child's `skrynia_main(input_fd, output_fd)`. It returns `0` when
the child returns `0`, the child's negative status unchanged when the child
returns a negative status, `-3` when the child returns a positive status or
fails validation (invalid module, entrypoint, imports or FFI signatures), the
section-2 memory error for a code range outside the evaluator's memory or
missing memory, and `-5` on trap or instantiation failure. Validation happens
before instantiation, so an invalid child cannot execute a start section; a
start section that traps during instantiation returns `-5`. Each evaluation
uses a fresh store and private memory. The per-request descriptor table moves
into the child store. On return or trap, the parent receives that same table
as the child left it: cursor changes persist, newly opened descriptors remain
open, and closed descriptors remain closed. `eval` itself does not open,
close or rewind descriptors. Remaining descriptors are cleaned up at request
end. Nested `eval` is identical at every depth. Sequential evaluations
do not accumulate instances in a long-lived store.

Compilation and execution use ordinary upstream engine limits and defaults.
The kernel does not add resource or security policy or circumvent existing
limits. Validation, checked arithmetic, memory safety and defined error
semantics remain required. See the userland-resource-metering intent record.

The implementation uses upstream Wasmtime 27 with memory64 enabled for the
ABI. The default WebAssembly stack guard, validator limits and host stack
remain. Nested evaluation uses native calls; exhaustion of the host stack
can terminate the process, rather than guarantee successful evaluation or
a recoverable Wasm trap. No additional stack machinery or policy is provided.
HTTP uses the upstream Axum/Hyper parser and Tokio executor defaults; outbound
FFI uses reqwest defaults (with redirects, retries and proxy disabled to
preserve call semantics). JSON discovery is subject to its parser's defaults.
These are implementation constraints, not fixed ABI limits.

## 5. Removed inventory

Do not retain `invoke`, `cas_ram_u64`, `eval_delegate`,
`eval_buffered`, `fs_delegate_scope`, `try_mutation_lock` or
`release_mutation_lock` as fixed native ABI functions or implicit imports.
Native registration, program-ID management and application protocols do not
belong in the kernel.

## 6. Named typed FFI and deterministic wire encoding

Imports in namespace `syscall` may have any number of `i32`/`i64` parameters,
including zero and mixed widths, and function-specific integer results
including none or several. Integer bit patterns are opaque to the kernel.
Discovery advertises every function name with its ordered parameter and result
types, including empty lists; imports are resolved during initialization and
mismatched or unresolved imports are rejected before execution. No automatic
replay of a failed call.

**[K0-CHOICE] Discovery shape.** `GET /syscalls_list` returns
`{"functions":[{"name":"...","params":["i32","i64"],"results":["i32"]}]}`.
`POST /version` returns build version, commit, ABI identifier and the same descriptors
under `"syscalls"`.

**[K0-CHOICE] Binary wire format.** See [typed FFI](typed-ffi.md) for
the complete versioned tagged little-endian layout, including the extended
count field for 255 or more values. Native Rust implementations receive
typed integers directly; general remote machine-context access is deferred.

## 7. Derived copy — unresolved by owner

`copy` is the standard derived FFI function with exactly four explicit integer
arguments, not a RAM request-structure pointer. Its meanings, order, widths,
return signature, error codes, partial-progress/EOF behavior, overlapping and
same-descriptor behavior, and concurrency semantics are **[UNRESOLVED]** by
the owner. Copy may optimize transfers between RAM ranges or disk and RAM.
Software providing copy may use a portable buffered read/write fallback
(or byte I/O) or a native accelerator, selected before execution; an HTTP provider
may omit copy. No kernel fallback is required. K0 will not encode a guessed
copy signature into this ABI or present it as owner intent.

## 8. Integration and qualification boundary

Kernel integration covers descriptor/RAM/CAS/filesystem semantics, generic
evaluation and typed FFI/discovery. Review each exact kernel head, run
structural lint, `make test` and CI checks, and record exact commit, tree
and test evidence before proceeding.
Existing old-ABI qualification artifacts are historical and are **not**
acceptance evidence for this target. No production cutover.
