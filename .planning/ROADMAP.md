# Roadmap — supercompute-foundations-upgrade

Programme: upgrade the Quantum Rainforest foundations in `000_foundations`
(21 levels) to a structured, machine-readable meta-framework, rewrite the
repo's Julia tooling into Rust crates, model ETD (Engineering Time Diverted)
from the CognitiveOS corpus, and package the result for Cosmo's Brain.

Core run: run-20261223T205932Z-329dfc86. Owner approvals: 2026-12-24 08:08
AEDT (process the repo; W3/W5 write, build, raise PRs) and 08:10 AEDT
(authorise git operations, builds and tests inside ~/workspace/supercompute).

| Wave | Scope | Status |
| --- | --- | --- |
| W1 | Full review & census — 21 levels, 111 Julia files classified | Done — PRs n/a (census in programme record) |
| W2 | Meta-framework architecture — nested SKILL.json-style structure, 199-tag registry | Done |
| W3 | Julia → Rust rewrite — 13 crates under `crates/` (343→345 tests) + Julia disposition data | Done — PRs #31, #36, #37, #38 |
| W4 | ETD component — value-side model landed as `000_foundations/meta/etd.json`; cost side `null` (C1–C8) | Done — PR #30 |
| W5 | Foundations upgrade built — all 21 levels as LEVEL.json + concepts, framework root, provenance | Done — PRs #32, #33, #34, #35, #39 |
| W6 | Cosmo plug-in — 25-skill bundle packaged + verified; landing via cosmo-superlean-deepening W5 | Done (packaging) — bundle pinned to main 64aa48b |
| WZ | Close-out — Plane verified, .planning completed, remainders register | Done — this record |

All merges under the repo's broken-CI precedent (owner's PRs #25/#26 merged
with the same failing families); no 5/5 claimed anywhere. Remainders are in
the programme record (WZ remainders register) and summarised in STATE.md.
