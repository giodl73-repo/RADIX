"""Exact bounded checks for ROOT-89's full-basis unit matrices."""

from itertools import product


def k_of(d):
    assert d % 4 == 1 and d != 1
    return (1 - d) // 4


def multiply(d, z, u):
    k = k_of(d)
    x, y = z
    r, s = u
    return r * x - k * s * y, s * x + (r + s) * y


def norm(d, z):
    x, y = z
    return x * x + x * y + k_of(d) * y * y


def matrix(d, u):
    r, s = u
    return ((r, -k_of(d) * s), (s, r + s))


def apply(a, z):
    return tuple(row[0] * z[0] + row[1] * z[1] for row in a)


def inverse(d, u):
    r, s = u
    n = norm(d, u)
    assert n in (-1, 1)
    return ((n * (r + s), n * k_of(d) * s), (-n * s, n * r))


cases = 0
for d in (-7, -3, 5, 13):
    for u in product(range(-4, 5), repeat=2):
        a = matrix(d, u)
        n = norm(d, u)
        assert a[0][0] * a[1][1] - a[0][1] * a[1][0] == n
        if n not in (-1, 1):
            continue
        inv = inverse(d, u)
        for z in product(range(-5, 6), repeat=2):
            w = multiply(d, z, u)
            assert apply(a, z) == w
            assert norm(d, w) == n * norm(d, z)
            assert apply(inv, w) == z
            cases += 1

# The full basis sees norm-minus-one phi and norm-one phi squared.
assert norm(5, (0, 1)) == -1
assert matrix(5, (0, 1)) == ((0, 1), (1, 1))
assert multiply(5, (0, 1), (0, 1)) == (1, 1)
assert matrix(5, (1, 1)) == ((1, 1), (1, 2))
assert multiply(5, (2, 1), (1, 1)) == (3, 4)
assert norm(5, (2, 1)) == norm(5, (3, 4)) == 5

# ROOT-87's visible unit 9+4 sqrt(5) becomes 5+8 omega.
assert matrix(5, (5, 8)) == ((5, 8), (8, 13))
for a, b in product(range(-5, 6), repeat=2):
    old_x, old_y = 9 * a + 20 * b, 4 * a + 9 * b
    full_z = (a - b, 2 * b)
    assert apply(matrix(5, (5, 8)), full_z) == (old_x - old_y, 2 * old_y)

# The d=-3 unit has finite order six, not an unbounded ladder.
z = (1, 0)
for _ in range(3):
    z = multiply(-3, z, (0, 1))
assert z == (-1, 0)
for _ in range(3):
    z = multiply(-3, z, (0, 1))
assert z == (1, 0)

print(f"ROOT-89 exact full-basis unit-action checks passed: {cases} unit/pair cases")
