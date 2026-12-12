$id-1891053258346566
title: Native v3 kernel must contain no application protocols
date: 2026/11/23
source: @ottojung
kind: requirement

Skrynia's native Rust server is only a generic WebAssembly execution
kernel with a single opaque transport entrypoint, POST /. It receives a
separately operator-supplied root WASM and supplies generic VM, virtual filesystem, RAM, time, randomness and execution
primitives. It enforces no discretionary security or resource policy; see
userland-resource-metering.md. It must not
implement HTTP object CRUD methods, application routes, grants, quotas,
subscriptions, Web Push, storage schemas, registered applications or
application authorization.
Do not retain obsolete API specifications, benchmarks or deployment
configurations as live v3 sources. Git history preserves old designs.

$id-6717997569852993
title: Kernel repository excludes downstream designs and intent records
date: 2026/12/07
source: @ottojung
kind: requirement

The Skrynia repository describes and implements only the generic kernel.
Do not add or retain requirements, intent records or design specifications
for downstream programs, including the externally supplied root (Program 0).
Downstream application, protocol, authentication, SDK, gateway, administration
and service designs belong in their own repositories, never here.
The generic root entrypoint, execution ABI and explicit exclusions from
kernel responsibility are in scope. Git history preserves removed designs.

$id-3424869844641259
title: ABI storage is private
date: 2026/12/12
source: @ottojung
kind: requirement

All files created through the Skrynia ABI are private. The operator must keep
both configured filesystem roots private. A public file server must not mount
either ABI storage tree or serve directly from it. Any public directory entry
for an ABI file must be created separately through an explicit call to
configured named FFI. The native kernel does not implement publication or
assign publicity to a stored file.
