# W4 — ETD component

ETD (Engineering Time Diverted) modelled strictly from the CognitiveOS
corpus: exactly one definition exists — ETD = (T_traditional − T_enhanced)
× Rate, value-side only. The cost side is undefined in the source, so
`meta/etd.json` carries `cost_model: null` with requirements C1–C8.
21 corpus contradictions carried as labelled reconciliation records
R-01–R-21, none harmonised. Landed by PR #30 (etd.json + tag-registry.json);
implemented in qr-etd-core with the source's worked examples as tests
((40−2.7)×150=5595, (200−1)×150=29850, (100−0.3)×150=14955).
