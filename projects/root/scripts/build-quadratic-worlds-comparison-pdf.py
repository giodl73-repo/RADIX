"""Render ROOT-91's private two-page quadratic-worlds comparison."""

from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output/pdf/root-quadratic-worlds-comparison.pdf"
INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#52616b")
RED = colors.HexColor("#a32921")
BLUE = colors.HexColor("#2f5d7c")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
WASH = colors.HexColor("#d8e7e1")
LINE = colors.HexColor("#aab5b0")


def norm_visible(d, a, b):
    return a * a - d * b * b


def norm_full(d, x, y):
    k = (1 - d) // 4
    return x * x + x * y + k * y * y


def matrix_visible(d, a, b):
    return ((a, d * b), (b, a))


def matrix_full(d, r, s):
    k = (1 - d) // 4
    return ((r, -k * s), (s, r + s))


def check_rows():
    assert norm_visible(5, 9, 4) == norm_full(5, 5, 8) == 1
    assert matrix_visible(5, 9, 4) == ((9, 20), (4, 9))
    assert matrix_full(5, 5, 8) == ((5, 8), (8, 13))
    assert norm_full(5, 0, 1) == -1
    assert matrix_full(5, 0, 1) == ((0, 1), (1, 1))
    assert norm_full(-3, 0, 1) == 1
    assert matrix_full(-3, 0, 1) == ((0, -1), (1, 1))
    # Visible coordinates (a,b) -> full coordinates (a-b,2b).
    for a in range(-4, 5):
        for b in range(-4, 5):
            assert norm_visible(5, a, b) == norm_full(5, a - b, 2 * b)


def txt(c, value, x, y, size=9, bold=False, color=INK):
    c.setFillColor(color)
    c.setFont("Helvetica-Bold" if bold else "Helvetica", size)
    c.drawString(x, y, value)


def lines(c, values, x, y, size=8.6, leading=13, color=INK):
    for value in values:
        txt(c, value, x, y, size=size, color=color)
        y -= leading


def box(c, x, top, w, h, title, body, fill=CARD, size=8.5):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.roundRect(x, top - h, w, h, 6, fill=1, stroke=1)
    txt(c, title, x + 11, top - 20, 10, True)
    lines(c, body, x + 11, top - 39, size=size, leading=13)


def frame(c, title, subtitle, page):
    c.setFillColor(PAPER)
    c.rect(0, 0, 612, 792, fill=1, stroke=0)
    txt(c, "ROOT | Algebraic Worlds", 36, 747, 20, True)
    txt(c, title, 36, 719, 13, True, RED)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 8)
    c.drawRightString(576, 747, "Private research sample - not a public release")
    c.drawRightString(576, 36, f"page {page} / 2")
    txt(c, subtitle, 36, 36, 8, color=MUTED)


def page_one(c):
    frame(c, "Three layers, two integer lattices", "ROOT-91 | ROOT-87/88/89 comparison", 1)
    box(c, 36, 690, 540, 68, "1  Field: Q(sqrt(d))", (
        "a+b sqrt(d), with rational a,b and squarefree d not 0 or 1.",
        "Conjugation gives N(a+b sqrt(d)) = a^2 - d b^2; nonzero elements invert.",
    ))
    box(c, 36, 613, 540, 68, "2  Visible order: Z[sqrt(D)]", (
        "Integer a,b; ROOT-87 uses positive squarefree D > 1 for Pell-style rows.",
        "It is a subring of the field. Norm-one units preserve each fixed M set.",
    ), WASH)
    box(c, 36, 536, 540, 69, "3  Full integer ring: O_K", (
        "d = 2 or 3 mod 4: O_K = Z[sqrt(d)] (the visible order is full).",
        "d = 1 mod 4: O_K = Z[omega], omega=(1+sqrt(d))/2.",
    ))

    txt(c, "d = 5: R is strictly smaller than O_K (both inside K)", 36, 442, 10.8, True, BLUE)
    box(c, 36, 421, 251, 263, "Coordinate translation", (
        "omega=(1+sqrt(5))/2",
        "a+b sqrt(5) = (a-b)+2b omega",
        "so x=a-b and y=2b.",
        "",
        "All integer (x,y) are in O_K.",
        "Even-y rows: visible Z[sqrt(5)].",
        "Odd-y rows: full ring only.",
        "",
        "(0,1) is omega: integral, but not",
        "in the visible order.",
        "",
        "Grid plots coefficients, not lengths",
        "or a complete norm orbit.",
    ), size=8.4)

    x0, y0, dx, dy = 352, 190, 38, 41
    txt(c, "Full-ring integer pairs (x,y)", 308, 400, 10, True)
    txt(c, "filled = even y / visible", 311, 383, 8.2, color=BLUE)
    txt(c, "open = odd y / full only", 311, 369, 8.2, color=RED)
    for y in range(-2, 3):
        py = y0 + (y + 2) * dy
        if y % 2 == 0:
            c.setFillColor(WASH)
            c.rect(337, py - 13, 223, 26, fill=1, stroke=0)
        label = f"y={y:+d}"
        txt(c, label, 307, py - 3, 8.2, True)
        for x in range(-2, 3):
            px = x0 + (x + 2) * dx
            c.setStrokeColor(BLUE if y % 2 == 0 else RED)
            c.setFillColor(BLUE if y % 2 == 0 else CARD)
            c.circle(px, py, 5.2, stroke=1, fill=1)
        if y == 1:
            omega_x = x0 + 2 * dx
            c.setStrokeColor(RED)
            c.line(omega_x, py + 6, omega_x, py + 13)
            txt(c, "omega (0,1)", omega_x - 30, py + 17, 7.3, True, RED)
    for x in range(-2, 3):
        txt(c, str(x), x0 + (x + 2) * dx - 3, 166, 8, color=MUTED)
    txt(c, "x", 549, 166, 8.3, True)
    box(c, 306, 139, 270, 62, "Read the grid", (
        "The full ring includes every plotted dot.",
        "Only the filled even-y rows belong to R.",
    ), size=8.2)
    c.showPage()


def page_two(c):
    frame(c, "Unit actions depend on the basis", "ROOT-91 | exact matrices, source map, and claim boundary", 2)
    box(c, 36, 687, 260, 125, "Visible basis: 1, sqrt(D)", (
        "u=a+b sqrt(D), a,b integers",
        "A = [[a, D b], [b, a]]",
        "det(A) = a^2 - D b^2 = N(u)",
        "ROOT-87: N(u)=+1 fixes each M set.",
        "Scope: positive squarefree D > 1.",
    ), size=8.2)
    box(c, 316, 687, 260, 125, "Full basis: 1, omega", (
        "omega=(1+sqrt(d))/2; k=(1-d)/4",
        "u=r+s omega, d=1 mod 4",
        "A = [[r, -k s], [s, r+s]]",
        "det(A) = r^2+r s+k s^2 = N(u)",
        "ROOT-89: N(u)=+/-1 is invertible.",
    ), WASH, size=8.2)

    box(c, 36, 548, 540, 65, "Branch effect - a bijection, not orbit completeness", (
        "N(u)=+1: M -> M.       N(u)=-1: M -> -M.",
        "Empty sets are allowed; no seed or single-orbit claim follows.",
    ), size=9)

    box(c, 36, 468, 540, 103, "One d=5 unit, two coordinate descriptions", (
        "9+4sqrt(5) = 5+8omega; both have norm +1.",
        "Visible A = [[9,20],[4,9]]; full A = [[5,8],[8,13]].",
        "The basis map B=[[1,-1],[0,2]] gives A_full = B A_visible B^-1.",
        "But omega itself is full-ring only: N(omega)=-1, so it swaps M and -M.",
    ), WASH, size=8.6)

    box(c, 36, 351, 540, 65, "Imaginary contrast: d=-3", (
        "omega=(1+sqrt(-3))/2 has norm +1; A=[[0,-1],[1,1]].",
        "Its multiplicative order is six: a finite cycle, not a Pell ladder.",
    ), size=8.6)

    box(c, 36, 270, 540, 91, "Proof and source custody", (
        "ROOT-87: field norm + visible order. ROOT-88: full ring. ROOT-89: full action.",
        "ROOT-90: source-custody.md and the three-layer reader map.",
        "Conrad Theorems 3.4, 3.9; Chen Propositions 3.10, 3.13.",
        "Full URLs and claim mapping are in ROOT-90 source-custody.md.",
    ), size=8.2)

    box(c, 36, 164, 540, 79, "Private-use gate", (
        "No fundamental-unit, all-orbit, factorization, biological, or symbolic claim.",
        "Final citations, rights, independent proof review, and portfolio approval",
        "remain open before any external circulation.",
    ), WASH, size=8.5)
    c.showPage()


def build():
    check_rows()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    pdf = canvas.Canvas(str(OUT), pagesize=letter)
    pdf.setTitle("ROOT Quadratic Worlds Comparison")
    pdf.setAuthor("ROOT private research")
    page_one(pdf)
    page_two(pdf)
    pdf.save()
    print(OUT)


if __name__ == "__main__":
    build()
