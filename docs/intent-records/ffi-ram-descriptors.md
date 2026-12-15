$id-1891053258346573
title: Named FFI imports with machine-context access
date: 2026/12/15
source: @ottojung
kind: requirement

Preserve named WASM function imports in module namespace syscall.
Generalize FFI to arbitrary integer-argument signatures: any number of
i32 and i64 parameters, including zero and mixed widths. Do not impose
a universal (i32) -> i32 signature or a fixed argument count. Support
function-specific integer results, including no result and multiple
integer results; the current ABI defines the integer types.
No generic ffi(name, argument) dispatcher. Integer bit patterns are opaque
to the kernel; providers may interpret them as shared RAM addresses, file
descriptor references, scalar values or other handles.

The reference skrynia-server discovers available named functions via
GET /syscalls_list and executes them via POST /<name>. Discovery must
advertise every available function's name and ordered parameter and result
types, including empty lists. POST /version must expose the available
signatures as well as build metadata, for deployment tooling. Generalize the
HTTP argument/result encoding to match each function's WASM signature.
Use the deterministic, typed integer wire representation specified in
../v3/typed-ffi.md and ../v3/target-abi.md, including discovery JSON shape,
binary encoding and signature-mismatch handling.
Reject unresolved or mismatched imports before execution.
libskrynia executes corresponding custom Rust implementations directly
with equivalent semantics. Do not require an argument-buffer convention
or force multiple scalar arguments into a RAM request structure.

The generic reference kernel and its separate trusted HTTP FFI provider
share the existing OS-backed RAM object opened by open_ram. The provider
can interpret scalar arguments as offsets and lengths in that RAM and
exchange data without private WASM linear-memory access, per-call backing
objects, persistent request mailbox files, or a new FFI wire format.
The provider participates in the same resize and byte-atomic access
contract as the kernel. General remote request-local descriptor or
private linear-memory access is not required. A descriptor number alone
does not identify request-local state. A provider may omit functions it
cannot implement, including copy.

Native Rust implementations may use the calling machine context where
appropriate, with equivalent semantics; an application-specific kernel
executable must not be necessary for shared-RAM buffer exchange.

Resolve imports during initialization. See ffi-fallbacks.md for optional
accelerators and fallback behavior. No automatic replay of failed calls.

This record states architectural intent, not existing implementation.
