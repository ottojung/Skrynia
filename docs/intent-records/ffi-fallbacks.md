$id-1891053258346576
title: Optional named FFI accelerators and software fallbacks
date: 2026/11/27
source: @ottojung
kind: requirement

Distinguish fundamental machine capabilities from derived operations.
Derived operations may be exposed as named syscall WASM imports with
host-provided accelerators and portable software implementations.
Not all external capabilities have a meaningful fallback.

Software providing a derived operation may use an available named FFI
implementation or its own reference fallback. The fallback belongs to
the software providing that operation, not to the native kernel. The kernel must
not guarantee that every derived FFI name exists. Ordinary unresolved
WASM imports still fail linking. Select the implementation before
execution; never replay using a fallback after a call has begun or
failed. A module must not contain unresolved optional imports even on
unused paths. Preserve reference observable semantics,
including cursor movement, errors, effects and concurrency guarantees.

Start with copy as the standard derived FFI function. It has exactly
four explicit integer arguments, not a single pointer to a RAM request
structure. The meanings, order and widths of the four arguments and
the return signature remain to be finalized; do not invent them.
A software provider can implement copy using fixed bulk read/write and
private scratch memory (or read1/write1) when an accelerator is unavailable.
Efficient copying between locations of shared RAM, or between a file and RAM,
is a use case; the accelerator is optional and must preserve reference semantics. A custom libskrynia
implementation may accelerate it natively. The HTTP syscall provider
may omit copy entirely; it need not access request-local descriptors or private WASM memory.
The existing shared RAM is accessible to the trusted remote provider. Do not require a native kernel fallback or make remote
machine-context access a prerequisite for this design.

Finalize the signature, result/error codes, partial progress, EOF,
overlapping ranges, same descriptor behavior and concurrency semantics
before implementing copy. A forward byte loop is not necessarily
memmove-equivalent; reading ahead may change cursor behavior on failure.
Resource accounting and budget policy for derived operations are outside
the native kernel contract. See userland-resource-metering.md.
