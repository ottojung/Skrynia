.PHONY: test build lint check docker-build source-check vendor-test
test: source-check lint vendor-test
	cargo test --locked --lib --bins --tests --examples

vendor-test:
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmi@2.0.5 --no-default-features --features stable,std,wat,validate,memory64,simd,portable-dispatch --release --lib --test mod
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmi_core@2.0.5 --features simd,memory64 --release --lib
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmi_ir@2.0.5 --features simd,memory64 --release --lib
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmi_collections@2.0.5 --release --lib
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmi_collections@2.0.5 --features hash-collections --release --lib
	cargo test --locked --manifest-path vendor/Cargo.toml -p wasmparser@0.228.0 --no-default-features --features std,validate,features,simd --release --lib
	cargo test --locked --manifest-path vendor/Cargo.toml -p http@1.5.0 --lib --test header_map
	cargo test --locked --manifest-path vendor/Cargo.toml -p url@2.5.8 --lib --test unit

lint:
	cargo fmt --all -- --check
	mkdir -p target
	rustc --test rust-server/source_lints/mod.rs -o target/skrynia-source-lint-tests
	target/skrynia-source-lint-tests
	cargo clippy --locked --all-targets -- -D clippy::correctness -D clippy::suspicious -D clippy::perf -D clippy::complexity

build:
	cargo build --locked --release --package libskrynia

check: test

CONTAINER_ENGINE ?= $(shell command -v podman 2>/dev/null || command -v docker 2>/dev/null)
docker-build:
	$(CONTAINER_ENGINE) build -t skrynia-v3:local .

source-check:
	@if git ls-files | grep -E '\.(js|jsx|mjs|cjs|ts|tsx)$$'; then 	  echo 'Non-Rust implementation source is forbidden'; exit 1; fi
	@if git ls-files | grep -E '^(evidence/|examples/nginx-origins\.conf|rust-server/examples/bench/|docs/(api-spec|operations|cookbook|application-feasibility|complexity|indexed-store-design|intent-location-authority|sparse-grant-workload|verification)\.md|docs/v3/intent-supersession\.md)'; then \
	  echo 'Obsolete native object-store/API sources are forbidden'; exit 1; fi
	@if git grep -n -E '(/grants/|/store/|rootIssuerToken|X-Skrynia-If-SHA256|SKRYNIA_URL)' -- README.md docs rust-server/src rust-server/tests 2>/dev/null; then \
	  echo 'Obsolete native object-store protocol references are forbidden'; exit 1; fi
	@if git grep -n -E 'SKRYNIA_(MAX_REQUEST_BYTES|INPUT_INACTIVITY_SECS|REQUEST_TOTAL_SECS|RESPONSE_TOTAL_SECS|COMPILE_WORKER)|MAX_COMPILE_(MS|CPU_SECS|WALL_MS|QUEUE_MS)|MAX_MODULE_BYTES|MAX_RELATIVE_PATH_BYTES|RLIMIT_(CPU|AS)|\.consume_fuel\(true\)|\.epoch_interruption\(true\)' -- rust-server/src 2>/dev/null; then \
	  echo 'Native resource policy is forbidden; see docs/intent-records/userland-resource-metering.md'; exit 1; fi
