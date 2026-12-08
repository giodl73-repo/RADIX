"""Render ROOT-96's private, exact two-field unit-orbit comparison."""

from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output/pdf/root-q3-q5-unit-orbit-comparison.pdf"
INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#52616b")
RED = colors.HexColor("#a32921")
BLUE = colors.HexColor("#2f5d7c")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
WASH = colors.HexColor("#d8e7e1")
LINE = colors.HexColor("#aab5b0")


def q3(a, b):
    return a * a - 3 * b * b


def q5(a, b):
    return a * a + a * b - b * b


def mat3(a, b):
    return ((a, 3 * b), (b, a))


def mat5(a, b):
    return ((a, b), (b, a + b))


def positive_radical(p, q, d):
    """Exact sign test for p+q*sqrt(d), with nonsquare positive d."""
    if p >= 0 and q >= 0:
        return p != 0 or q != 0
    if p <= 0 and q <= 0:
        return False
    if p > 0:
        return p * p > d * q * q
    return d * q * q > p * p


def check_rows():
    assert q3(2, 1) == 1 and mat3(2, 1) == ((2, 3), (1, 2))
    assert q3(11, 6) == q3(16, 9) == 13
    assert q5(0, 1) == -1 and mat5(0, 1) == ((0, 1), (1, 1))
    assert q5(1, 1) == 1 and mat5(1, 1) == ((1, 1), (1, 2))
    assert q5(4, 5) == q5(5, 7) == 11
    assert q5(2, 2) == 4
    for a, b in ((11, 6), (16, 9)):
        assert positive_radical(a - 13, b, 3)
        assert positive_radical(26 - a, 13 - b, 3)
    for a, b in ((4, 5), (5, 7)):
        assert positive_radical(2 * a + b - 22, b, 5)
        assert positive_radical(33 - 2 * a - b, 11 - b, 5)
    assert positive_radical(2 * 2 + 2 - 8, 2, 5)
    assert positive_radical(12 - 2 * 2 - 2, 4 - 2, 5)
    assert q3(9, 4) != 1 and 9 * 9 - 5 * 4 * 4 == 1
    assert ((9, 20), (4, 9)) == ((9, 5 * 4), (4, 9))
    # Visible a+b sqrt(5) has full coordinates (a-b,2b).
    for a in range(-5, 6):
        for b in range(-5, 6):
            assert a * a - 5 * b * b == q5(a - b, 2 * b)
    # epsilon_5 cycles nonzero mod-2 vectors; the even-b state is unique.
    cycle = [(1, 0), (1, 1), (0, 1)]
    assert [(a + b) % 2 for a, b in cycle] == [1, 0, 1]
    assert [((a + b) % 2, (a + 2 * b) % 2) for a, b in cycle] == cycle[1:] + cycle[:1]


def txt(c, value, x, y, size=9, bold=False, color=INK):
    c.setFillColor(color)
    c.setFont("Helvetica-Bold" if bold else "Helvetica", size)
    c.drawString(x, y, value)


def card(c, x, top, width, height, title, rows, fill=CARD, size=9, leading=15):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.roundRect(x, top - height, width, height, 6, fill=1, stroke=1)
    txt(c, title, x + 11, top - 21, 10, True)
    y = top - 42
    for row in rows:
        txt(c, row, x + 11, y, size)
        y -= leading
    assert y >= top - height - 9, (title, y, top - height)


def frame(c, title, page):
    c.setFillColor(PAPER)
    c.rect(0, 0, 612, 792, fill=1, stroke=0)
    txt(c, "ROOT | Algebraic Worlds", 36, 747, 20, True)
    txt(c, title, 36, 719, 13, True, RED)
    c.setFont("Helvetica", 8.2)
    c.setFillColor(MUTED)
    c.drawRightString(576, 747, "PRIVATE research sample - no public release")
    c.drawRightString(576, 36, f"ROOT-96 | page {page} / 2")


def page_one(c):
    frame(c, "Same question, different integer worlds", 1)
    card(c, 36, 690, 260, 107, "Q(sqrt(3)) | one integer lattice", (
        "O = Z[sqrt(3)] = visible order",
        "z=a+b sqrt(3); N(z)=a^2-3b^2",
        "All coordinates a,b are integers.",
        "No half-integral enlargement.",
    ), WASH)
    card(c, 316, 690, 260, 107, "Q(sqrt(5)) | two integer lattices", (
        "O = Z[phi], phi=(1+sqrt(5))/2",
        "A = Z[sqrt(5)] is the visible order.",
        "In z=a+b phi, A means even b.",
        "N(z)=a^2+ab-b^2.",
    ), WASH)
    card(c, 36, 570, 260, 143, "Complete units in O", (
        "epsilon_3 = 2+sqrt(3), N=+1",
        "units(O) = {+/- epsilon_3^n : n in Z}",
        "Every unit has norm +1.",
        "A_3 = [[2,3],[1,2]], det=+1",
        "No norm -1 unit: a^2=2 mod 3",
        "has no solution.",
    ))
    card(c, 316, 570, 260, 143, "Complete units in full O", (
        "phi has norm -1; units(O)={+/-phi^n}.",
        "epsilon_5=phi^2=1+phi, N=+1",
        "A_5=[[1,1],[1,2]], det=+1",
        "phi matrix [[0,1],[1,1]], det=-1",
        "Norm-one units: +/-epsilon_5^n.",
        "All matrices use basis (1,phi).",
    ))
    card(c, 36, 413, 540, 75, "What multiplication does to a norm target M", (
        "A norm +1 unit preserves S_M={z in O : N(z)=M}.",
        "Q(sqrt(3)): no sign-changing unit.   Q(sqrt(5)): phi maps S_M <-> S_-M.",
    ), WASH, size=9.1)
    card(c, 36, 324, 540, 107, "The visible Q(sqrt(5)) order has fewer units", (
        "units(A)={+/-phi^(3n)}={+/-(2+sqrt(5))^n}.",
        "Visible norm-one generator nu=phi^6=9+4sqrt(5).",
        "In basis (1,sqrt(5)), its matrix is [[9,20],[4,9]].",
        "This norm-one subgroup has index 3 in the full norm-one group.",
    ))
    card(c, 36, 201, 540, 116, "Scope and source gate", (
        "Only norm-one units act within a fixed nonzero S_M; phi swaps signs.",
        "Proofs: ROOT-92/93/94/95 drafts; source map: ROOT-96 sources.md.",
        "Conrad Pell I/II provide independent background, not release approval.",
        "Human mathematical review, final rights/citations, and portfolio approval open.",
        "No factorization, symbolic, or biological claim.",
    ), size=8.5, leading=14)
    c.showPage()


def page_two(c):
    frame(c, "Finite orbit seeds and the visible/full split", 2)
    card(c, 36, 690, 260, 153, "Q(sqrt(3)) | full = visible", (
        "For M != 0, m=|M|:",
        "one seed per norm-one unit orbit",
        "in [m, m epsilon_3).",
        "Search |b|<2m; test a^2=3b^2+M.",
        "M=13: (11,6), (16,9): two orbits.",
        "M=-1 and M=2: empty.",
        "Pairs use basis (1,sqrt(3)).",
    ), WASH, size=8.8)
    card(c, 316, 690, 260, 153, "Q(sqrt(5)) | full O=Z[phi]", (
        "For M != 0, m=|M|:",
        "one seed per norm-one unit orbit",
        "in [m, m epsilon_5).",
        "Search |b|<2m; test",
        "(2a+b)^2=5b^2+4M.",
        "M=11: (4,5), (5,7): two orbits.",
        "Pairs use basis (1,phi).",
    ), WASH, size=8.8)
    card(c, 36, 521, 540, 122, "Q(sqrt(5)) | one full orbit can split in the visible order", (
        "M odd: each nonempty full orbit meets A in ONE visible-unit orbit.",
        "M divisible by 4, nonzero: each full orbit yields THREE visible orbits.",
        "M=4: the one full seed 2 epsilon_5 gives three visible orbits.",
        "M=2 mod 4: no solutions in either order (a parity obstruction).",
        "These counts use norm-one units; phi itself changes M to -M.",
    ), size=9)
    card(c, 36, 383, 540, 99, "Read the quantifiers", (
        "The half-open intervals classify any nonempty fixed-M orbit, not all M.",
        "The displayed M=13 and M=11 rows are two-orbit witnesses only.",
        "For M=0 in either field, S_0={0}: one fixed orbit; no positive interval.",
        "The finite bound counts trial coefficients, not bit complexity.",
    ), WASH, size=8.9)
    card(c, 36, 268, 540, 168, "Proof, source, and private-use boundary", (
        "ROOT-92: full Q(sqrt(5)) units. ROOT-93: full norm-M seeds.",
        "ROOT-94: parity and visible/full crosswalk.",
        "ROOT-95: Q(sqrt(3)) units, finite seeds, and empty cases.",
        "ROOT-96 sources.md maps Conrad Pell I/II and local proofs.",
        "The comparison is an original private teaching/research rendering.",
        "Independent mathematical review is still open.",
        "Final citations/rights and portfolio visibility approval are open.",
        "No public release, factorization, symbolic, or biological claim.",
    ), size=8.7, leading=15)
    c.showPage()


def main():
    check_rows()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    c.setTitle("ROOT-96: Q(sqrt(3)) and Q(sqrt(5)) unit-orbit comparison")
    page_one(c)
    page_two(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    main()
