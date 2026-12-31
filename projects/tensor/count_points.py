"""Count points on y^2 = x^3 - x over small odd prime fields."""

import argparse
from collections import Counter
from math import isqrt


def odd_prime(value: str) -> int:
    prime = int(value)
    if prime < 3 or prime % 2 == 0:
        raise argparse.ArgumentTypeError("expected an odd prime")
    if any(prime % divisor == 0 for divisor in range(3, isqrt(prime) + 1, 2)):
        raise argparse.ArgumentTypeError("expected an odd prime")
    return prime


def count_points(prime: int) -> int:
    square_counts = Counter(y * y % prime for y in range(prime))
    affine_points = sum(square_counts[(x**3 - x) % prime] for x in range(prime))
    return affine_points + 1


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("primes", nargs="+", type=odd_prime)
    for prime in parser.parse_args().primes:
        points = count_points(prime)
        print(f"p={prime}: points={points}, a_p={prime + 1 - points}")


if __name__ == "__main__":
    main()
