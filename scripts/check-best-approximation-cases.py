"""Diagnostic checks for ROOT-86's examples (not a substitute for its proof)."""

from decimal import Decimal, getcontext
from math import isqrt


getcontext().prec = 80
CASES = (
    (2, 3, 2, 5),
    (3, 2, 1, 3),
    (5, 9, 4, 17),
)


def check_case(d, p_n, q_n, q_next):
    alpha = Decimal(d).sqrt()
    baseline = abs(q_n * alpha - p_n)
    assert baseline < 1
    checked = 0
    for q in range(1, q_next):
        floor = isqrt(d * q * q)
        # Candidates outside this window have error > 1 > baseline.
        for p in range(floor - 2, floor + 3):
            if (p, q) == (p_n, q_n):
                continue
            assert abs(q * alpha - p) > baseline, (d, p, q)
            checked += 1
    return checked


def main():
    for case in CASES:
        count = check_case(*case)
        print(f"sqrt({case[0]}): {count} candidate pairs checked")

    # 12/5 is closer to sqrt(6) than 5/2 in ordinary distance because
    # sqrt(6) is below their midpoint 49/20.
    assert 6 * 5 * 5 > 12 * 12  # 12/5 < sqrt(6)
    assert 6 * 2 * 2 < 5 * 5    # sqrt(6) < 5/2
    assert 6 * 20 * 20 < 49 * 49
    assert (4 * 5 + 2, 4 * 2 + 1) == (22, 9)  # next convergent
    # But 12/5 has larger second-kind error: 7 sqrt(6) > 17.
    assert 7 * 7 * 6 > 17 * 17
    print("sqrt(6): first-kind counterexample and second-kind boundary checked")


if __name__ == "__main__":
    main()
