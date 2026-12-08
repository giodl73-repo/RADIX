import argparse
import math


EXPECTED_ROWS = [
    (2, "[2]", 1, "odd", "live", "(1, 1)"),
    (3, "[1, 2]", 2, "even", "blocked", "none"),
    (5, "[4]", 1, "odd", "live", "(2, 1)"),
    (6, "[2, 4]", 2, "even", "blocked", "none"),
    (7, "[1, 1, 1, 4]", 4, "even", "blocked", "none"),
    (8, "[1, 4]", 2, "even", "blocked", "none"),
    (10, "[6]", 1, "odd", "live", "(3, 1)"),
    (11, "[3, 6]", 2, "even", "blocked", "none"),
    (12, "[2, 6]", 2, "even", "blocked", "none"),
    (13, "[1, 1, 1, 1, 6]", 5, "odd", "live", "(18, 5)"),
    (14, "[1, 2, 1, 6]", 4, "even", "blocked", "none"),
    (15, "[1, 6]", 2, "even", "blocked", "none"),
    (17, "[8]", 1, "odd", "live", "(4, 1)"),
    (18, "[4, 8]", 2, "even", "blocked", "none"),
    (19, "[2, 1, 3, 1, 2, 8]", 6, "even", "blocked", "none"),
    (20, "[2, 8]", 2, "even", "blocked", "none"),
    (21, "[1, 1, 2, 1, 1, 8]", 6, "even", "blocked", "none"),
    (22, "[1, 2, 4, 2, 1, 8]", 6, "even", "blocked", "none"),
    (23, "[1, 3, 1, 8]", 4, "even", "blocked", "none"),
    (24, "[1, 8]", 2, "even", "blocked", "none"),
    (26, "[10]", 1, "odd", "live", "(5, 1)"),
    (27, "[5, 10]", 2, "even", "blocked", "none"),
    (28, "[3, 2, 3, 10]", 4, "even", "blocked", "none"),
    (29, "[2, 1, 1, 2, 10]", 5, "odd", "live", "(70, 13)"),
    (30, "[2, 10]", 2, "even", "blocked", "none"),
]


def sqrt_period(D):
    a0 = math.isqrt(D)
    if a0 * a0 == D:
        return []

    m = 0
    d = 1
    a = a0
    period = []

    while True:
        m = d * a - m
        d = (D - m * m) // d
        a = (a0 + m) // d
        period.append(a)
        if a == 2 * a0:
            return period


def negative_pell_seed(D, period):
    terms = [math.isqrt(D)] + period
    p_prev_prev, p_prev = 0, 1
    q_prev_prev, q_prev = 1, 0

    for term in terms:
        p = term * p_prev + p_prev_prev
        q = term * q_prev + q_prev_prev
        if p * p - D * q * q == -1:
            return p, q
        p_prev_prev, p_prev = p_prev, p
        q_prev_prev, q_prev = q_prev, q

    return None


def build_rows(start=2, stop=30):
    rows = []
    for D in range(start, stop + 1):
        if math.isqrt(D) ** 2 == D:
            continue
        period = sqrt_period(D)
        length = len(period)
        parity = "odd" if length % 2 else "even"
        seed = negative_pell_seed(D, period) if parity == "odd" else None
        status = "live" if seed else "blocked"
        seed_text = f"({seed[0]}, {seed[1]})" if seed else "none"
        rows.append((D, str(period), length, parity, status, seed_text))
    return rows


def print_markdown(rows):
    print("| D | Period block | Length | Parity | Negative Pell status | Seed |")
    print("|---:|---|---:|---|---|---|")
    for D, period, length, parity, status, seed in rows:
        print(f"| `{D}` | `{period}` | `{length}` | {parity} | {status} | `{seed}` |")


def check_rows(rows):
    expected = list(EXPECTED_ROWS)
    if rows != expected:
        print("negative-pell-table check failed")
        print("expected:")
        print_markdown(expected)
        print("actual:")
        print_markdown(rows)
        return 1

    for D, _period, _length, parity, _status, seed in rows:
        if parity == "odd":
            x_text, y_text = seed.strip("()").split(", ")
            x = int(x_text)
            y = int(y_text)
            if x * x - D * y * y != -1:
                print(f"witness check failed for D={D}")
                return 1

    print("negative-pell-table check passed")
    return 0


def main():
    parser = argparse.ArgumentParser(description="Generate ROOT negative Pell table rows.")
    parser.add_argument("--check", action="store_true", help="validate generated rows against ROOT-49")
    args = parser.parse_args()

    rows = build_rows()
    if args.check:
        raise SystemExit(check_rows(rows))

    print_markdown(rows)


if __name__ == "__main__":
    main()
