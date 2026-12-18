# Lopes–Oliveira entropy and transport bounds

The note proves the binary fixed-classical-target obstruction, computes its
exact distance from the fair Bernoulli law, characterizes the maximizing
set for constant potentials, and gives a sharp set-valued transport bound.
Corollary 3 gives the corresponding estimate for normalized positive Hölder
Jacobians. The constructions and nonuniqueness in the posing paper receive
explicit attribution; the estimates follow from conditional maximal
coupling and Pinsker's inequality. Theorem 4 characterizes when the
square-root distance-to-maximizers estimate holds for Lipschitz potentials.
Corollary 5 gives a Lipschitz potential with a unique maximizer for which
that estimate fails. The conditional log-partition formula also gives
the exact maximizing sets in Lopes–Oliveira's Examples 27 and 28.

The authors are Haobo Ma (ChronoAI Pte Ltd, Singapore) and Wenlin Zhang
(National University of Singapore; ChronoAI Pte Ltd, Singapore), in that
order. The text and original checker are licensed under Creative Commons
Attribution 4.0 International, https://creativecommons.org/licenses/by/4.0/.

## Build the PDF

Use Tectonic 0.17.0:

```sh
tectonic --untrusted note.tex
```

Alternatively, use a standard LaTeX distribution with Latin Modern and the
packages listed in `note.tex`:

```sh
pdflatex -no-shell-escape note.tex
pdflatex -no-shell-escape note.tex
```

The bibliography is included in `note.tex`; no external data or figures are
required. The PDF uses A4 pages with 11pt text and one-inch margins.
`metadata.json` supplies the title, authors, licence and mathematical scope.

## Finite controls

The checker uses Rust's standard library, with no external crates:

```sh
rustc --edition=2021 -O check.rs -o check
./check > check-output.txt
```

The exact expected SHA-256 of `check-output.txt` is
`6b6efcc533ae3df4e2c658015c2beb388d3f8b089b648d64a65e91621765f597`.
The output states the finite domains and numerical tolerances. It covers
all 16 binary pairs of length-two prefixes; exact first-mismatch cylinder
costs for lengths 2 through 20; 25,701 conditional-coupling/Pinsker controls
on probability vectors with denominator 12 and alphabet sizes 2 through 6;
and the binary sharpness family at epsilon = 2^(-m), m = 2 through 16.
Cylinder costs use exact integer arithmetic. Logarithms use `f64`, with
the explicit additive tolerance shown in the output. The infinite-law
statements, equality cases and limiting passage are proved in the note.

The extension checker uses Python 3 and its standard library:

```sh
python3 check_extension.py
```

It verifies the log-partition identity on 3,285 finite cases, the
softmax variation bound on a grid of logit perturbations, the cyclic
word frequencies relevant to Example 27, and the exact rational costs
for the flat potential with exponent 4. The output is deterministic
and has SHA-256
`6134832ebb81ea6f8382413bb62617031b15d711c40bbba85023863afe45362d`.

## Lean statement coverage

The pinned
[fixed-target source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraWassersteinRefutation.lean)
contains `result`, negating the universal fixed-classical-target estimate,
and `binary_classical_equilibrium`, identifying the unique classical
equilibrium at the constant binary potential.
The pinned
[full-future source](https://github.com/the-omega-institute/trureturing/blob/0ad94071772b2f32b432905d088bfce029d8d29e/D5/S3/Entropy/LopesOliveiraFullTail.lean)
contains `full_tail_transport_obstruction`, proving zero deficit and a
distance of at least 1/8 from every invariant law in the source metric.
The exact distance 1/6, all-alphabet classification, sharp set-valued bound
and normalized-Jacobian extension have written proofs in the note, as
do the general Lipschitz-potential criterion, the flat-potential
counterexample, and the additional statements about Examples 27 and 28.
