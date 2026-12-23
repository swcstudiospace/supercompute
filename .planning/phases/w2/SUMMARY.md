# W2 — Meta-framework architecture

Designed the nested-file meta-framework: FRAMEWORK.json root, one LEVEL.json
per level, concept files beneath, `meta/` for cross-cutting components.
Tag registry: 199 tags (`meta/tag-registry.json`). Crate map §6.1 (12 crates
designed; a 13th, qr-wasm-kernels, added in W3 for a file the map missed).
Cosmo plug-in contract §8 (its §8.2 assumption was corrected by W6's survey:
the host serves only from its own priv/skills/). Artefacts: programme
record w2/ (meta-framework-architecture.md, tag-registry.json).
