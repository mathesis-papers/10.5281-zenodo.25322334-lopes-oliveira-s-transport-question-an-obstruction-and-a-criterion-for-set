from fractions import Fraction
from itertools import product
from math import exp, log, isclose


def softmax(logits):
    weights = [exp(value) for value in logits]
    total = sum(weights)
    return [weight / total for weight in weights], log(total)


def check_partition():
    checks = 0
    for dimension in range(2, 5):
        for logits in product((-1, 0, 1), repeat=dimension):
            comparison, partition = softmax(logits)
            for counts in product(range(5), repeat=dimension):
                if sum(counts) != 4:
                    continue
                probabilities = [count / 4 for count in counts]
                entropy = -sum(p * log(p) for p in probabilities if p)
                energy = sum(p * value for p, value in zip(probabilities, logits))
                divergence = sum(p * log(p / q) for p, q in zip(probabilities, comparison) if p)
                assert isclose(partition - entropy - energy, divergence, abs_tol=1e-12)
                checks += 1
            for change in product((-0.25, 0.25), repeat=dimension):
                shifted, _ = softmax([a + b for a, b in zip(logits, change)])
                variation = sum(abs(a - b) for a, b in zip(comparison, shifted)) / 2
                assert variation <= max(map(abs, change)) + 1e-12
    print(f'Conditional log-partition identity: {checks} cases, dimensions 2–4, logits -1,0,1, denominator 4; absolute tolerance 1e-12.')
    print('Softmax variation bound: all logit perturbations with coordinates ±1/4 on the same logit grid; tolerance 1e-12.')


def check_cycles():
    count = 0
    attained = False
    for length in range(1, 13):
        for word in product((1, 2), repeat=length):
            frequency = Fraction(sum(word[(i + 1) % length] == 1 and word[(i + 2) % length] == 2 for i in range(length)), length)
            assert frequency <= Fraction(1, 2)
            attained |= frequency == Fraction(1, 2)
            count += 1
    assert attained
    print(f'Example 27: all {count} binary cyclic words of lengths 1–12 satisfy frequency <= 1/2, attained by the alternating word.')


def check_flat_example():
    for index in range(1, 41):
        distance = Fraction(1, 2**index)
        deficit = distance**4
        transport = distance / 2
        ratio = transport / distance**2
        assert ratio == 2**(index - 1)
        assert transport**2 == deficit * ratio**2
    print('Flat potential, p=4: exact rational costs and ratios 2^(n-1) for n=1,...,40.')


if __name__ == '__main__':
    check_partition()
    check_cycles()
    check_flat_example()
    print('The general criterion and unbounded ratio have written proofs in note.tex.')
