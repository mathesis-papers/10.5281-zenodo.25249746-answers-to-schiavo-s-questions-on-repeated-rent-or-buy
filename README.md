# Answers to Schiavo’s questions on repeated rent-or-buy

**Authors:** Haobo Ma, Wenlin Zhang

We answer Schiavo’s third open question (arXiv:2611.06955v1, §5.B, p. 15) affirmatively: one guarded early reset at the first decrease yields a deterministic rule that is 3-competitive on all finite sessions with nonnegative increments and loses at most 2K on at most two constant runs, for every K > 0. Answers to the other three questions give the sharp loss PK for the threshold rule on P increasing runs, the bound PK for the drop-aware rule on arbitrary runs, and an approximate-run bound without the extra εK. Further corollaries determine the drop-aware rule’s exact price triples and improve the perturbation bound for increasing runs.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25249747](https://doi.org/10.5281/zenodo.25249747)
- Concept DOI: [https://doi.org/10.5281/zenodo.25249746](https://doi.org/10.5281/zenodo.25249746)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [schiavo-2026-two-run-rent-or-buy](https://mathesis-omega-research.apps.chrono-ai.fun/papers/schiavo-2026-two-run-rent-or-buy?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Answers to Schiavo’s questions on repeated rent-or-buy. Mathesis, version 2. https://doi.org/10.5281/zenodo.25249747

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |
| Theorem (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |
| Corollary (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |
| Theorem (s5) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |
| Corollary (s6) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/682d15a0b5d19329f00d30aec6c24017f1a1240c/D5/S3/Combinatorics/OnlineAlgorithms/SchiavoTwoRunRentOrBuy.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
