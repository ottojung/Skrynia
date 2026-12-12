$id-1891053258346575
title: Sole generic eval primitive with uniform direct ABI
date: 2026/12/11
source: @ottojung
kind: requirement

eval is the only kernel execution primitive. Every evaluated program has the
same fixed kernel ABI and configured native FFI as the root, the same
`skrynia_main(input_fd, output_fd) -> i32` entrypoint, and its own private
linear memory. Its executable bytes reside in the evaluator's exported linear
memory, addressed by a u64 offset and length; snapshot the bytes before
validation and execution. There is no supplied-function callback, selector,
binding array, or implicit cross-memory access. Kernel buffer operations in a
child address only the child's private memory, and no data is copied between
linear memories implicitly.

The per-request descriptor table moves into the child and returns to the
parent in the state the child left it, including on a trap. Reads, writes and
seeks that advance or move a cursor are not undone. Descriptors the child opens
remain open, and descriptors it closes remain closed. Handles still refer to
the same resources unless closed. A child has no automatic privilege reduction.
Eval does not open or close descriptors itself; remaining descriptors are
cleaned up at request end. Input and output descriptors
are passed explicitly. Nested eval is identical at every depth. The kernel
prescribes no import name beyond the fixed ABI and configured FFI namespaces
and no application protocol.

Return zero on child success, a child's negative status unchanged, a negative
invalid status for a positive child status or invalid child module, and a
negative error on trap (see ../v3/target-abi.md for the concrete encoding).
Validate the child exactly like the root before instantiation. Remove
eval_delegate, eval_buffered, fs_delegate_scope and kernel-specific callback
protocols. Resource metering and execution budgets are outside the native
kernel contract.

Sequential evaluations must not permanently accumulate instances in a
long-lived store; each evaluation uses a fresh store. The requirement concerns
observable machine semantics, not a particular engine architecture.
