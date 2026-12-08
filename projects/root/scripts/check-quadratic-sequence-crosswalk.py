"""Exact interface checks for the private ROOT-87/88/89 reader map."""

from itertools import product


def full_norm(d, x, y):
    k = (1 - d) // 4
    return x * x + x * y + k * y * y


def visible_to_full(a, b):
    return a - b, 2 * b


def visible_action(d, a, b, x, y):
    return a * x + d * b * y, b * x + a * y


def full_action(d, a, b, x, y):
    # a+b*sqrt(d)=(a-b)+2b*omega.
    r, s = visible_to_full(a, b)
    k = (1 - d) // 4
    return r * x - k * s * y, s * x + (r + s) * y


checks = 0
for d in (-7, -3, 5, 13, 17):
    assert d % 4 == 1
    for a, b, x, y in product(range(-4, 5), repeat=4):
        fx, fy = visible_to_full(x, y)
        assert fy % 2 == 0
        assert full_norm(d, fx, fy) == x * x - d * y * y
        vx, vy = visible_action(d, a, b, x, y)
        assert full_action(d, a, b, fx, fy) == visible_to_full(vx, vy)
        checks += 1

assert visible_to_full(9, 4) == (5, 8)
assert full_norm(5, 5, 8) == 1
assert visible_to_full(2, 1) == (1, 2)
assert full_norm(5, 1, 2) == -1
assert full_norm(5, 0, 1) == -1  # phi lies outside the even-y sublattice.
assert full_norm(-3, 0, 1) == 1

print(f"ROOT-87/88/89 basis and norm crosswalk passed: {checks} exact cases")
