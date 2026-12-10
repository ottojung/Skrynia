$id-1891053258346578
title: Simple generic kernel without added resource or security policy
date: 2026/12/10
source: @ottojung
kind: requirement

The goal is simplicity of the kernel implementation, not unboundedness of
every operation. The kernel provides generic execution APIs and machine
semantics; resource and application security policy belong to software
running on it.

Do not introduce kernel-specific artificial resource limits. Existing
limits and defaults of upstream dependencies, the host and the ABI are
acceptable. Do not add code, override defaults, or patch/fork dependencies
solely to circumvent their existing limits. Prefer ordinary upstream
implementations and default configurations. Keep genuine correctness
fixes, including memory safety, validation, checked arithmetic, descriptor
identity, durability and defined machine semantics.

The kernel exposes operator-selected virtual storage roots, not host
administration. Do not add application authorization or discretionary
permission policy. Tests should exercise the supported machine semantics,
not demand arbitrary unboundedness or defeat existing defaults.
