# State — supercompute-foundations-upgrade

**Status: COMPLETE** (all seven waves landed; see ROADMAP.md).

Final content merge at close-out: 2364a57 (PR #38); this .planning record lands on top via the WZ close-out PR.
Framework: `000_foundations/FRAMEWORK.json` + 21 `levels/*/LEVEL.json` +
148 concept files + `meta/` (cognitiveos.json, etd.json, tag-registry.json,
provenance.json, julia-disposition.json) — 176 framework JSON files, every
tag occurrence registered except quoted source-structure keys inside
module-metadata (W2 §3).
Crates: 13 Rust crates under `crates/`, 345 tests passing at close-out.
ETD: value-side only — ETD = (T_traditional − T_enhanced) × Rate;
`cost_model: null` with requirements C1–C8 (owner decision outstanding).
Cosmo plug-in: 25-skill `quantum-rainforest` bundle verified byte-for-byte
against source and pinned; in-Cosmo landing rides the
cosmo-superlean-deepening programme's W5 under its Realm PASS.

## Open remainders (owner / future programmes)

- R-ETD: define the ETD cost model (C1–C8) — owner decision.
- R-COG: CognitiveOS spec-side vs on-disk name aliases — rename only on an owner ruling.
- R-FABLE: FRAMEWORK.json references a non-existent `engineering/THE_SPIRAL_GARDEN_FABLE.md` — author it or supersede the reference (§8.4 versioning).
- R-BANNER: banner-inside-root count disagreement (13 vs 16) — both counts on record in provenance.json, not harmonised.
- R-CI: the repo's check suite is pervasively broken (ai-review, AI Code Review, analyze, SonarCloud/code-quality family, Suggest Improvements, Ultrathink Muse Review, PR Automation startup_failure on pull_request_target) — fixing the workflows is its own programme.
- R-BOT: the muse review bot pushes `ship:` commits directly onto PR branches (once breaking compilation; fixed in-programme) and its shadow artifact collides on stacked branches.
- R-QR-TAG / R-QR-TELEMETRY / R-W6-LANDING: see the W6 plug-in report in the programme record.
