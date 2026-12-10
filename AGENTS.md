# Skrynia Project Rules

## Simplicity Rule

The implementation must fit in a maintainer's head. Prefer small explicit modules, few dependencies, and no speculative machinery. If a feature would require a large framework, implement the narrowest direct version instead.

## Development Rules

- Keep implementation, administration, tests and benchmarks in Rust. Documentation describes only the current system.
- This repository is exclusively the generic v3 kernel. The kernel transports opaque
  binary requests at `POST /`, but it knows no application HTTP CRUD methods,
  grants, keys, subscriptions, authentication, quota schemes, or programs by name.
  The root WASM is provided by the operator and must not be bundled or selected
  by the kernel. Downstream protocols and designs are outside this repository.
- Do not keep superseded native API documents, benchmarks, nginx publisher
  configurations, transition notes or their tests as CURRENT. Git history is
  the archive. `make source-check` rejects known obsolete paths and API claims.
- Every Rust source (including lint/test code) must have at most 50 nonblank, noncomment code lines. Every directory under Rust source/lint/test trees may have at most 10 direct entries, files and directories combined. Local Rust imports must stay within sibling modules. Apply unmodified default `rustfmt`, and enforce the rules mechanically with Ivanka's source linter, `cargo fmt --all -- --check`, and strict Clippy checks.
- Test changes against isolated temporary data. Never modify deployed data as part of development or CI. Use reversible releases and explicit operational review.
- Keep dependencies minimal. Prefer standard-library facilities. Retain upstream
  layout for pinned third-party source under vendor/, keep patches minimal, and
  record their provenance and current scope in docs/v3/dependency-patches.md.
  Do not move first-party code into vendor/.
- Before committing, run the test suite and ensure it passes.

## Kernel Policy Boundary

The founder requirement `docs/intent-records/userland-resource-metering.md`
applies to every native execution path and dependency configuration. Reject
new artificial resource/security policy limits, including when called
host-safety guards or practical ceilings. Actual host/hardware/ABI bounds
and correct machine semantics remain. Review changes for implicit defaults,
not just named constants; no new restriction without an explicit founder
change to the intent. Do not add performance work.

## Testing Requirements

- All tests run with a single command: `make test`
- Tests must complete in under 10 seconds wall-clock time.
- Tests assert stable, general product invariants.
- No situational or issue-memorializing tests.
- Aggressively delete obsolete or redundant tests.

## Git Practice

- Commit frequently with small conceptual changes.
- Write helpful commit messages.
- Never squash conceptually unrelated changes.

## Intent Records

Intent Records under `docs/intent-records/*.md` describe the **current desired properties** of Skrynia. They are not a history of superseded requirements; Git history carries that history. When intent changes, update or remove the live record so it states only current intent.

Every independently referenceable current intent has a stable opaque ID of the form `$id-<16 random decimal digits>`. Generate the digits randomly, give them no mnemonic or sequential meaning, and check existing Intent Records for collisions before use.

Keep the same ID while it denotes the same intent. Group related records into scoped files under `docs/intent-records/`.

Intent Records and all other normative documentation in this repository must
state only kernel requirements. Do not introduce or retain any downstream
program design, including the design of the externally supplied root (Program 0),
application protocols, SDKs, gateways, administration or service policy. Record
such requirements in the relevant downstream repository instead. Generic
execution interfaces and explicit limits on kernel responsibility remain in scope.

If current Intent Records conflict, identify the conflicting IDs and surface the conflict instead of silently choosing one.
