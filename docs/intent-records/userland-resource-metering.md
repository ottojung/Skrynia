$id-1891053258346578
title: No native resource metering or execution budgets
date: 2026/11/26
source: @ottojung
kind: requirement

The native kernel must not implement resource measurement, metering,
execution budgets or quota policies, including through Wasmtime's
resource-limiting facilities.

Do not design the new kernel ABI around Wasmtime fuel, instruction
budgets, epoch-based deadlines, store resource limits or aggregate
fuel transfer between nested evaluations. Remove existing
Wasmtime-specific metering and execution-limit requirements from the
target design. No downstream execution or metering design is prescribed.
Kernel memory safety, bounds checking, correct error handling, and
ordinary host resource/allocation failures remain distinct from
application resource metering. No guarantee of termination or bounded
resource consumption is implied for unrestricted native eval.

This supersedes previous proposals for kernel-level fuel accounting,
host-work budgets and Wasmtime execution limits. It describes the
desired design, not the current implementation.
