"""Exact bounded-coordinate diagnostics for the private ROOT-88 theorem."""

from fractions import Fraction
from itertools import product


def integral(q):
    return q.denominator == 1


def trace_norm(d, a, b):
    return 2 * a, a * a - d * b * b


def in_claimed_ring(d, a, b):
    if d % 4 == 1:
        # a+b*sqrt(d) = m+n*(1+sqrt(d))/2, so n=2b and m=a-b.
        return integral(2 * b) and integral(a - b)
    return integral(a) and integral(b)


coordinates = sorted({Fraction(n, den) for n, den in product(range(-8, 9), range(1, 9))})
tested = 0
for d in (-7, -3, -2, -1, 2, 3, 5, 6, 7, 13):
    for a, b in product(coordinates, repeat=2):
        t, n = trace_norm(d, a, b)
        assert (integral(t) and integral(n)) == in_claimed_ring(d, a, b), (d, a, b)
        tested += 1

for d in (-3, 5, 13):
    omega_a = omega_b = Fraction(1, 2)
    t, n = trace_norm(d, omega_a, omega_b)
    assert integral(t) and integral(n)
    assert not (integral(omega_a) and integral(omega_b))
    assert n == Fraction(1 - d, 4)

print(f"ROOT-88 exact mod-four lattice checks passed: {tested} coordinate cases")
