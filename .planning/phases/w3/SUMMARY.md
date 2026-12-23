# W3 — Julia → Rust rewrite

13 crates under `crates/`: qr-etd-core, qr-web3-chains, qr-template-engine,
qr-repo-tools, qr-vector-store (PR #36); qr-defi, qr-protocol,
qr-command-runtime (PR #37); qr-rainforest-core, qr-warp-revenue,
qr-warp-terminal, qr-supercompute-r, qr-wasm-kernels (PR #38). Guidance and
exploratory Julia preserved as structured data (PR #31:
`data/commands/`, `data/web3/`, `meta/julia-disposition.json`). Stubs are
documented per crate, never faked (FAISS → trait + in-memory index; HTTP →
RpcTransport trait; Python/R bridges as FFI surfaces reporting capability
false). Hard-coded IP literals in terminal-mesh.jl were NOT carried across
(externalised to MeshConfig env vars). 345 tests passing at close-out,
including the ETD worked examples. The review bot's half-applied Result
refactor in qr-warp-revenue was completed in-programme (commit on
w3/crates-top) after it broke compilation.
