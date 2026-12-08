"""Exact finite diagnostics for ROOT-94's visible/full orbit crosswalk."""

from pathlib import Path
from runpy import run_path


prior = run_path(str(Path(__file__).with_name("check-q5-norm-orbits.py")))
mul = prior["mul"]
norm = prior["norm"]
seeds = prior["seeds"]
sign_real = prior["sign_real"]
EPS = prior["EPS"]
EPS_INV = prior["EPS_INV"]
NU = mul(mul(EPS, EPS), EPS)
NU_INV = mul(mul(EPS_INV, EPS_INV), EPS_INV)


def phi_power(n):
    base = (0, 1) if n >= 0 else (-1, 1)
    z = (1, 0)
    for _ in range(abs(n)):
        z = mul(z, base)
    return z


def visible_reps(M):
    if M == 0:
        raise ValueError("zero has the separate fixed orbit")
    answer = set()
    for r in seeds(M):
        z = r
        for _ in range(3):
            if z[1] % 2 == 0:
                answer.add(z)
            z = mul(z, EPS)
    return sorted(answer)


def reduce_visible(z, M):
    m = abs(M)
    if sign_real(z) < 0:
        z = (-z[0], -z[1])
    while sign_real((z[0] - m, z[1])) < 0:
        z = mul(z, NU)
    while sign_real((z[0] - m * NU[0], z[1] - m * NU[1])) >= 0:
        z = mul(z, NU_INV)
    return z


def main():
    assert NU == (5, 8)  # 9+4sqrt(5)
    assert mul(NU, NU_INV) == (1, 0)
    assert norm(NU) == 1
    assert phi_power(3) == (1, 2)  # 2+sqrt(5)
    for n in range(-30, 31):
        assert (phi_power(n)[1] % 2 == 0) == (n % 3 == 0)
        assert (norm(phi_power(n)) == 1) == (n % 2 == 0)
    parity_cycle = [(1, 0), (1, 1), (0, 1)]
    for i, z in enumerate(parity_cycle):
        next_z = mul(z, EPS)
        assert (next_z[0] % 2, next_z[1] % 2) == parity_cycle[(i + 1) % 3]

    assert seeds(4) == [(2, 2)]
    assert visible_reps(1) == [(1, 0)]
    assert visible_reps(4) == [(2, 2), (4, 6), (10, 16)]
    assert len(visible_reps(11)) == 2
    assert visible_reps(2) == []

    checked = 0
    for M in range(-50, 51):
        if M == 0:
            continue
        full = seeds(M)
        visible = set(visible_reps(M))
        if M % 4 == 2:
            assert not full and not visible
        elif M % 2:
            assert len(visible) == len(full)
        else:
            assert M % 4 == 0
            assert len(visible) == 3 * len(full)
        for a in range(-70, 71):
            for b in range(-70, 71):
                if b % 2 == 0 and norm((a, b)) == M:
                    checked += 1
                    assert reduce_visible((a, b), M) in visible, (M, a, b)
        for z in visible:
            assert z[1] % 2 == 0 and norm(z) == M
            assert reduce_visible(z, M) == z
    print(f"ROOT-94: unit/parity cycles, counts and {checked} bounded visible reductions passed")


if __name__ == "__main__":
    main()
