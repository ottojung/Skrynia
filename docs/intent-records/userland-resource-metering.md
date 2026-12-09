$id-1891053258346578
title: No native resource or security policy
date: 2026/12/09
source: @ottojung
kind: requirement

The kernel provides only the APIs and machine semantics needed for execution.
Resource allocation, accounting, authorization, protection, admission, metering,
termination and all program security guarantees are responsibilities of software
running on the kernel, not of the kernel. Programs may impose their own policies.

Do not impose artificial limits on compilation (source/artifact size, CPU,
wall time, memory, concurrent jobs or queue wait), execution (fuel, stack
or eval depth, epoch, memory, time), request or response size, deadlines,
admission, descriptor counts, paths, randomness, or named FFI (names, counts,
frames, call duration). Do not introduce such limits as configurable defaults,
host-safety guards, practical ceilings, defensive checks or similar renamed
policies. Actual host/hardware and ABI representational limits may apply;
do not add a stricter limit on top of them. Investigate and remove implicit
dependency defaults that impose artificial limits where feasible; document
any irreducible engine or host constraint accurately. Unrestricted execution
does not imply termination, guaranteed allocation, fairness or availability.

Memory safety, WebAssembly validation, exact function types, checked arithmetic,
valid descriptor identification, actual host failures, and the defined machine
semantics remain necessary for correctness. Internal chunks, buffering,
synchronization and scheduling are acceptable only when they do not create
additional rejection, truncation or policy deadlines for otherwise valid
operations. No application policy is implemented by these mechanisms.
The operator supplies the machine's storage roots; the kernel exposes the
defined virtual storage, not host administration. Do not impose protection
policy within that storage or forcibly change host filesystem permissions.

Review new native code and dependencies against this rule; tests must assert
general machine semantics and absence of artificial policy, not memorialize
obsolete limits. Remove conflicting requirements and tests rather than
retaining them as current.
