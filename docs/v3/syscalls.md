# Named syscall imports

The current [typed FFI contract](typed-ffi.md) defines named integer
signatures, discovery, version metadata, wire encoding, validation and failure
semantics. The root and every evaluated program import functions from WASM namespace
`syscall`; evaluated children receive the same configured FFI as the root.

Set `SKRYNIA_SYSCALL_URL` to one HTTP or HTTPS provider base URL per kernel
instance, for example `http://127.0.0.1:8081`. At startup the kernel reads
`GET <base>/syscalls_list`. A program imports a function by name, and the
kernel sends its arguments to `POST <base>/<name>`. The program does not
choose or receive the URL. If the variable is unset, the reference server
provides no named imports.

The kernel uses the blocking HTTP client's default timeout (30 seconds in
reqwest 0.12.28). It adds no timeout configuration of its own and disables
redirects, retries and proxies. A non-success response, malformed result
or transport failure traps the call. A failed call may already have had an
effect; do not replay it.

The [in-process equivalent provider](syscall-optimization.md) eliminates HTTP
while preserving the declared function signatures and observable semantics.
