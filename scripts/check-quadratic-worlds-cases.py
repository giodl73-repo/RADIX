"""Exact, dependency-free checks for the private ROOT-87 proof packet."""

from fractions import Fraction
from itertools import product


def multiply(d, z, w):
    a, b = z
    c, e = w
    return a * c + d * b * e, a * e + b * c


def norm(d, z):
    a, b = z
    return a * a - d * b * b


for d in (-1, 2, 3, 5):
    pairs = list(product(range(-2, 3), repeat=2))
    for z, w in product(pairs, repeat=2):
        assert norm(d, multiply(d, z, w)) == norm(d, z) * norm(d, w)
        assert multiply(d, (z[0], -z[1]), (w[0], -w[1])) == (
            multiply(d, z, w)[0], -multiply(d, z, w)[1]
        )
    for z in pairs:
        if z == (0, 0):
            continue
        n = norm(d, z)
        assert n != 0
        inverse = (Fraction(z[0], n), Fraction(-z[1], n))
        assert multiply(d, z, inverse) == (1, 0)

for d, seed, unit, expected in (
    (2, (1, 1), (3, 2), (7, 5)),
    (3, (1, 1), (2, 1), (5, 3)),
    (5, (2, 1), (9, 4), (38, 17)),
):
    assert norm(d, unit) == 1
    assert multiply(d, seed, unit) == expected
    assert norm(d, expected) == norm(d, seed)
    r, s = unit
    assert r * r - d * s * s == 1
    assert multiply(d, expected, (r, -s)) == seed

assert multiply(-1, (1, 2), (2, 1)) == (0, 5)
w = (Fraction(1, 2), Fraction(1, 2))
assert multiply(5, w, w) == (w[0] + 1, w[1])
assert any(c.denominator != 1 for c in w)

print("ROOT-87 exact field, norm, inverse, ladder, and D=5 order checks passed")
