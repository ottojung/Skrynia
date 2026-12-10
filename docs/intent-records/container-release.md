$id-6521611260366427
title: Container packaging and validated image publication
date: 2026/11/12
source: @ottojung
kind: requirement

The reference container uses an ordinary unprivileged host account, with a
writable persistent data directory and support for a read-only root
filesystem. The kernel requires separately supplied root WASM, exposes its operator-configured virtual
filesystem and runs without a default userland protocol. Registry
publication runs only after the Rust test, structural lint, correctness checks and
the built image's container smoke test succeed.
Published images include a source-commit-specific tag.
