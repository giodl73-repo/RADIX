"""Exact finite diagnostics for ROOT-92; the universal proof is in draft.md."""


def mul(z, w):
    a, b = z
    c, d = w
    return a * c + b * d, a * d + b * c + b * d  # phi^2=phi+1


def norm(z):
    a, b = z
    return a * a + a * b - b * b


def sign_p_plus_q_sqrt5(p, q):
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


def real_sign(z):
    a, b = z
    return sign_p_plus_q_sqrt5(2 * a + b, b)


def main():
    phi = (0, 1)
    inv_phi = (-1, 1)
    assert mul(phi, inv_phi) == (1, 0)
    assert norm(phi) == -1
    assert norm(inv_phi) == -1
    assert norm((3, -1)) == 5
    assert real_sign((-1, 1)) > 0  # phi-1 is positive

    # Exact interval check; no floating-point endpoint decisions.
    interval_units = []
    for a in range(-12, 13):
        for b in range(-12, 13):
            z = (a, b)
            if norm(z) in (-1, 1) and real_sign((a - 1, b)) >= 0 and real_sign((a, b - 1)) < 0:
                interval_units.append(z)
    assert interval_units == [(1, 0)], interval_units

    powers = {(1, 0)}
    z = (1, 0)
    for _ in range(1, 21):
        z = mul(z, phi)
        powers.add(z)
    z = (1, 0)
    for _ in range(1, 21):
        z = mul(z, inv_phi)
        powers.add(z)
    signed_powers = powers | {(-a, -b) for a, b in powers}

    checked = 0
    for a in range(-500, 501):
        for b in range(-500, 501):
            z = (a, b)
            if norm(z) in (-1, 1):
                checked += 1
                assert z in signed_powers, z
    for n in range(-20, 21):
        z = (1, 0)
        base = phi if n >= 0 else inv_phi
        for _ in range(abs(n)):
            z = mul(z, base)
        assert norm(z) == (-1) ** n
        assert norm((-z[0], -z[1])) == norm(z)
    print(f"ROOT-92: exact interval and {checked} bounded units checked; norm parity checked for 41 exponents")


if __name__ == "__main__":
    main()
