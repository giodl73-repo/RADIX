"""Exact finite diagnostics for ROOT-93's norm-orbit reduction theorem."""

from math import isqrt


EPS = (1, 1)  # phi^2 = 1+phi, norm one
EPS_INV = (2, -1)


def mul(z, w):
    a, b = z
    c, d = w
    return a * c + b * d, a * d + b * c + b * d


def norm(z):
    a, b = z
    return a * a + a * b - b * b


def sign_real(z):
    """Sign of a+b*phi without floating point."""
    a, b = z
    p, q = 2 * a + b, b  # 2(a+b*phi)=p+q*sqrt(5)
    if q == 0:
        return (p > 0) - (p < 0)
    if p == 0:
        return (q > 0) - (q < 0)
    if p > 0 and q > 0:
        return 1
    if p < 0 and q < 0:
        return -1
    cmp = (p * p > 5 * q * q) - (p * p < 5 * q * q)
    return cmp if p > 0 else -cmp


def in_interval(z, m):
    a, b = z
    return sign_real((a - m, b)) >= 0 and sign_real((a - m, b - m)) < 0


def seeds(M):
    """All positive-embedding representatives for nonzero norm M."""
    if M == 0:
        raise ValueError("norm zero has the separate singleton {0}")
    m = abs(M)
    answer = set()
    for b in range(1 - 2 * m, 2 * m):
        disc = 5 * b * b + 4 * M  # (2a+b)^2
        if disc < 0:
            continue
        t = isqrt(disc)
        if t * t != disc:
            continue
        for signed_t in (t, -t):
            if (signed_t - b) % 2:
                continue
            a = (signed_t - b) // 2
            if in_interval((a, b), m):
                assert norm((a, b)) == M
                answer.add((a, b))
    return sorted(answer)


def reduce_solution(z, M):
    """Independent multiply-to-interval diagnostic, not the seed search."""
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
    assert seeds(-1) == [(0, 1)]
    assert seeds(2) == []
    assert seeds(11) == [(4, 5), (5, 7)]
    assert all(norm((a, b)) != 0 or (a, b) == (0, 0)
               for a in range(-70, 71) for b in range(-70, 71))

    checked = 0
    for M in range(-50, 51):
        if M == 0:
            continue
        reps = set(seeds(M))
        for a in range(-70, 71):
            for b in range(-70, 71):
                if norm((a, b)) == M:
                    checked += 1
                    assert reduce_solution((a, b), M) in reps, (M, a, b)
        for z in reps:
            assert in_interval(z, abs(M)) and reduce_solution(z, M) == z
    print(f"ROOT-93: exact finite seed search and {checked} bounded solution reductions passed")
    print(f"norm 11 seeds: {seeds(11)}")


if __name__ == "__main__":
    main()
