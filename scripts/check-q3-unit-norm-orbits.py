"""Exact finite diagnostics for ROOT-95; proofs are in its draft.md."""

from math import isqrt


EPS = (2, 1)
EPS_INV = (2, -1)


def mul(z, w):
    a, b = z
    c, d = w
    return a * c + 3 * b * d, a * d + b * c


def norm(z):
    a, b = z
    return a * a - 3 * b * b


def sign_real(z):
    """Exact sign of a+b sqrt(3)."""
    p, q = z
    if q == 0:
        return (p > 0) - (p < 0)
    if p == 0:
        return (q > 0) - (q < 0)
    if p > 0 and q > 0:
        return 1
    if p < 0 and q < 0:
        return -1
    cmp = (p * p > 3 * q * q) - (p * p < 3 * q * q)
    return cmp if p > 0 else -cmp


def in_interval(z, m):
    return sign_real((z[0] - m, z[1])) >= 0 and sign_real(
        (z[0] - m * EPS[0], z[1] - m * EPS[1])
    ) < 0


def seeds(M):
    if M == 0:
        raise ValueError("norm zero has the separate singleton {0}")
    m = abs(M)
    answer = set()
    for b in range(1 - 2 * m, 2 * m):
        disc = 3 * b * b + M
        if disc < 0:
            continue
        t = isqrt(disc)
        if t * t != disc:
            continue
        for a in (t, -t):
            if in_interval((a, b), m):
                assert norm((a, b)) == M
                answer.add((a, b))
    return sorted(answer)


def reduce_solution(z, M):
    if sign_real(z) < 0:
        z = (-z[0], -z[1])
    m = abs(M)
    while sign_real((z[0] - m, z[1])) < 0:
        z = mul(z, EPS)
    while not in_interval(z, m):
        z = mul(z, EPS_INV)
    return z


def main():
    assert mul(EPS, EPS_INV) == (1, 0)
    assert norm(EPS) == norm(EPS_INV) == 1
    assert seeds(1) == [(1, 0)]
    assert seeds(-1) == []
    assert seeds(2) == []
    assert seeds(13) == [(11, 6), (16, 9)]
    assert all(norm((a, b)) != -1 for a in range(-500, 501) for b in range(-500, 501))
    assert all(norm((a, b)) != 0 or (a, b) == (0, 0)
               for a in range(-70, 71) for b in range(-70, 71))

    powers = {(1, 0)}
    z = (1, 0)
    for _ in range(12):
        z = mul(z, EPS)
        powers.add(z)
    z = (1, 0)
    for _ in range(12):
        z = mul(z, EPS_INV)
        powers.add(z)
    signed = powers | {(-a, -b) for a, b in powers}
    units_checked = 0
    for a in range(-500, 501):
        for b in range(-500, 501):
            if norm((a, b)) == 1:
                units_checked += 1
                assert (a, b) in signed

    solutions_checked = 0
    for M in range(-50, 51):
        if M == 0:
            continue
        reps = set(seeds(M))
        for a in range(-70, 71):
            for b in range(-70, 71):
                if norm((a, b)) == M:
                    solutions_checked += 1
                    assert reduce_solution((a, b), M) in reps, (M, a, b)
        for z in reps:
            assert reduce_solution(z, M) == z
    print(f"ROOT-95: {units_checked} bounded units and {solutions_checked} norm solutions checked")
    print(f"norm 13 seeds: {seeds(13)}")


if __name__ == "__main__":
    main()
