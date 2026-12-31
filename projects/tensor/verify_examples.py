"""Reproduce numerical examples from all four volumes with the standard library.

Each check names a lesson, computes a witness independently and looks for a
corresponding result on the page. These are examples, not proofs of the cited
theorems or certification of the preprints.
"""

import cmath
import math
from collections import Counter
from fractions import Fraction as Q
from html.parser import HTMLParser
from itertools import permutations, product

from check_lessons import Curriculum, ROOT


def dot(v, w):
    return sum(a * b for a, b in zip(v, w, strict=True))


def mv(a, v):
    return [dot(row, v) for row in a]


def mm(a, b):
    columns = list(zip(*b, strict=True))
    return [[dot(row, col) for col in columns] for row in a]


def multiply(a, b, order=None):
    """Multiply coefficient lists in ascending order, optionally modulo t**order."""
    terms = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            terms[i+j] += x*y
    return terms[:order]


def evaluate(poly, x):
    return sum(c*x**k for k, c in enumerate(poly))


def order_at(poly, x):
    """Multiplicity of the root x of a nonzero polynomial in characteristic zero."""
    order = 0
    while poly and evaluate(poly, x) == 0:
        poly = [k*c for k, c in enumerate(poly) if k]
        order += 1
    return order


def det(a):
    (w, x), (y, z) = a
    return w * z - x * y


def trace(a):
    return sum(row[i] for i, row in enumerate(a))


def columns(p, multiplier=1):
    return [sum((y*y - multiplier*(x**3 - x)) % p == 0 for y in range(p))
            for x in range(p)]


def ap(p):
    return p - sum(columns(p))  # subtract the point at infinity on both sides


def counts(p, k):
    a = ap(p)
    s = [2, a]
    for _ in range(2, k+1):
        s.append(a*s[-1] - p*s[-2])
    return p**k + 1 - s[k]


def series(p, n):
    c = [1, ap(p)]
    for _ in range(2, n+1):
        c.append(c[1]*c[-1] - p*c[-2])
    return c[:n+1]


def eta_coefficients(limit):
    # q times product of (1-q^(4m))² and (1-q^(8m))². Descend so each
    # subtraction uses the previous coefficient list for this factor.
    coeff = [0, 1] + [0] * (limit-1)
    for step in (4, 8):
        for j in range(step, limit+1, step):
            for _ in range(2):
                for i in range(limit, j-1, -1):
                    coeff[i] -= coeff[i-j]
    return coeff


def flatten(terms, slot):
    rows = [[0] * 4 for _ in range(2)]
    for key, value in terms.items():
        rows[int(key[slot])][int(key[:slot] + key[slot+1:], 2)] = value
    return rows


def rank2(rows):
    a, b = rows
    if any(x*v != y*u for (x, y), (u, v) in permutations(zip(a, b), 2)):
        return 2
    return int(any(a) or any(b))


def roots(f, modulus):
    return [x for x in range(modulus) if not f(x) % modulus]


def foundations(check):
    """Check one small computation or counterexample per introductory page."""
    check(1, math.prod(p**k for p, k in zip((2, 3, 5), (1, 2, 1))) == 90, "90 = 2¹·3²·5¹")
    check(2, math.gcd(42, 18) == math.gcd(24, 18) == math.gcd(6, 18) == 6, "best length is 6")
    check(3, [2**k % 5 for k in range(1, 5)] == [2, 4, 3, 1] and 2**19 % 5 == 3,
          "Four circuits use sixteen arrows")
    check(4, roots(lambda x: 2*x-4, 6) == [2, 5] and not roots(lambda x: 2*x-3, 6),
          "x=2 and x=5")
    check(5, [a*b for a, b in zip((2, 8, 14), (3, 9, 15))] == [6, 72, 210]
          and all(i % 6 == 0 for i in (6, 72, 210)), "6, 72 and 210")
    check(6, [x for x in (0, 1, 2) if x == x**2 == x**3] == [0, 1], "2, 4 and 8 disagree")
    check(7, [1+sum((j+k) % 4 == j for j in range(4)) for k in (1, 2, 4)] == [1, 1, 5],
          "1, 1 and 5")
    a = [[2, 1], [0, 1]]

    def fee(x, y):
        u, v = mv(a, [x, y])
        return [u+1, v]

    check(8, mv(a, [3, 4]) == [10, 4] and fee(1, 1) == [4, 1]
          and [sum(pair) for pair in zip(fee(1, 0), fee(0, 1))] == [5, 1], "(5,1)")
    ident, shear = [[1, 0], [0, 1]], [[1, 1], [0, 1]]
    check(9, (trace(ident), det(ident)) == (trace(shear), det(shear)) == (2, 1)
          and mv(shear, [0, 1]) == [1, 1], "X²−2X+1")
    check(10, [(2*a % 2, a*a % 2) for a in (2, 3)] == [(0, 0), (0, 1)],
          "determinants are 0 and 1")

    check(11, [(3**(i+1)-3**i) for i in range(3)] == [2, 6, 18], "2, 6, and 18")
    check(12, Q(1, 100) == Q("0.01") and all(
        math.isclose(abs(n**(-7j)), 1) for n in range(1, 101)), "1/N = 0.01")

    def allowed(n):
        for p in (2, 3, 5, 7):
            while n % p == 0:
                n //= p
        return n == 1

    def base(n):
        for p in (2, 3, 5, 7, 11):
            if n % p == 0:
                while n % p == 0:
                    n //= p
                return p if n == 1 else None

    check(13, [allowed(i) for i in (81, 91, 121)] == [True, False, False], "81 = 3⁴ is present")
    check(14, [base(i) for i in (16, 18, 25)] == [2, None, 5], "there is no jump")
    check(15, [sum((-1)**k for k in range(j)) for j in range(1, 5)] == [1, 0, 1, 0]
          and Q(1, 1-(-1)) == Q(1, 2), "rational formula gives 1/2")
    z = .5+7j
    check(16, 1-z == .5-7j and 1-z.conjugate() == z, "1−s=½−7i")
    z = .25+7j
    orbit = {z, 1-z, z.conjugate(), 1-z.conjugate()}
    check(17, len(orbit) == 4 and all(x.real != .5 and 1-x in orbit for x in orbit),
          "Symmetry holds for that quartet")
    check(18, math.isclose(math.exp(math.log(2)), 2)
          and math.isclose(math.sqrt(18)/math.sqrt(9), math.sqrt(2)), "height grows by √2")
    check(19, [x for x in range(2, 11) if base(x)] == [2, 3, 4, 5, 7, 8, 9],
          "2, 3, 4, 5, 7, 8, and 9")
    check(20, allowed(12) and not allowed(11)
          and [n for n in range(8, 13) if base(n)] == [8, 9, 11], "jumps at 8, 9, and 11")

    check(21, all((y*y+x*y)-(x**4+x**3) == (y-x*x)*(y+x*x+x)
                  for x, y in product(range(-4, 5), repeat=2)), "(y−x²)(y+x²+x)")
    check(22, (2**3-2) % 5 == 1 and 2*(2**3-2) % 5 == 2, "also reduces to 2")
    check(23, (1j)**2 == (-1j)**2 == -1 and all(x*x >= 0 for x in range(-6, 7)),
          "Over ℂ the roots are i and −i")
    check(24, [roots(lambda x: x*x-24, p) for p in (5, 7)] == [[2, 3], []], "2 and 3")
    # For X = 4Z at infinity (Z = 0), remove the all-zero triple and normalize Y.
    check(25, {(Q(x, y), Q(y, y), 0) for x, y in product(range(-3, 4), repeat=2)
               if x == 0 and y} == {(0, 1, 0)}, "hence [0:1:0]")
    check(26, [(x, y) for x, y in product(range(3), repeat=2)
               if not (y*y-x**3-1) % 3 and not (3*x*x) % 3 and not 2*y % 3] == [(2, 0)],
          "Δ=−432")
    check(27, all(y**4+x*y == (x**3-x)**2+x*y for x, y in product(range(-3, 4), repeat=2)
                  if y*y == x**3-x) and [counts(p, 1) for p in (5, 7)] == [8, 8],
          "old expression is 1")
    check(28, multiply([1, 1], [0, 0, 1, -1]) == [0, 0, 1, 0, -1], "t²−t⁴")
    check(29, (1+2)**2 % 5 == 4 and (3-2)**3-(3-2) == 0, "9≡4")
    check(30, [len(roots(lambda y: y*y-x**3-1, 5)) for x in range(5)] == [2, 0, 2, 0, 1],
          "column counts are 2, 0, 2, 0, 1")

    def times(z, w):
        a, b = z
        c, d = w
        return ((a*c-b*d) % 3, (a*d+b*c) % 3)

    pairs = list(product(range(3), repeat=2))
    check(31, times((1, 1), (2, 1)) == (1, 0) and 3**2 % 9 == 0, "2+i")
    check(32, sum(times(y, y) == (0, b) for (a, b), y in product(pairs, repeat=2)) == 15,
          "3+6+6=15")
    check(33, [counts(p, 2) for p in (5, 7)] == [32, 64], "extension count of 64")
    check(34, (64-16)//4 == 12 and (64-16) % 4 == 0, "12 such orbits")
    check(35, 7+1-5 == 3 and det([[0, -7], [1, 3]]) == 7, "1−3T+7T²")
    check(36, [counts(7, k) for k in (1, 2, 3)] == [8, 64, 344], "N₃=344")
    check(37, abs(6-12) <= 2*math.sqrt(11) < abs(5-12), "A count of 5")
    check(38, ap(7) == 0 and counts(7, 1) == 8, "Z(T)=(1+7T²)")
    check(39, abs(1+7*(1j/math.sqrt(7))**2) < 1e-12 and all(
        1+7*x*x > 0 for x in (1, Q(1, 7))), "zeros ±i/√7")
    a = 7-sum(len(roots(lambda y: y*y-x**3-1, 7)) for x in range(7))
    check(40, a == -4 and 7**3+1-(a**3-3*7*a) == 324, "344−20=324")

    form = eta_coefficients(45)
    check(41, 1j/(1+1j) == (1+1j)/2, "i/(1+i)=(1+i)/2")
    check(42, (1+32j)**2 == -1023+64j, "−1023+64i")
    check(43, form[11] == ap(11) == 0, "a₁₁=0")
    check(44, evaluate([0, 0, 1, -1], 0) == 0 and evaluate([3, 1], 0) == 3, "q²−q³")
    check(45, form[15] == 0 and 3 % 5 != 0, "a₁₅=0")
    check(46, form[7] == 2*form[7] == 0 and form[1] == 1, "λ₇=0")
    check(47, (form[7], form[13]) == (ap(7), ap(13)) == (0, 6), "linear term −6T")
    check(48, multiply([1, 1], [1, -1, 1, -1], 4) == [1, 0, 0, 0], "1/(1+11⁻ˢ)")
    check(49, series(3, 2)[2]*ap(5) == form[45] == 6, "giving 6")
    check(50, ap(17) == form[17] == 2 and counts(17, 1) == 16, "18−16=2")
    check(51, [4 % 3**k == 31 % 3**k for k in (2, 3, 4)] == [True, True, False],
          "different residues modulo 81")
    check(52, [x for x in (41, 122, 203) if 2*x % 243 == 1] == [122], "representative is 122")
    check(53, 57**2+1 == 26*125 and 57 % 25 == 7, "3250 = 26·125")
    check(54, (1+2)*3**2 == 27 and (1+2) % 3 == 0, "layer 2 vanishes")
    check(55, 108**2-2 == 34*343 and 108 % 49 == 10, "108²−2=34·343")
    check(56, roots(lambda x: x*x, 27) == [0, 9, 18], "0, 9, and 18 work")
    check(57, multiply([2, 1], multiply([2, 1], [2, 1])) == [8, 12, 6, 1], "8+12t+6t²")

    check(58, [(x-x**3)//3 for x in (1, 4, 7)] == [0, -20, -112], "0, −20 and −112")
    check(59, [Q(x-8, 3) for x in (5, 6, 8)] == [-1, Q(-2, 3), 0], "−1, −2/3 and 0")
    check(60, (1+3j)**4 == 28-96j and 18 % 9 == 0 and 18 % 27 != 0, "28−96i")

    swap = [[0, 1], [1, 0]]
    check(61, mv(swap, mv([[1, 1], [1, -1]], [2, 1])) == [1, 3], "gives (1,3)")
    cycle = [[0, 0, 1], [1, 0, 0], [0, 1, 0]]
    check(62, trace(cycle) == 0 and mv(cycle, [1]*3) == [1]*3, "fixed space has dimension one")
    check(63, sum(z*w for z, w in product((1, 1, -1), (-1,))) == -1, "−1−1+1=−1")
    check(64, [a*a*2 for a in (-1, 2)] == [2, 8], "second squares to 8")
    check(65, Q(45, 14) == Q(3**2*5, 2*7), "only 2 and 7 have negative valuations")
    v = [1, 0]
    check(66, mv([[-2, 0], [0, 3]], v) == [-2, 0] and rank2([v, mv(swap, v)]) == 2,
          "first image (−2,0)")
    a = [[0, -5], [1, -2]]
    check(67, mm(swap, mm(a, swap)) == [[-2, 1], [-5, 0]]
          and (trace(a), det(a)) == (-2, 5), "det(I−TA)=1+2T+5T²")
    check(68, [ap(p) for p in (5, 7, 13)] == [-2, 0, 6] and ap(13) != 4, "proposed 4")
    check(69, sum((1, -1, 1)) == 1 and trace(mm(swap, swap)) == 2, "trace 2")
    check(70, form[17] == ap(17) == 2 and multiply([1, 2], [1, -2, 17], 2) == [1, 0],
          "1−2T+17T²")

    check(71, multiply([-1, 1], [1, 1]) == [-1, 0, 1] and evaluate([1, 1], 1) == 2,
          "t+1 takes the value 2")
    check(72, [roots(lambda x: x*x+1, p) for p in (3, 5)] == [[], [2, 3]], "(t−2)(t−3)")
    check(73, multiply([-1, -1], [-1, 1, -1]) == [1, 0, 0, 1], "1+u³")
    check(74, all(mm([[1, 0], [x, 1]], [[1, 0], [-x, 1]]) == ident for x in range(-4, 5))
          and det([[0, 0], [0, 1]]) == 0, "determinant t")
    check(75, all(x*(Q(2, x)+3) == 2+3*x for x in range(1, 7)), "t(2/t+3)=2+3t")
    check(76, [a-b for a, b in zip([3, 2, 0, 1], [0, 2, 0, 1])] == [3, 0, 0, 0],
          "(3t⁻¹,0)")
    check(77, 1j**3 == -1j and (-1j)**3 == 1j, "t−i")
    lines = [(1, 0), (0, 1), (1, 1)]
    check(78, sum(a == b for a, b in lines) == 1 and (3**2-1)//(3-1) == 4, "four choices")
    check(79, multiply([1, 1], [1, -1]) == [1, 0, -1], "1−T²")
    check(80, dot([1, -1, -1], [2, 1, 1]) == 0 and 2-1 == 1, "2−1−1=0")
    check(81, mv(swap, [1, -1]) == [-1, 1] and mm(swap, swap) == ident, "(−1,1)")
    check(82, all(z**2*Q(1, z) == z for z in (-2, -1, 1, 2)), "z²z⁻¹=z")
    check(83, len(set(product(range(2), range(3)))) == 6, "2×3=6")
    check(84, 6+2 == 2*(3+1) and 6*2 == 2**2*3*1, "12(dz)²=3(dw)²")
    check(85, [[x for x in range(-2, 3) if x*x == t] for t in (4, 1, 0)]
          == [[-2, 2], [-1, 1], [0]], "−2 and 2, then −1 and 1")
    check(86, det([[2, 1], [0, 2]]) == 4 and rank2([[0, 1], [0, 0]]) == 1, "(λ−2)²")
    check(87, [dot([1, 0, 0, 1], [c, 0, 0, -1]) for c in (1, 2)] == [0, 1], "2−1=1")
    check(88, multiply([-2, 1], [2, 1]) == [-4, 0, 1], "polynomial λ²−4")
    check(89, all(math.isclose(math.cos(4*math.pi*x), 1) for x in (0, .5, 1))
          and math.cos(math.pi) == -1, "two full cycles")
    check(90, all(multiply([-1-t, 1], [-1+t, 1]) == [1-t*t, -2, 1] for t in range(-4, 5)),
          "λ−1−t and λ−1+t")

    check(91, {(i, 1-i, i) for i in (0, 1)} == {(0, 1, 0), (1, 0, 1)},
          "first and third labels agree")
    check(92, len(set(product((0, 1), repeat=3))) == 8 and len({(i,)*3 for i in (0, 1)}) == 2,
          "eight possible index triples")
    check(93, mm([[1, 0], [0, 2]], swap) == [[0, 1], [2, 0]], "2 at (1,0)")
    check(94, [2*math.log2(a)+3*math.log2(b) for a, b in ((2, 4), (4, 4), (2, 8))]
          == [8, 10, 11], "2×1+3×3=11")
    check(95, [Q(3, 2)*n for n in (1, 2, 3)] == [Q(3, 2), 3, Q(9, 2)], "cost 9/2")
    check(96, (2**3, Q(2)**-3) == (8, Q(1, 8)), "8 and 1/8")
    check(97, math.isclose(3*math.log(2)+2*math.log(3), math.log(72)), "log 72")
    check(98, [d for d in (7, 8, 9) if 1 < 2 and 2*(2*2) < d] == [9], "only D=9")
    check(99, [math.log2(n*n)/n for n in (2, 4, 8, 16, 32)] == [1, 1, .75, .5, 10/32],
          "10/32")
    check(100, (3+4+math.hypot(3, 4))/2 == 6 and max(0, 3, 1)-min(0, 3, 1) == 3,
          "(3+4+5)/2=6")


def arithmetic(check):
    check(101, columns(11) == [1,1,0,0,2,0,2,0,2,2,1] and ap(11) == 0, "N₁₁=12")
    m = [[0, -7], [1, ap(7)]]
    check(102, trace(m) == 0 and det(m) == 7, "x²+7")
    m = [[0, -11], [1, 3]]
    check(103, [1, -trace(m), det(m)] == [1, -3, 11] and
          multiply([1, -trace(m), det(m)], [1, 3], 2) == [1, 0], "1−3T+11T²")
    check(104, series(7, 4) == [1, 0, -7, 0, 49], "0,−7,0,49")
    check(105, counts(7, 2) == 64 and series(7, 2)[2] == -7, "49+1−(−14)=64")
    check(106, [counts(5, k) for k in (2, 3, 4)] == [32, 104, 640], "152 cycles")
    check(107, [(n-counts(5, 2)) % 4 for n in (638, 640)] == [2, 0], "606 and 608")
    swapped = mm([[0, -5], [1, -2]], [[0, 1], [1, 0]])
    check(108, (trace(swapped), det(swapped)) == (-4, -5), "determinant is −5")
    v = [[1, -2], [0, 1]]
    check(109, mm(v, mm(mm(v, v), mm(v, v))) == [[1, -10], [0, 1]], "x−10y")
    check(110, (ap(13), series(13, 2)[2], (counts(13, 2)-8)//2) == (6, 23, 76), "76 new pairs")
    check(111, dot([1, 2], mv([[1, 2], [0, 4]], [3, 1])) == 13, "totaling 13")
    check(112, dot([3, -1, 2, 0], [1, 1, 0, 2]) == 2, "3−1+0+0=2")
    check(113, mv([[1, 0], [2, 1], [5, 2]], [1, -2]) == [1, 0, 1], "x−2y")
    check(114, [2+x if i in (0, 3) else x for i, x in enumerate([1, 2, 3, 1])] == [3, 2, 3, 3],
          "(3,2),(3,3)")
    check(115, [rank2(flatten({"000": 1, "101": 1}, i)) for i in range(3)] == [2, 1, 2], "2,1,2")
    check(116, [x*y for x, y in product((2, 1), (1, 0))] == [2, 0, 1, 0], "(2,0,1,0)")
    check(117, rank2([[1, 1], [2, 2]]) == 1 < rank2([[1, 0], [0, 1]]), "equal columns")
    check(118, all(det([[t, s], [s, 0]]) == -s*s and det([[s, 0], [0, t]]) == s*t
                   for t, s in product(range(-3, 4), repeat=2)),
          "determinant is st")
    t = Q(1, 10)
    errors = [t**(sum(bits)-1) if sum(bits) > 1 else 0 for bits in product((0, 1), repeat=3)]
    check(119, dot(errors, errors) == Q(301, 10000), "0.0301")
    f = flatten({"001": 1, "011": 2, "110": 4}, 0)
    check(120, det([r[1:3] for r in f]) == 4, "determinant is 4")


def precision_and_waves(check):
    check(121, all(z*z == -1 for z in (1j, -1j)), "two roots, i and −i")
    check(122, multiply([2, 3], [Q(1, 2), Q(-3, 4)], 2) == [1, 0], "b=−3/4")
    check(123, [(6-2*x)**2 for x in (1, 3)] == [16, 0], "square readings 16 and 0")
    check(124, ((-1)**2 + 3*(-1), 2*(-1)*4 + 3*4) == (-2, 4), "−2+4ε")
    check(125, mv([[4, -3], [3, 4]], [6, 8]) == [0, 50], "6u+8v=0")
    directions = [[0, k] for k in range(-4, 5)]
    check(126, all(multiply(y, y, 2) == multiply(multiply(x, x), x, 2) == [0, 0]
                   for x, y in product(directions, repeat=2)), "every direction allowed")
    check(127, all(multiply([0, 3, a], [0, 3, a], 3) == [0, 0, 9]
                   for a in range(-5, 6)), "b=9")
    check(128, multiply([1, 2], [1, -2, 4]) == [1, 0, 0, 8], "1+8x³")
    check(129, [roots(lambda x: x*x-c, 7) for c in (0, 2, 3)] == [[0], [3, 4], []],
          "splits at 3 and 4")
    check(130, [x for x in range(-10, 11) if x*x+6*x+5 == 0] == [-5, -1], "−5 and −1")
    check(131, [i for i in range(27) if i % 9 == 7] == [7, 16, 25], "7,16,25")
    check(132, [(x-68)//27 % 3 for x in range(14, 81, 27)] == [1, 2, 0], "1,2,0")
    check(133, (8+2) % 9 == 1 and ((2+2) % 3, 2) == (1, 2), "1+2t")
    check(134, [(-2) % (3**k) for k in range(1, 5)] == [1, 7, 25, 79], "3,9,27,81")
    r = 1
    for _ in range(2):
        r *= 2 - 4*r
    check(135, r == -20 and r % 81 == pow(4, -1, 81) == 61, "4·61=244")
    check(136, roots(lambda x: x*x-2, 49) == [10, 39], "39+10=49")
    check(137, set(roots(lambda x: x*x, 81)) >= {0, 9, 18}
          and all(x % 81 != 9 for x in roots(lambda x: x*x, 243)), "3⁵=243")

    def delta(x):
        return (x-x**3)//3

    check(138, [x for x in range(2, 9, 3) if delta(x) % 3 == 2] == [5], "−40≡2")
    check(139, (2**3+3*(-2))**2 == 4**3+3*(-20) == 4, "(4,−20)")
    check(140, [roots(lambda x: x*x-7, m) for m in (3, 9, 27)] == [[1, 2], [4, 5], [13, 14]]
          and (delta(5)-delta(2)) % 3 == 1, "14+13=27")

    def wave(k):
        return [1j**(j*k) for j in range(4)]

    def restore(coeff):
        return [dot(wave(n), coeff) for n in range(4)]

    check(141, [z**4 for z in (2, -1j, 1)] == [16, 1, 1] and len(set(wave(-1))) == 4, "2⁴=16")
    check(142, dot(wave(1), wave(1)) == 0 and dot(wave(1), wave(-1)) == 4, "mean zero")
    check(143, restore([2, 2, 0, 2]) == [6, 2, -2, 2], "three remaining waves give 6")
    check(144, restore([v/4 for v in wave(-2)]) == [0, 0, 1, 0], "1/4,−1/4,1/4,−1/4")
    v = [2, 0, 2, 0]
    check(145, [(a+b)/2 for a, b in zip(v, v[1:]+v[:1])] == [1]*4, "four ones")
    check(146, restore([1, -1, 0, -1]) == [-1, 1, 3, 1], "−1,1,3,1")
    check(147, [k for k in range(1, 13) if (k-2) % 5 == 0] == [2, 7, 12], "2,7,12")
    check(148, math.lcm(*range(1, 18)) // math.lcm(*range(1, 13)) == 442, "log 442")
    check(149, all(abs(cmath.exp(2j*math.pi*math.log(x/5, 3))-1) < 1e-12 for x in (15, 45)),
          "15 and 45")
    check(150, math.lcm(*range(1, 9)) == 840 and
          [math.lcm(*range(1, n+1))//math.lcm(*range(1, n)) for n in [9, 16, 18]] == [3, 2, 1],
          "log 840")


def actions_and_places(check):
    r, s = [1, 2, 0], [1, 0, 2]
    check(151, [s[r[s[i]]] for i in range(3)] == [r[r[i]] for i in range(3)] == [2, 0, 1], "3,1,2")
    edges = [{0, 1}, {1, 2}, {2, 0}]
    fixed = [sum({g[i] for i in edge} == edge for edge in edges) for g in permutations(range(3))]
    check(152, Counter(fixed) == Counter({3: 1, 1: 3, 0: 2}), "3,1,0")
    v = [4, -1, 3]
    check(153, [Q(v[i]+v[s[i]], 2) for i in range(3)] == [Q(3, 2), Q(3, 2), 3], "(3/2,3/2,3)")
    standard = [x-1 for x in (3, 1, 0)]
    check(154, standard == [2, 0, -1], "(2,0,−1)")
    omega = cmath.exp(2j*math.pi/3)
    check(155, abs(1+omega+omega**2) < 1e-12 and abs(omega**3-1) < 1e-12, "ω²(1,ω,ω²)")
    sign = [1, -1, 1]
    weights = [1, 3, 2]
    check(156, dot([a*b for a, b in zip(sign, weights)], (3, 1, 0)) == 0, "multiplicity is zero")
    check(157, [a*b for a, b in zip(standard, sign)] == standard, "(2,0,−1)")
    a, b = Q(-1, 3), Q(2, 3)
    check(158, (a+2*b, a-b) == (1, -1), "b=2/3")
    adj = [[int(i != j) for j in range(3)] for i in range(3)]
    sq = mm(adj, adj)
    check(159, trace(mm(sq, sq)) == 18 and mm(sq, sq)[0][0] == 6, "16+2=18")
    mult = [dot([4, 0, 2], c) for c in ([1, 1, 1], sign, standard)]
    check(160, mult == [6]*3 and (sum([2, -1, 3, 3]), dot([1, 1, 2], [4, 1, 9])) == (7, 23),
          "4+1+18=23")

    check(161, roots(lambda x: x*x+1, 2) == [1] and
          [v % 2 for v in multiply([1, 1], [1, 1])] == [1, 0, 1], "root 1 with multiplicity two")
    nb = {}
    for n in range(1, 7):
        count = 2**n - sum(k*v for k, v in nb.items() if n % k == 0)
        nb[n] = Q(count, n)
    check(162, nb[6] == 9 and nb[4] == 3, "nine orbits of length six")
    check(163, sum(c == 1 for b, c in product(range(2), repeat=2)) == 2, "2B and C")
    check(164, sum(3**i for i in range(3)) == 13 and 3**2+1 == 10, "9+3+1=13")
    check(165, 1 + 3**3 == 28, "1+27=28")
    check(166, counts(7, 3) == 344, "1+343=344")
    f = eta_coefficients(245)
    check(167, [f[i] for i in (35, 49, 245)] == [0, -7, 14], "(−2)(−7)=14")
    check(168, f[25] == f[5]**2-5 and f[49] == f[7]**2-7 and f[35] == f[5]*f[7], "a₇²−7a₁=−7")
    twists = [a for a in range(1, 13) if not roots(lambda x: x*x-a, 13)]
    check(169, all(1 + sum(columns(13, a)) == 20 for a in twists), "twist 20 points")
    check(170, f[169] == series(13, 2)[2] == 23 and counts(13, 2) == 160, "76 degree-two places")

    num = [0, 1]
    den = multiply(multiply([-2, 1], [-2, 1]), [-2, 1])
    orders = [order_at(num, a) - order_at(den, a) for a in (0, 2)]
    check(171, orders + [len(den)-len(num)] == [1, -3, 2], "u²/(1−2u)³")
    check(172, not roots(lambda x: x*x+x+1, 2) and 2*2-1-3 == 0, "2,−1,−3")
    check(173, [2, 0, 1][::-1] == [1, 0, 2], "g(u)=2u²+1")
    check(174, rank2([[-1, 1, 0], [0, -1, 1]]) == 2 and all(sum(x) == 0 for x in
          ([-1, 1, 0], [0, -1, 1])), "x−1 and x(x−1)")
    check(175, {-1-k: v for k, v in enumerate([1, 2])} == {-2: 2, -1: 1}, "2x⁻²+x⁻¹")
    check(176, [i for i in range(4) if i >= 2] == [2, 3], "x² and x³")
    lines = {frozenset(((x*k) % 3, (y*k) % 3) for k in (1, 2))
             for x, y in product(range(3), repeat=2) if x or y}
    check(177, len(lines) == 4 and frozenset({(1, 2), (2, 1)}) in lines, "4 lines")
    # Bits encode 1 and u. Since u²=1+u, Frobenius maps a+bu to (a+b)+bu.
    check(178, [x ^ (x >> 1) for x in [2, 3]] == [3, 2], "(u+1)x²+ux")
    check(179, roots(lambda x: x-2, 5) == [2], "1/(x−2)")
    check(180, all((x-2)**2 * pow((x-3)**2, -1, 5) * (x-3)**2 * pow((x-2)**2, -1, 5) % 5 == 1
                   for x in (0, 1, 4)), "+2,−2,0")


def covers_and_costs(check):
    check(181, det([[0, 4], [8, 0]]) == 16 * det([[0, 1], [2, 0]]) == -32, "−2 instead of −32")
    check(182, [x for x in range(6) if x*x-4*x+3 == 0] == [1, 3], "μ²−4μ+3")
    check(183, [z*z-2 for z in (0, 1j, -1j, 2, -2)] == [-2, -3, -3, 2, 2], "roots are ±i")
    check(184, [order_at(p, 1) for p in ([0, -1, 0, 1], [1, -2, 1])] == [1, 2], "3·1²−1=2")
    check(185, [abs(cmath.exp(2j*math.pi*n/3) - 1) < 1e-10 for n in (1, 2, 3)]
          == [False, False, True], "exp(2πi/3)")
    check(186, all(det([[z, -x], [-1, z-3]]) == z*z-3*z-x
                   for z, x in product(range(-4, 5), repeat=2)), "z²−3z−x")
    a = [[1, 1], [-1, -1]]
    check(187, rank2(a) == 1 and mm(a, a) == [[0, 0], [0, 0]], "a+b=0")
    u, v = [1, 0, 1, 0], [0, 1, 0, 1]
    check(188, rank2([u, v]) == 2 and dot(u[:2], v[2:]) - dot(u[2:], v[:2]) == 0, "isotropic plane")
    check(189, all(mv([[0, 9], [1, 0]], [z, 1]) == [z*z, z] for z in (-3, 3)), "(−3,1)")
    check(190, all(-4*det([[0, 2*x+4], [1, 0]]) == 8*x+16 for x in range(-3, 3)), "8x+16")
    check(191, (2 + 3 + 5)/2 * math.log2(8) == 15, "5·log₂8=15")
    wires = list(product(range(4), range(4), range(8)))
    cut_ranks = [len({(triple[i], triple[j]) for triple in wires}) for i, j in
                 [(0, 2), (0, 1), (1, 2)]]
    check(192, cut_ranks == [32, 16, 32] and math.log2(math.prod(cut_ranks))/2 == 7, "32,16,32")
    terms = {entry for j in (2, 3, 4) for entry in permutations((1, j, j))}
    # Disjoint, nonempty row supports witness independence at every slot.
    for slot in (0, 1, 2):
        columns_seen = {x[:slot]+x[slot+1:] for x in terms}
        if len(columns_seen) != 9 or {x[slot] for x in terms} != {1, 2, 3, 4}:
            raise ValueError("193: support check failed")
    check(193, len(terms) == 9, "3+3·2=9")
    check(194, 1.5*math.log2(256)-math.log2(255)-1.5*math.log2(3) > 1.6, "greater than 1.6")
    check(195, Q(1)-8+Q(1, 16) == Q(-111, 16), "−111/16")
    check(196, (1+3*Q(1, 9))**2 < 2 < (1+3*Q(1, 6))**2, "16/9<2")
    check(197, all(math.isqrt(n)/n <= 1/math.sqrt(n) + 1e-12 and
                   n//10 * 10 <= n < (n//10+1)*10 for n in range(1, 1001)), "tends to 1/10")
    check(198, 3**4 * 5**2 == 45**2, "2 log 45")
    check(199, 2/(1+Q(1, math.isqrt(9))) == Q(3, 2), "log(3/2)")
    check(200, 6/2*math.log2(2) == 3 and math.log2(2**10)/10 == 1, "3n−o(n)")



def tensor_methods(check):
    basis = [[1, 0], [1, 2]]
    check(201, mv(basis, [3, 2]) == [3, 7], "3(1,1)+2(0,2)")
    row = mm([[3, -1]], basis)[0]
    check(202, row == [2, -2] and dot(row, [3, 2]) == 2, "2·3−2·2=2")
    check(203, dot([3, -1], [1, 1]) * dot([1, 2], [2, 0]) == 4, "2·2=4")
    scale = [[2, 0], [0, 3]]
    check(204, dot([1, 1], mv(mm(scale, scale), [1, 1])) == 13, "4+9=13")
    gram = mm([[1, 0], [1, 1]], [[1, 1], [0, 1]])
    check(205, mv(gram, [1, -1]) == [0, -1], "b₁−b₂=(0,−1)")
    check(206, mm([[2, -1]], [[1, 2], [0, 1]])[0][1] == 3, "2·2+(−1)·1=3")
    a = mm([[1], [2]], [[-2, 1]])
    check(207, trace(a) == 0 and mm(a, a) == [[0, 0], [0, 0]], "−2+2=0")
    check(208, mm([[2, -2, 1]], [[1, 0], [1, 1], [0, 2]]) == [[0, 0]], "2x−2(x+y)+2y=0")
    a = [[1,0,3,0], [0,2,0,4], [5,0,7,0], [0,6,0,8]]
    reduced = [[sum(a[2*i+j][2*i+k] for i in (0, 1)) for k in (0, 1)] for j in (0, 1)]
    check(209, reduced == [[8, 0], [0, 10]] and trace(reduced) == trace(a) == 18, "2+8=10")
    check(210, mv(gram, [1, 1]) == [2, 3] and dot([2, 1], [2, 1]) == 5, "squared length is 5")
    check(211, roots(lambda x: 2*x, 8) == [0, 4] and pow(3, -1, 8) == 3, "identity modulo 8")
    check(212, dot([4, 2], [-3, 7]) == 2, "1⊗14=1⊗2")
    check(213, 1j*1j == -1 and 1j*(1j).conjugate() == 1, "+1 for i⊗i")
    check(214, mm([[0, -1], [1, 0]], [[0, -1], [1, 0]]) == [[-1, 0], [0, -1]], "ℝ[x]/(x²+1)")
    check(215, [roots(lambda x: 3*x-1, p) for p in (3, 5)] == [[], [2]], "solution is x=2")
    check(216, {3*x % 8 for x in range(8)} == set(range(8)), "3M=M")
    check(217, math.gcd(12, 18) == 6 and (5*4) % math.gcd(12, 18) == 2, "20 modulo 6, or 2")
    check(218, 2 * math.gcd(6, 2) == 4, "four elements and dimension two")
    check(219, roots(lambda x: 3*x, 3) == [0, 1, 2], "kills every class")
    check(220, [1 + sum(n % p == 0 for n in [4, 9]) for p in (2, 3, 5)] == [2, 2, 1],
          "pair e,v survives")
    check(221, ((1-3)/2, (1+3)/2) == (-1, 2), "−1+2=1")
    check(222, multiply([1, 2], [1, -1]) == [1, 1, -2], "(1,1,−2)")
    coeff = [math.comb(4, i)*(-3)**i for i in range(5)]
    check(223, len(coeff) == 5 and coeff[2] == 54, "coefficient is 54")
    check(224, det([[2, 1], [1+4*2, 3+4]]) == 5, "5e₁∧e₂")
    check(225, det([[1, 2], [2, 4]]) == 0, "det C=0")

    def wedge(u, v):
        return [u[i]*v[j]-u[j]*v[i] for i, j in ((0, 1), (0, 2), (1, 2))]

    check(226, wedge([1, 2, 3], [2, 4, 6]) == [0, 0, 0], "All coordinates vanish")
    check(227, wedge([1, 1, 0], [0, 0, 1]) == [0, 1, 1], "(0,1,1)")
    check(228, sum(x*y for x, y in product((1, -2), repeat=2)) == 1 and 1-2+4 == 3, "sum to 3")
    check(229, dot([0, 1], mv([[0, 1], [1, 1]], [0, 1])) % 2 == 1, "B(e₂,e₂)=1")
    a = [[0, -13], [1, 6]]
    check(230, [trace(a)**2, trace(a)**2-det(a), det(a), trace(mm(a, a))] == [36, 23, 13, 10],
          "36,23,13,10")


def networks_and_varieties(check):
    check(231, sum(1 for _ in product(range(4), range(3), range(2))) == 24, "total of 24")

    def costs(i, j, k, l):
        return i*j*k+i*k*l, j*k*l+i*j*l

    check(232, (costs(2, 8, 3, 6), costs(6, 2, 8, 3)) == ((84, 240), (240, 84)), "2·8·3+6·2·3=84")
    check(233, mm([[0], [1]], [[1, -1, 2]]) == [[0, 0, 0], [1, -1, 2]], "one nonzero row")
    a, b, swap = [[1, 2], [0, 1]], [[3, 1], [1, 0]], [[0, 1], [1, 0]]
    check(234, mm(a, b) == mm(mm(a, swap), mm(swap, b)) == [[5, 1], [1, 0]], "2·1+1·3=5")

    def parity(bits):
        state = [1, 0]
        for bit in bits:
            if bit == "1":
                state = mv(swap, state)
        return state[0]

    check(235, [parity(x) for x in ("1101", "1111")] == [0, 1], "0 and 1")
    copies = [s for s in product(range(3), repeat=5) if all(x == s[0] for x in s)]
    check(236, len(copies) == len({s[:2] for s in copies}) == 3, "three constant strings")
    check(237, min(2*3, 2*2) == 4, "at most four")
    p0, p1 = [[1, 0], [0, 0]], [[0, 0], [0, 1]]
    check(238, [trace(mm(p0, mm(q, p0))) for q in (p0, p1)] == [1, 0], "trace is 1")
    check(239, [parity(x)+(len(set(x)) == 1) for x in ("011", "111", "010", "000")] == [1, 1, 0, 2],
          "sum gives 2")
    halves = list(product(range(2), repeat=2))
    accepted = [(a, b) for a, b in product(halves, repeat=2) if sum(a+b) == 2]
    supports = [{b for x, b in accepted if x == a} for a in ((0, 0), (0, 1), (1, 1))]
    check(240, len(accepted) == 6 and all(supports) and
          all(x.isdisjoint(y) for x, y in permutations(supports, 2)), "rank is at least three")

    check(241, math.hypot(2, 2, 2, 2)/10 == 4/10, "4/10=0.4")
    check(242, sorted(abs(x) for x in (-2, 5)) == [2, 5], "5 and 2")
    check(243, mm([[3, 4], [-4, 3]], [[3, -4], [4, 3]]) == [[25, 0], [0, 25]], "25 times the identity")
    check(244, mv([[0, -1], [3, 0]], [0, 1]) == [-1, 0], "true output is (−1,0)")
    check(245, math.hypot(3, 0) == math.hypot(0, 3) == 3, "residuals have norm 3")
    sv = [8, 4, 2, 1]
    check(246, [next(k for k in range(5) if dot(sv[k:], sv[k:]) <= tol**2 * dot(sv, sv))
                for tol in [Q(3, 10), Q(1, 10)]] == [2, 4], "0.85")
    check(247, Q((3*4)**2, 9) == 16, "144/9=16")
    t = Q(1, 20)
    check(248, 3*t*t+t**4 == Q(1201, 160000), "1201/160000")
    check(249, 3*5*Q(1, 10) == Q(3, 2), "at most 1.5")
    check(250, math.hypot(4, 3)/math.hypot(12, 4, 3) > 0.35 > 4/12, "5/13≈0.385")

    check(251, mm([[2], [4]], [[1, 3]]) == [[2, 6], [4, 12]], "(1,3),(2,6)")
    check(252, mm([[0], [5]], [[1, -2]]) == [[0, 0], [5, -10]], "[1:−2]")
    check(253, mm([[1], [2]], [[1, 2]]) == [[1, 2], [2, 4]], "[1:2]")
    check(254, 4*9 == 6**2 and 2*2*3 == 12, "mixed coefficient 12")
    check(255, det([[1, -3], [-3, 1]]) == -8, "1−9=−8")
    check(256, all(((2+h)**2 - 4)/h == 4+h for h in (Q(1, 10), Q(-1, 10))), "4+h")
    check(257, rank2(flatten({"100": 1, "001": -1}, 0)) == 2, "matrix rank is two")
    check(258, all((x+y)**2 - (x-y)**2 == 4*x*y for x, y in product(range(-3, 4), repeat=2)),
          "2xy=((x+y)²−(x−y)²)/2")
    u, v = [1, 0, 1, 2], [0, 1, 3, 4]
    a, b, c, d, e, f = [u[i]*v[j]-v[i]*u[j] for i in range(4) for j in range(i+1, 4)]
    check(259, a*f-b*e+c*d == 0 and [a, b, c, d, e, f] == [1, 3, 4, -1, -2, -2], "−2−3(−2)+4(−1)=0")
    check(260, all(rank2([[1, -t], [t, 1]]) == 1 for t in (1j, -1j)), "A+iB and A−iB")


def homology_and_local_data(check):
    check(261, mv([[0, 1, 0], [0, 0, 1]], [1, 0, 0]) == [0, 0], "precisely the x-axis")
    check(262, roots(lambda x: x % 4, 12) == [0, 4, 8], "0,4,8")
    check(263, all((3*a+3*b) % 6 == 3*((a+b) % 2) for a, b in product([0, 1], repeat=2)),
          "s([1])=[3]")
    boundary = [[-1, 0, -1], [1, -1, 0], [0, 1, 1]]
    check(264, mv(boundary, [1, 1, -1]) == [0, 0, 0], "column becomes (1,1,−1)")
    check(265, [6-(6-2)-faces for faces in (0, 1)] == [2, 1], "leaving dimension one")
    check(266, mv([[1,0,0,0], [0,1,1,1]], [2,3,-1,5]) == [2, 7], "(2,7,0,0)")
    check(267, 7-(5-1) == 3, "dim H₁=3")
    check(268, 4 % 4 == 0 and 4 % 8 != 0, "not an integer multiple of 8")
    check(269, roots(lambda x: 6*x, 4) == [0, 2], "kernel has two elements")
    check(270, [sum(i % p == 0 for i in [4, 6]) for p in (2, 3, 5)] == [2, 1, 0],
          "second direction responsible")
    check(271, 15-Q("25.2")*5/9 == 1, "15−14=1°C")
    check(272, mv([[1, 1, 0], [0, 1, 1], [1, 0, -1]], [3, -3, 3]) == [0, 0, 0], "(3,−3,3)")
    d = [[-1, 1, 0], [0, -1, 1], [1, 0, -1]]
    check(273, mv(d[:2]+[[-1, 0, 1]], [2, 5, 4]) == [3, -1, 2], "(3,−1,2)")
    check(274, mv(d, [0, 2, 0]) == [2, -2, 0], "(2,−2,0)")
    v = [2, 0, 2]
    lv = mv(mm(list(zip(*d[:2])), d[:2]), v)
    check(275, lv == [2, -4, 2] and dot(v, lv) == 8, "(2,−4,2)")
    check(276, mv(d, [0, 2, 2]) == [2, 0, -2] and dot([2]*3, [2]*3) == 12, "cost is 12")
    check(277, (1j**4, 1j**3*(-1j)) == (1, -1), "product −1")
    check(278, [i for i, p in enumerate(zip([1, -1], [1, 2])) if p == (1, 1)] == [0],
          "first coordinate line")
    check(279, trace([[1, 1], [0, 1]]) == 2 and rank2([[0, 1], [0, 0]]) == 1, "shear only one")
    check(280, -2*(-3)*Q(1, 6) == 1 and [i-1 for i in (3, 1, -1)] == [2, 0, -2], "close by 1/6")

    def chi(n):
        return (0, 1, 0, -1)[n % 4]

    def norms(n):
        m = math.isqrt(n)
        return sum(x*x + y*y == n for x, y in product(range(-m, m+1), repeat=2))

    check(281, (3+2j)*(3-2j) == 13, "3+2i and 3−2i")
    check(282, [(2+r) % 5 for r in roots(lambda x: x*x+1, 5)] == [4, 0], "4 and 0")
    check(283, roots(lambda x: x*x+1, 13) == [5, 8], "x−5 and x−8")
    check(284, chi(29)*chi(31) == chi(29*31) == -1, "split and inert")
    check(285, [len(roots(lambda x: x*x+1, p)) for p in [17, 19]] == [2, 0], "full trace is 0")
    check(286, [[norms(p**j)//4 for j in range(3)] for p in [5, 3]] == [[1, 2, 3], [1, 0, 1]],
          "1+2T+3T²")
    check(287, [norms(2**j)//4 for j in range(3)] == [1, 1, 1], "1+T+T²")
    check(288, [norms(n)//4 for n in [25, 9, 4, 225]] == [3, 1, 1, 3], "3·1=3")
    check(289, all(norms(n) == 4*sum(chi(d) for d in range(1, n+1) if n % d == 0)
                   for n in range(1, 101)), "giving eight pairs")
    check(290, norms(17) == 8 and norms(391) == 0 and (chi(17), chi(23)) == (1, -1), "norm 391")
    f = eta_coefficients(29)
    check(291, (ap(13), ap(19)) == (f[13], f[19]) == (6, 0), "19+1=20")
    check(292, math.isclose((2/math.sqrt(5))*math.sqrt(5), 2), "1+(2/√5)U+U²")
    alpha, beta = -1+2j, -1-2j
    check(293, (alpha+beta, alpha*beta) == (-2, 5), "−1±2i")
    check(294, 7-sum(columns(7)) == 7-sum(columns(7, 3)) == 0, "1+7T² is unchanged")
    x, y = 3+2j, 3-2j
    a, b, c = x*x, x*y, y*y
    check(295, (a+b+c, a*b+b*c+c*a, -a*b*c) == (23, 299, -2197), "13·23=299")
    vals = [a*b for a, b in product((1, 2), (3, 4))]
    check(296, (sum(vals), math.prod(vals)) == (21, 576), "determinant 576")
    check(297, abs(1/x+1/y-6/13) < 1e-10 and abs(1/(x*y)-1/13) < 1e-10, "1−(6/13)T+(1/13)T²")
    check(298, ap(29)**2-29 == 71, "100−29=71")
    levels = Counter(map(sum, product(range(4), repeat=2)))
    check(299, list(levels.values()) == [1, 2, 3, 4, 3, 2, 1] and max(levels) < 8 == 2*(2*2),
          "hypothesis 8<8 fails")
    check(300, (ap(17), ap(29)) == (f[17], f[29]) == (2, -10)
          and (counts(17, 2), counts(29, 2)) == (320, 800)
          and (counts(29, 2)-counts(29, 1))//2 == 380, "380 new pairs")


def proof_tools(check):
    """Pairings, finite spectra and universal constructions in Units 31–34."""
    heights = columns(5)
    check(301, heights[2]+heights[3] == 4 and ap(5) == -2, "The pair (2,3) contributes 4")
    weights = [3, 2, 1, 4, 7, -4, -1, -2]
    check(302, sum(weights) == sum(v for x, v in enumerate(weights) if x == (-x)%8) == 10,
          "3+7=10")
    counts6 = Counter(i*i % 6 for i in range(6))
    check(303, [counts6[i] for i in range(6)] == [1,2,0,1,2,0], "1,2,0,1,2,0")
    check(304, roots(lambda x: 2*x-1, 5) == [3] and not roots(lambda x: 2*x-1, 6),
          "Modulo 5 there is one solution, x=3")
    check(305, roots(lambda x: x*x-1, 8) == [1,3,5,7], "1,3,5,7 square to 1")
    coeff = [1]
    for _ in range(5):
        coeff = multiply(coeff, [1]+[0]*5+[1])
    coeff = [0]*3 + multiply(coeff, [1]+[0]*11+[-1])
    check(306, (coeff[25], coeff[27]) == (0,-5), "5−10=−5")
    check(307, all(not roots(lambda x: x*x-p, p*p)
                   and roots(lambda x: x*x-p*p, p*p) == list(range(0,p*p,p))
                   for p in (2,3,5,7,11)), "giving all p lifts")
    check(308, [b for b in range(-8,9) if rank2([[0,2,4],[0,3,b]]) == 1] == [6],
          "2b=4×3, hence b=6")
    cells = ["000","111","122"]
    columns_ = [key[0]+key[2] for key in cells]
    table = [[int(col[0]+str(row)+col[1] in cells) for col in columns_] for row in range(3)]
    check(309, columns_ == ["00","11","12"] and table == [[1,0,0],[0,1,0],[0,0,1]],
          "columns 00,11,12")
    weights = [1,3,5,-3,-1,2,4,-5,-4,-2]
    check(310, roots(lambda x: 4-2*x, 10) == [2,7] and sum(weights) == 0
          and [weights[2],weights[7]] == [5,-5], "2 and 7, with weights 5 and −5")

    check(311, multiply([0,1],[0,1]) == [0,0,1] and order_at([0,1],0) == 1,
          "Neither copy of t lies in (t²)")
    # A monomial x^i y^j dies modulo a coordinate ideal if a generator divides it.
    # Check the surviving monomials through degree four and the field example.
    monomials = {(i, j) for i in range(5) for j in range(5-i)}
    mod_x = {(i, j) for i, j in monomials if not i}
    mod_xy = {(i, j) for i, j in monomials if not i and not j}
    check(312, mod_xy == {(0, 0)} < mod_x == {(0, j) for j in range(5)}
          and (0, 1) in mod_x - mod_xy
          and all({a*b % 5 for b in range(5)} == set(range(5)) for a in range(1, 5)),
          "(x) is prime and is properly contained")
    def prime_ideals(n):
        return [d for d in range(2,n+1) if n%d == 0 and
                all((a*b)%d or not a%d or not b%d for a,b in product(range(n),repeat=2))]
    check(313, prime_ideals(6) == prime_ideals(12) == [2,3], "There are again two points")
    points = [(1,0),(0,2),(0,0)]
    check(314, [pt for pt in points if pt[0] == 0] == points[1:], "last two points have x-coordinate zero")
    check(315, all(not (set(roots(lambda t: t,p)) & set(roots(lambda t: t-1,p))) for p in (3,5,7)),
          "V(x) and V(x−1)")
    open_t = {x for x in range(7) if x != 0}
    open_shift = {x for x in range(7) if (x-1) != 0}
    check(316, open_t | open_shift == set(range(7))
          and open_t & open_shift == {x for x in range(7) if (x*(x-1)) % 7}
          and 2 in open_t & open_shift, "intersection contains (t−2)")
    check(317, sorted({x for k in range(12) for x in roots(lambda t: 2**k*t,12)}) == [0,3,6,9],
          "0,3,6,9 are killed by 4")
    poly = multiply([-1,1],[1,1])
    check(318, poly == [-1,0,1] and evaluate([1,1],1)==2 and evaluate([-1,1],-1)==-2,
          "At 1 the factor t+1 has value 2")
    check(319, roots(lambda x: x*x-x,10) == [0,1,5,6] and (5+3*6)%10 == 3,
          "5+3×6=23 gives the class 3")
    u = [[0,0,0],[1,0,0],[0,1,0]]
    check(320, mv(mm(u,u),[1,0,0]) == [0,0,1] and mm(mm(u,u),u)==[[0]*3]*3,
          "The square still sends 1 to u². The cube is zero.")

    f, g, h = [[1,1],[0,1],[1,0]], [[1,0,-1]], [[1],[2]]
    check(321, mm(mm(g,f),h) == mm(g,mm(f,h)) == [[2]]
          and mv(f,mv(h,[3])) == [9,6,3], "3↦(3,6)↦(9,6,3)↦6")
    check(322, all(mm([[a,b]],[[1,0],[0,0]])==[[a,0]] for a,b in product(range(-2,3),repeat=2)),
          "The pulled-back row is (a,0)")
    check(323, 5*dot([2,-1],[3,4]) == dot([10,-5],[3,4]) == 10, "5(6−4)=10")
    pairs = list(product((0, 1), "abc"))
    # Every map from a singleton picks out one record. Count lifts by both projections.
    def lifts(records):
        return Counter((row[0], row[1]) for row in records)

    hidden_bit = [(a, b, bit) for a, b in pairs for bit in (0, 1)]
    missing_pair = [(0, "a"), (0, "b"), (0, "c"), (1, "a"), (1, "c")]
    check(324, all(lifts(pairs)[p] == 1 and lifts(hidden_bit)[p] == 2 for p in pairs)
          and {p for p in pairs if not lifts(missing_pair)[p]} == {(1, "b")},
          "(1,b), which is absent")
    check(325, [x+y+x*y for x,y in [(1,0),(0,1),(1,1)]] == [1,1,3],
          "At (1,1) the first gives 2 and the second gives 3")
    check(326, [sum(a==b for a,b in product([1,1,2,3],tags))
                for tags in ([1,2,2],[1,2,2,3,3])] == [4,6], "bringing the total to six")
    def bad(u, v):
        return u*v+2
    check(327, bad(0,3)-bad(0,3)-bad(0,3)==-2, "2−2−2=−2")
    a, b = [[1,0],[0,1]], [[1,0],[0,2]]
    check(328, bool(det(a)*det(b)) and mv(a,[1,0])==mv(b,[1,0]) and a!=b, "1,2 both preserve e₁")
    check(329, mm(mm([[3,1]],[[1,0],[-1,2]]),[[2],[-1]])==[[2]], "4−2=2")
    check(330, mv([[1,3],[2,1]],[2,-1]) == mv([[2,3],[4,1]],[1,-1]) == [-1,3],
          "(2,4)−(3,1)=(−1,3)")

    check(331, [evaluate([1,0,1],x) for x in (-3,3)]==[10,10], "both primes contract to (t−10)")
    check(332, all(evaluate([-a,1],a)==0 for a in (Q(1,3),Q(-4,7),Q(2))), "t−a lies in the kernel")
    check(333, [x*x-y*y for x,y in [(2,-2),(2,3)]] == [0,-5], "second gives 4 and 9")
    check(334, {x*x for x in [1j,-1j]} == {-1}, "two roots i and −i")
    check(335, [(x*x, Q(1+x,2)) for x in (-1,1)] == [(1,0),(1,1)], "(−1,1) and (1,1)")
    poly = multiply(multiply([2,1],[2,1]),multiply([2,1],[1,-2,1]))
    check(336, [order_at(poly,x) for x in (-2,1)] == [3,2], "degrees 0,1,2, giving length three")
    check(337, multiply([0,1],[0,1],2)==[0,0] and evaluate([0,0,-1],1)==-1,
          "All directions have b=0")
    check(338, all(multiply([0,3,c],[0,3,c],3)==[0,0,9] for c in range(-3,4)), "For a=3 take d=9")
    check(339, [[x for x in range(-3,4) if x**3==t*x] for t in (1,0)] == [[-1,0,1],[0]],
          "Both fiber rings have dimension three")
    check(340, [[(x,x*x) for x in range(-5,6) if x*x==4*x+t] for t in (0,-4,-5)]
          == [[(0,0),(4,16)],[(2,4)],[]], "At −4 the only point is (2,4)")



def chart_and_limit_examples(check):
    """Chart changes and numerical versus coefficientwise limits."""
    check(341, 1+(3-2)+(2-1) == 1+(3-1) == 3, "Both routes give 3")
    local = [dict(a=3,b=7),dict(b=7,c=4)]
    check(342, [list(d.values()) for d in local] == [[3,7],[7,4]]
          and list((local[0] | local[1]).values()) == [3,7,4], "unique result is (3,7,4)")
    check(343, all(x*x > 0 and x != abs(x) for x in (Q(-1,2**k) for k in range(1,11))),
          "Their values agree but their germs differ")
    check(344, multiply([0,1],[-3,1]) == [0,-3,1] and multiply([2,-1],[-3,1]) == [-6,5,-1],
          "Half gives h=x−3")
    check(345, (Q(-6,2), Q(2,-6)) == (-3,Q(-1,3)), "t=−3 and s=−1/3")
    p = [4,-3,5]
    check(346, evaluate(p,2)==4*evaluate(p[::-1],Q(1,2))==18 and p[-1]==5,
          "Q(1/2)=9/2")
    check(347, all((t**3-t)%3 == 0 for t in range(3)) and evaluate([1,0,-1],0)==1,
          "Q(s)=1−s²")
    def remainder(d, coeffs):
        return {i:v for i,v in coeffs.items() if d<i<0}
    check(348, remainder(-2,{0:3,-1:2,-3:7}) == {-1:2}, "remaining class is 2t⁻¹")
    space = set(range(-10,11))
    def chart_counts(d):
        first = {i for i in space if i>=0}
        second = {i for i in space if i<=d}
        return len(first & second), len(space-first-second)
    check(349, [chart_counts(d) for d in [-6,-5]] == [(0,5),(0,4)] and
          all(dot(chart_counts(d),(1,-1))==d+1 for d in range(-9,10)), "(0,5) and (0,4)")
    check(350, remainder(-5,{2:1,-1:4,-3:-2,-6:6}) == {-1:4,-3:-2}
          and chart_counts(-5)==(0,4), "h⁰=0, h¹=4")

    def error(z, n):
        return 1/(1-z)-sum(z**j for j in range(n+1))
    check(351, error(Q(1,3),4)==Q(1,162)<Q(1,100)<error(Q(1,3),3)==Q(1,54),
          "At N=4 it is 1/162")
    check(352, error(Q(1,2),5)==Q(1,32) and error(Q(1,2),6)==Q(1,64),
          "2⁻⁶=1/64")
    # A discrete average is exact here. These polynomials have degree below the sample count.
    angles = [cmath.exp(2j*math.pi*i/8) for i in range(8)]
    check(353, abs(sum(evaluate([2,3,5],z/2)/z for z in angles)/8 - 1.5)<1e-12 and
          abs(sum(evaluate([2,3,-4],z/3)/z**2 for z in angles)/8 + 4/9)<1e-12,
          "Divide −4/9 by 1/9 to get −4")
    check(354, [z.conjugate()/z for z in (1+0j,1j)] == [1,-1],
          "1 along the real axis and −1 along the imaginary axis")
    check(355, (order_at([0,0,1,Q(1,2)],0),order_at([0,0,1,Q(1,2)],-2)) == (2,1),
          "a crossing at −2 and contact at zero")
    check(356, abs(sum(n*(n-1)*0.5**(n-2) for n in range(2,100)) - 16)<1e-12, "second equals 16")
    check(357, 2/math.sqrt(9999)>1/50>=2/math.sqrt(10000), "N=10000")
    check(358, [n for n in range(11,19) if any(n%p==0 for p in (7,11,13,17))]
          == [11,13,14,17], "11, 13, 14 and 17 are missing")
    check(359, sum(dot(flags,range(1,7))==6 for flags in product([0,1],repeat=6))==4,
          "{3,2,1}, giving 4")
    coeff = [1]
    for j in range(5):
        coeff = multiply(coeff,[1]+[0]*(2**j-1)+[1])
    check(360, coeff==[1]*32 and error(Q(1,2),7)==Q(1,128)
          and error(Q(1,2),15)==Q(1,32768), "with four it is 1/32768")


def character_examples(check):
    """Compare complete sign tables, double counts and finite group actions."""
    def sign(b,p):
        # Decide by testing actual roots, independently of the sign laws.
        return sum((y*y-b)%p==0 for y in range(p))-1
    check(361, [x*x%11 for x in range(1,6)] == [1,4,9,5,3]
          and roots(lambda x:x*x-3,11)==[5,6], "inputs 5 and 6 both square to 3")
    check(362, [sign(b,11) for b in (6,8,9,48,54)]==[-1,-1,1,1,-1],
          "48 leaves 4 and 54 leaves 10")
    check(363, math.factorial(6)%13 == 5 and 25%13 == 12
          and not roots(lambda x:x*x+1,19), "720 leaves 5 modulo 13")
    check(364, columns(5)==[1,1,2,2,1] and [1+sign(x**3-x,5) for x in range(5)]==columns(5),
          "1,1,2,2,1 for a total of 7")
    check(365, sum(sign(4*x+3,11) for x in range(11))==0
          and sum(sign(x*x,11) for x in range(11))==10, "total is 10")
    check(366, all(sum(sign(x*x-a,11) for x in range(11)) == (-1 if a else 10)
                   for a in range(11)), "11+11−1=21 pairs")
    corr = Counter(sign(x,11)*sign(x+4,11) for x in range(11))
    check(367, corr == {1:4, -1:5, 0:2}, "four are matches and five are opposites")
    check(368, sum(1+sign(x**7+3*x**3+2*x,19) for x in range(19))==19
          and sum(1+sign(x**3+x,5) for x in range(5))==3, "there are 19 affine solutions")
    check(369, [sum(columns(13,c)) for c in (1,2)] == [7,19]
          and [sum(columns(5,c)) for c in (1,2)]==[7,3], "26−7=19 affine points")
    check(370, sum(1+sign(x**9-4*x**5+6*x,31) for x in range(31))==31
          and sum(columns(5))==7, "The total is 31")

    triple = [7,-2,4]
    avg = [Q(sum(row),3) for row in zip(*(triple[i:]+triple[:i] for i in range(3)))]
    check(371, avg==[3,3,3] and [a-b for a,b in zip(triple,avg)]==[4,-5,1],
          "difference is (4,−5,1)")
    r, q = [[1,0],[0,-1]], [[1,3],[0,0]]
    check(372, mm(mm(r,q),r) == [[1,-3],[0,0]], "RQR sends (x,y) to (x−3y,0)")
    check(373, [(a,b) for a,b in product(range(2),repeat=2) if (a or b) and (a,b)==(b,a)]
          == [(1,1)], "diagonal through (1,1) is the only stable line")
    check(374, roots(lambda c: 2*c,2)==[0,1] and roots(lambda c: 2*c,5)==[0],
          "The equation is c=−c")
    j = [[0,-1],[1,0]]
    check(375, all(mv(j,[1,-z]) == [z,1] for z in (1j,-1j)), "(1,−i) and (1,i)")
    check(376, [dot([1,-1],v) for v in ([5,2],[2,5])] == [3,-3], "3 at (5,2) and −3")
    b, c = [[2,1],[0,3]], [[4,0],[1,-1]]
    diag = [mm(mm(b,[[int((i,j)==(x,y)) for j in range(2)] for i in range(2)]),c)[x][y]
            for x,y in product(range(2),repeat=2)]
    check(377, diag==[8,-2,12,-3] and sum(diag)==trace(b)*trace(c)==15, "(2+3)(4−1)=15")
    check(378, [Q(dot([7,-1],v),2) for v in ([1,1],[1,-1])]==[3,4], "3−4=−1")
    fixed = [sum(i==j for i,j in enumerate(perm)) for perm in permutations(range(3))]
    plane = [x-1 for x in fixed]
    check(379, Counter(plane)=={2:1,0:3,-1:2} and dot(plane,plane)==6
          and dot(fixed,fixed)==12, "(9+3+0)/6=2")
    cube = [x**3 for x in plane]
    characters = [[1]*6,[1 if n!=1 else -1 for n in fixed],plane]
    check(380, [Q(dot(cube,chi),6) for chi in characters]==[1,1,3]
          and dot([1,1,3],[1,1,2])==8, "1+1+3·2=8")



def polynomial_and_prime_examples(check):
    """Compute the two recurrences, then compare counts to independent product coefficients."""
    a = [[0,-3],[1,2]]
    check(381, mm(mm(a,a),a) == [[-6,-3],[1,-4]], "rows are (−6,−3) and (1,−4)")
    j = [[2,1],[0,2]]
    check(382, mv(mm(mm(j,j),j),[0,1]) == [12,8], "to (12,8)")
    companion = [[0,-5],[1,-2]]
    powers = [[[1,0],[0,1]]]
    for _ in range(4):
        powers.append(mm(powers[-1],companion))
    check(383, list(map(trace,powers)) == [2,-2,-6,22,-14], "2,−2,−6,22,−14")
    check(384, multiply([1,2,5],[1,-2,-1,12],4)==[1,0,0,0], "1−2T−T²+12T³")
    check(385, sum(2**i * 2**(3-i) for i in range(4)) == 32
          and trace(mm(mm(j,j),j))==16, "giving 32")
    check(386, multiply([1,0,7],[0,0,-14,0,98],5)==[0,0,-14,0,0], "0,−14,0,98")
    check(387, [counts(5,k) for k in [1,2,3]]==[8,32,104], "N₃=125+1−22=104")
    n1,n2,n3,n4 = (counts(5,k) for k in range(1,5))
    check(388, [(n2-n1)/2,(n3-n1)/3,(n4-n2)/4]==[12,32,152], "(640−32)/4=152")
    check(389, (series(3,6)[-1],counts(3,6))==(-27,784), "729+1+54=784")
    check(390, (series(11,2)[-1],counts(11,2),counts(11,4))==(-11,144,14400)
          and (counts(11,4)-counts(11,2))/4==3564, "(14400−144)/4=3564")

    def is_prime(n):
        return n>1 and all(n % d for d in range(2,math.isqrt(n)+1))
    check(391, 4*3*7*11*19-1==5*3511 and is_prime(3511) and 3511%4==3, "17555=5·3511")
    def singular(p, slope):
        return [(x,y) for x,y in product(range(p),repeat=2) if (y*y-x**3+slope*x)%p==0
                and (2*y)%p==0 and (slope-3*x*x)%p==0]
    check(392, singular(2,1)==[(1,0)] and all(not singular(p,1) for p in (3,5,7,11))
          and not singular(5,4), "The coefficient 3 vanishing is harmless")
    triples = [(x,y,0) for x,y in product(range(11),repeat=2) if (x or y) and x**3%11==0]
    normalized = {tuple(c * pow(y, -1, 11) % 11 for c in (x, y, z)) for x, y, z in triples}
    check(393, len(triples) == 10 and normalized == {(0, 1, 0)},
          "ten legal representatives and one projective point")
    check(394, Counter(columns(23))=={0:10,1:3,2:10} and ap(23)==0, "exactly ten columns have two heights")
    coeffs = eta_coefficients(127)
    check(395, [coeffs[k] for k in (1,5,9,13)]==[1,-2,-3,6], "b₁₃=6")
    check(396, all(not v for i,v in enumerate(coeffs) if i%4!=1)
          and (coeffs[103],coeffs[104])==(0,0), "forces b₁₀₃ and b₁₀₄ to vanish")
    check(397, ap(19)==coeffs[19]==0 and series(19,4)==[1,0,-19,0,361]
          and evaluate([1,0,19],Q(1,19))==Q(20,19), "1−19T²+361T⁴")
    check(398, series(23,2)[-1]==-23 and counts(23,2)==576
          and multiply([1,46,529],[1,-23])==[1,23,-529,-12167], "529+1+46=576")
    check(399, ap(5)==coeffs[5]==-2 and ap(13)==coeffs[13]==6
          and [(x**3-x)%13 for x in range(2,7)]==[6,11,8,3,2], "trace is 6 and the denominator 1−6T+13T²")
    # A finite regression suite for the two computations. The general proof is in lesson 400.
    family = [p for p in range(3,len(coeffs),4) if is_prime(p)]
    check(400, all(ap(p)==0==coeffs[p] and counts(p,2)==(p+1)**2 for p in family)
          and counts(43,1)==44 and series(43,2)==[1,0,-43], "21 pairs give 42 points")


class Reader(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.words = []
        self.feed(path.read_text(encoding="utf-8-sig"))
        self.text = "".join(self.words)

    def handle_data(self, data):
        self.words.append(data)


def verify():
    curriculum = Curriculum()
    curriculum.feed((ROOT / "curriculum.html").read_text(encoding="utf-8-sig"))
    findings = {}
    errors = []

    def check(n, witness, marker):
        if n in findings:
            raise ValueError(f"Repeated check for {n}")
        name = curriculum.lessons[n-1]
        if not witness:
            errors.append(f"{n}: worked example failed in {name}")
        if marker not in Reader(ROOT / name).text:
            errors.append(f"{n}: page no longer states {marker!r} in {name}")
        findings[n] = marker

    foundations(check)
    arithmetic(check)
    precision_and_waves(check)
    actions_and_places(check)
    covers_and_costs(check)
    tensor_methods(check)
    networks_and_varieties(check)
    homology_and_local_data(check)
    proof_tools(check)
    chart_and_limit_examples(check)
    character_examples(check)
    polynomial_and_prime_examples(check)
    missing = set(range(1, 401)) - findings.keys()
    if missing:
        errors.append(f"No check for {sorted(missing)}")
    if errors:
        raise ValueError("\n".join(errors))
    return findings


if __name__ == "__main__":
    print(f"{len(verify())} worked examples checked against the lesson text.")
