# Native dependency patches

Skrynia uses the pinned upstream Rust crates below. These are third-party
sources, not new kernel components. Local patches remove implementation
policy defaults or enable the kernel's generic execution semantics. Keep
the patch surface small; do not turn a vendor directory into first-party
implementation or introduce unrelated changes.

The original crate archive checksums are:

| Package | Version | Registry SHA-256 |
|---|---|---|
| wasmi | 2.0.5 | `406e07c65b4c51dfeea29dda06f71ea75e1ae25b94bace2796c49ccfac6e09fe` |
| wasmi_collections | 2.0.5 | `11dbb1e7017984d2592ffd5f9b2f9bf8ed7b7b23ec156d3642600d69bd5e92c2` |
| wasmi_core | 2.0.5 | `dff91fd40890cd8320b85e33c8fcb0568da7c50faef718d193aa4415c68e4e91` |
| wasmi_ir | 2.0.5 | `98aba37942d3cdf12c2abfa986dd4f7f7c47bec56c6d2e550cff86b5c27e0d5a` |
| wasmparser | 0.228.0 | `4abf1132c1fdf747d56bbc1bb52152400c70f336870f968b85e89ea422198ae3` |
| hyper | 1.12.0 | `2c3e324da4c95177d6291d4c8730197c0d1822f8a9766814a4a44fa5ab797c9c` |
| http | 1.5.0 | `918d3568bebf352712bc2ef3d46a8bcf1a75b373be6539de198e9105cbbf9ce0` |
| url | 2.5.8 | `ff67a8a4397373c3ef660812acab3268222035010ab8680ec4215f38ba3d0eed` |

These are the checksums of the unmodified published archives, not of the
local patched directories. The licenses shipped with the archives are
preserved; for Wasmi and wasmparser the archives omit the repository-level
license files, so the corresponding files are included from their exact
published source revisions:
- wasmi, wasmi_collections, wasmi_core and wasmi_ir: wasmi-labs/wasmi, `b3e24c1ceb635df8248406784ff6970a550b8013`.
- wasmparser: bytecodealliance/wasm-tools, `e66235859a6ec0502bf6f9dcc358953eda4cafcc`.
- Hyper: hyperium/hyper, `7f67699ce32d717081deb7018b4da7d679277ac0`.
- http: hyperium/http; archive VCS metadata reports
  `e559023f67e3fad6ecc3ee91307be178e0f13626` with a dirty flag. The verified
  registry archive, not that Git tree, is the source baseline.
- url: servo/rust-url, `d6ea13c5f8e7e6e627f6390161b3e185bda5e5ce`
  (`path_in_vcs` is `url`).

## Current source deltas

Paths below are relative to each crate's src directory.

- **wasmi:** `engine/code_map/mod.rs`, `engine/translator/func/locals.rs`
  and `limits.rs` use representational bounds. `engine/code_map/mod.rs` and
  `engine/code_map/span.rs` use host-sized `EngineFunc` indices with
  overflow-free power-of-two bucket geometry and fallible bucket allocation;
  `engine/func_types.rs` and `module/{mod,parser}.rs` use host-sized
  deduplicated function-type and engine-function handles distinct from Wasm
  `u32` indices, backed by the host-`usize` arena keys of the patched
  `wasmi_collections` crate below. `linker.rs` stores an import key as its
  two host-sized module and name symbols instead of packing two `u32`
  symbols into one `u64`; the derived lexicographic ordering is unchanged.
  `engine/translator/func/mod.rs` sizes a function frame from the translator's
  maximum stack offset, which already contains the local cells, instead of
  counting the locals twice.
  `linker.rs` and
  `module/instantiate/mod.rs` expose instantiation before start execution.
  `engine/executor/handler/func.rs`, `engine/executor/mod.rs`,
  `engine/mod.rs` and `func/mod.rs` preserve the originating instance for
  directly invoked host functions and expose resumable execution.
  `engine/translator/func/encoder.rs`, `engine/code_map/mod.rs` and
  `engine/executor/handler/{args,exec}.rs` use host-sized signed branch
  displacements and derive encoded branch-table entry sizes from the IR.
  `engine/translator/func/mod.rs` carries the full `u32` linear-memory
  address instead of narrowing it to `u16`. Function stack slots, frame
  spans, branch/call/return spans and compiled-function entries use host
  `usize` cell indices and lengths, and local registration has no smaller
  engine cap. `instance/layout.rs`, `instance/entity.rs`, `module/builder.rs`,
  `store/inner.rs`, `engine/translator/func/mod.rs` and
  `engine/executor/handler/utils.rs` use host-sized aggregate instance-handle
  offsets and IR address operands, while each Wasm module index space stays
  `u32`. Store-local arena handles (`Func`, `ExternRef`, `Global`, `Memory`,
  `Table`, `DataSegment`, `ElementSegment`, `Instance` and the type-erased
  `AnyHandle`) and their `Stored` store identity use host `usize` keys; the
  null reference is a zero raw payload. `StoreId` and `EngineId` counters use
  a checked increment and fail on exhaustion rather than wrapping into an
  existing identity. Reference values travel through executor registers and
  cells at full host width. `engine/translator/func/visit.rs` tests all
  64 register bits for `ref.is_null`; a non-null reference may have zero
  low 32 bits. Integer-only 32-bit copy/select paths exclude references.
  `engine/executor/handler/state.rs` initializes new value-stack cells
  after reserving capacity, satisfying Rust's Vec element validity
  invariant without adding a stack budget or changing the guest ABI.
- **wasmi_collections:** `arena/stable_vec.rs` derives its bucket count
  from `usize::BITS` instead of a fixed 27: buckets double from 32 items
  to a largest bucket of `1 << (usize::BITS - 1)` items, addressing
  `usize::MAX - (32 - 1)` items in total (27 buckets is the derived value
  on a 32-bit host). `locate` uses host-`usize` checked addition instead
  of widening to `u64`, `push` rejects the representational maximum
  before locating and increments the length with checked addition, and
  the bucket-size helper checks the bucket index before shifting.
  Bucket sizes for existing indices, insertion order and stable element
  addresses are unchanged. `string_interner.rs` represents `Sym` as the
  host `usize` instead of `u32`; the narrowing `from_u32`/`into_u32`
  conversions are removed and `from_usize`/`into_usize` round-trip every
  host value. The BTree backend's symbols are string indices and the
  optional hash backend's symbols are buffer byte offsets; both are now
  host-width, and the hash backend's `Symbol::try_from_usize` accepts
  every host index. The crate's explicit narrower arena-key types
  (`u32`, `NonZero<u32>`) are unchanged caller-selected key types with
  fallible `from_usize`; no vendored Wasmi handle uses them, so they do
  not cap the store arenas. Tests exercise synthetic bucket geometry and
  `locate` round-trips at every bucket boundary including the last
  representable index (without allocating the buckets), a checked
  failure one index past it, `Sym` round-trips at `usize::MAX`, and
  interner deduplication/resolution under both backends.
- **wasmi_ir:** `index.rs`, `encode.rs` and `decode/mod.rs` represent every
  instance address (`FuncAddr`, `GlobalAddr`, `MemoryAddr`, `TableAddr`,
  `DataAddr`, `ElemAddr`) as the host `usize` of the aggregate instance-handle
  buffer, and `FuncType` as the host `usize`; `error.rs` drops the
  now-unreachable narrowing error.
  `primitive.rs`, `span.rs`, `encode.rs` and `decode/mod.rs` use
  `isize` branch displacements and explicit encoded entry sizes.
  Stack slots are host `usize` cell indices, and `SlotSpan`,
  `BoundedSlotSpan`, `FixedSlotSpan` and `Local` lengths are `usize`.
  The `slot16` alternate representation is removed.
  `tests.rs` checks full-width index and displacement roundtrips.
- **wasmi_core:** `func_type.rs` uses the independent `u32` parameter and
  result count representation; their heap-buffer length is a host `usize`.
  `table/raw.rs` represents `RawRef` as a host `usize` opaque payload with
  zero reserved for null, and converts it to and from the 64-bit `RawVal`
  without narrowing. This doubles table and element-segment element storage
  on a 64-bit host; it does not change the guest ABI.
- **wasmparser:** `limits.rs` replaces artificial core module limits with
  representational bounds. `readers/core/types.rs` represents `PackedIndex`
  as a full `u32` index plus its two kind bits and `RefType` as a `u64`
  carrying that index and the reference flags, so every core-module type
  index and canonical `CoreTypeId` is representable; `ValType` and the
  validator's `MaybeType` grow accordingly. The expanded import/export
  type-size counter in `validator.rs` and `validator/{core,types}.rs` remains
  component-model-only, not a validity condition for the core-only kernel.
  Shared exports can reference one large type without charging an artificial
  expanded-type budget. Unsupported proposals are not enabled.
- **hyper:** `proto/h1/role.rs` grows header parser storage dynamically and
  inserts into HeaderMap fallibly; it removes the former URI-length check
  and the 64 KiB header-name index check, which no longer match the host
  `usize` indices. `proto/h1/io.rs` removes the default
  read-buffer budget; `proto/h1/decode.rs` removes discretionary trailer
  defaults and the cumulative budget for discarded chunk extensions.
- **http:** `header/map.rs` replaces the selected 32,768-slot ceiling with
  host-sized indexes and checked, fallible allocation. Existing names do
  not need a new distinct slot. Map tests exercise growth and duplicates.
  `header/name.rs` and `uri/path.rs`, `uri/mod.rs` and `uri/scheme.rs` store
  header-name bytes and URI path/query/fragment/scheme indexes in their
  host `usize`/`Bytes` representation instead of a selected 64 KiB or 64-byte
  maximum; malformed URI syntax and invalid header-name characters are
  still rejected.
- **url:** `lib.rs`, `parser.rs`, `path_segments.rs`, `slicing.rs` and
  `quirks.rs` store serialization byte offsets and ranges as the host
  `usize` instead of `u32`; the narrowing `to_u32` conversion is removed.
  IPv4 address parsing (`u32`), ports (`u16`) and the serialized URL syntax
  are unchanged. The public `ParseError::Overflow` variant remains for API
  compatibility but is no longer produced. The feature-gated
  `quirks::InternalComponents` and `serde` internal representation expose
  the same host-sized offsets. `lib.rs` tests host-sized position shifting
  and long encoded path mutation and parsing.

On a dependency change, compare the actual source delta to its pinned
archive, review its implicit defaults against the resource-policy intent,
and run the relevant positive machine-semantic tests as well as
`make test`. Preserve accurate representation and feature constraints
in the [target ABI](target-abi.md); a larger arbitrary constant is not
a solution. Upstream style and layout are retained in third-party sources.

## Executable dependency regression suite

`make vendor-test` runs the patched Wasmi, wasmi_collections, wasmi_core,
wasmi_ir and core wasmparser unit/integration tests, including the
synthetic full-width reference and type-index regressions, the
`wasmi_collections` host-geometry and interner-symbol regressions in both
its default and `hash-collections` configurations, and the patched HTTP
and URL library tests with their HeaderMap and URL unit suites. Hyper parser behavior is
exercised through the kernel HTTP integration tests rather than a separate
Hyper test workspace. `make test` includes this target:
Cargo's normal kernel tests do not execute dependency-private tests. The
independent `vendor/Cargo.lock` pins test-only dependencies without
changing the production lockfile. Use the kernel's portable dispatcher,
memory64, SIMD and core validation configuration; `wat` is only enabled
for testing. Component-only wasmparser tests are gated on that inactive
feature, and the upstream test manifest declares its WAT fixture dependency.
The parser's empty-iterator checks assert emptiness without ambiguous type
inference. None of these test harness changes adds a production policy.
