# Lopes–Oliveira's transport question: an obstruction and a criterion for set-valued bounds

**Authors:** Haobo Ma, Wenlin Zhang

For the question about a similar expression in Lopes and Oliveira, Thermodynamic Formalism for Non-Invariant Probabilities, arXiv:2611.13904v1, Section 8, p. 36, the extension keeping the classical equilibrium as a fixed target fails: their two-point maximal-entropy measure has zero non-invariant pressure deficit and Wasserstein distance 1/6 from the fair Bernoulli equilibrium. The obstruction is the freedom to change the entire future without changing the conditional first-symbol entropy. For constant potentials on every finite full shift, we characterize the zero-deficit measures and prove a transport bound to this set, with constant 1/(2 sqrt(2)), optimal already for the binary alphabet. The same conditional coupling gives a corresponding bound for normalized positive Hölder Jacobians. For an arbitrary Lipschitz potential, we show that a square-root deficit bound to the maximizing set holds exactly when the maximum of its conditional log-partition function has quadratic growth away from the maximizing tails. A Lipschitz example with a flatter maximum excludes any universal extension to unnormalized potentials.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25322335](https://doi.org/10.5281/zenodo.25322335)
- Concept DOI: [https://doi.org/10.5281/zenodo.25322334](https://doi.org/10.5281/zenodo.25322334)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [lopes-oliveira-2026-fixed-classical-target-wasserstein](https://mathesis-omega-research.apps.chrono-ai.fun/papers/lopes-oliveira-2026-fixed-classical-target-wasserstein?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Lopes–Oliveira's transport question: an obstruction and a criterion for set-valued bounds. Mathesis, version 2. https://doi.org/10.5281/zenodo.25322335

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean) | No public receipt |
| Theorem (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean) | No public receipt |
| Theorem (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean) | No public receipt |
| Corollary (s5) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
