$id-1891053258346574
title: Minimal kernel ABI with private buffers
date: 2026/11/27
source: @ottojung
kind: requirement

Fixed kernel function inventory (C-like notation; concrete integration
choices are specified in ../v3/target-abi.md):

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

All buffer pointers and lengths are u64 and refer to the calling instance's
exported linear memory, independent of WASM address width. The fixed inventory
contains 21 functions, plus operator-defined named FFI imports in namespace
syscall. The ABI must be versioned so older incompatible guests cannot link
silently. read/write are bulk descriptor transfers; read1/write1 remain byte
transfers without memory requirements.
seek is relative and signed; input supports nonnegative shifts.
truncate atomically clamps a writable file or RAM to optional inclusive
minimum and maximum bounds (`-1` means omitted), preserving the cursor.
Disk size changes synchronize with other kernel writes and truncations of
the same opened file regardless of path; filesystem mutations outside the
kernel process are not covered.
CAS compares and conditionally replaces exactly one RAM byte. The cas1
signature returns the observed byte directly (0..255), or a negative
error; expected and desired must be in 0..255. No CAS buffer or multi-byte
CAS. CAS is sequentially consistent, with acquire/release synchronization
of ordinary RAM accesses. Opening a selected storage root's "." with
open_directory returns its descriptor and allows sync of top-level
directory changes.
Every evaluated program uses the same entrypoint, fixed kernel imports and
configured FFI as the root, against its own private linear memory, with the
request descriptor table moved into the child and restored on return or trap.
There is no callback, selector or binding array; see the target ABI for the
precise encoding.

Remove native cas_ram_u64, invoke, eval_delegate, eval_buffered,
fs_delegate_scope, try_mutation_lock and release_mutation_lock.
No native registration, program-ID management or application protocols.
Allocation, memory protection and application policy belong to software.

The target ABI specifies error/EOF encoding, relative-seek return semantics,
eval conventions and typed FFI wire encoding. The optional copy signature
and semantics remain owner-unresolved. Remote FFI accesses the same OS-backed shared RAM via offsets; general
remote request-local descriptor and private linear-memory access is deferred. This record
states requirements, not a claim of qualification.
