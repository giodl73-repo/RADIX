"""Render ROOT-85's private, reproducible continued-fraction comparison."""

from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output/pdf/root-continued-fractions-comparison.pdf"
INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#56646f")
RED = colors.HexColor("#b42318")
BLUE = colors.HexColor("#2f5d7c")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")

CASES = (
    (2, 1, (2,), ((1, 1, -1), (3, 2, 1), (7, 5, -1), (17, 12, 1))),
    (3, 1, (1, 2), ((1, 1, -2), (2, 1, 1), (5, 3, -2), (7, 4, 1))),
    (5, 2, (4,), ((2, 1, -1), (9, 4, 1), (38, 17, -1), (161, 72, 1))),
)


def rows_for(d, a0, period, expected):
    """Compute rather than copy the displayed convergents and norm values."""
    p_prev2, p_prev1 = 0, 1
    q_prev2, q_prev1 = 1, 0
    rows = []
    for index in range(len(expected)):
        a = a0 if index == 0 else period[(index - 1) % len(period)]
        p = a * p_prev1 + p_prev2
        q = a * q_prev1 + q_prev2
        rows.append((p, q, p * p - d * q * q))
        p_prev2, p_prev1 = p_prev1, p
        q_prev2, q_prev1 = q_prev1, q
    assert tuple(rows) == expected, f"ROOT-{d} comparison disagrees with source rows"
    return rows


def text(c, value, x, y, size=9, bold=False, color=INK):
    c.setFillColor(color)
    c.setFont("Helvetica-Bold" if bold else "Helvetica", size)
    c.drawString(x, y, value)


def lines(c, values, x, y, size=8.4, leading=12, color=INK):
    for value in values:
        text(c, value, x, y, size=size, color=color)
        y -= leading
    return y


def frame(c, title, subtitle, page):
    c.setFillColor(PAPER)
    c.rect(0, 0, 612, 792, fill=1, stroke=0)
    text(c, "ROOT | Algebraic Worlds", 36, 747, 20, True)
    text(c, title, 36, 720, 13, True, RED)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 8)
    c.drawRightString(576, 747, "Private research sample - not a public release")
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 8)
    c.drawRightString(576, 36, f"page {page} / 2")
    text(c, subtitle, 36, 36, 8, color=MUTED)


def card(c, x, y, w, h, title, body, fill=CARD):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.roundRect(x, y - h, w, h, 6, fill=1, stroke=1)
    text(c, title, x + 11, y - 19, 10, True)
    lines(c, body, x + 11, y - 36, 8.4, 12)


def first_page(c):
    frame(c, "Three square roots, three exact cycles", "ROOT-85 | first four convergents; norm = p^2 - Dq^2", 1)
    lines(c, (
        "Each row starts with an exact root, not a decimal pattern.",
        "The bar marks the shortest repeating block after the integer part a0.",
    ), 36, 681, 9.3, 14)
    patterns = (
        ("sqrt(2)", "[1; overline(2)]", "period 1"),
        ("sqrt(3)", "[1; overline(1, 2)]", "period 2"),
        ("sqrt(5)", "[2; overline(4)]", "period 1"),
    )
    for index, (name, cf, period) in enumerate(patterns):
        x = 36 + index * 184
        card(c, x, 635, 172, 76, name, (cf, period), GREEN if index == 1 else CARD)

    text(c, "Convergents and exact norms", 36, 525, 11, True)
    text(c, "p/q is built by recurrence; N = p^2 - Dq^2 is integer arithmetic.", 36, 507, 8.5, color=MUTED)
    for index, (d, a0, period, expected) in enumerate(CASES):
        rows = rows_for(d, a0, period, expected)
        y = 477 - index * 116
        c.setFillColor(GREEN)
        c.rect(36, y - 23, 540, 23, fill=1, stroke=0)
        text(c, f"sqrt({d})", 46, y - 16, 9.2, True)
        for col, label in enumerate(("1st", "2nd", "3rd", "4th")):
            text(c, label, 151 + col * 100, y - 16, 8, True)
        for row_index, (p, q, norm) in enumerate(rows):
            x = 151 + row_index * 100
            text(c, f"{p}/{q}", x, y - 43, 10, True, BLUE)
            text(c, f"N = {norm:+d}", x, y - 61, 8, color=MUTED)
        c.setStrokeColor(LINE)
        c.line(36, y - 83, 576, y - 83)

    card(c, 36, 121, 540, 55, "What differs", (
        "sqrt(3) has an even period and norms -2, +1 here; sqrt(2) and sqrt(5)",
        "have one-term periods and norms -1, +1 in these four rows.",
    ))
    c.showPage()


def second_page(c):
    frame(c, "How to read the comparison", "ROOT-85 | proof map, sources, and release boundary", 2)
    card(c, 36, 680, 540, 98, "Exact recurrence", (
        "For a0, a1, ...: p[-2]=0, p[-1]=1; q[-2]=1, q[-1]=0.",
        "Then p[n]=a[n]p[n-1]+p[n-2] and q[n]=a[n]q[n-1]+q[n-2].",
        "The table computes p[n]/q[n] and p[n]^2-Dq[n]^2 directly.",
        "It does not claim that every convergent has norm +1 or -1.",
    ), GREEN)
    text(c, "Proof and source map", 36, 548, 11, True)
    proof = (
        ("ROOT-38, 40, 41", "Exact cycles and comparison for D = 2, 3, 5."),
        ("ROOT-44", "Convergent norm table and Pell boundary."),
        ("ROOT-83, 84", "Forward square-root periodicity proof and source custody."),
    )
    y = 522
    for label, body in proof:
        text(c, label, 44, y, 9, True, BLUE)
        text(c, body, 153, y, 8.4)
        y -= 32
    card(c, 36, 417, 540, 79, "Claim boundary", (
        "The three cycles are exact examples. ROOT-83 proves that nonsquare integer",
        "square roots have eventually periodic continued fractions. This sheet does not",
        "prove the full Lagrange equivalence or a best-approximation theorem.",
    ))
    text(c, "Checked mathematical references", 36, 305, 11, True)
    lines(c, (
        "Bruce Ikenaga, Periodic Continued Fractions, Millersville University.",
        "Gautam G. Krishnan, Continued Fractions, Cornell University.",
        "Nimbran and Levrie, Patterns in Continued Fractions of Square Roots, JIS 26 (2023).",
    ), 44, 282, 8.2, 15)
    text(c, "Full URLs and claim mapping: ROOT-84 sources.md.", 44, 226, 8.1, color=MUTED)
    card(c, 36, 199, 540, 91, "Private-use gate", (
        "This is a private rendered teaching sample. Public circulation remains gated by",
        "proof polish, final citations, rights/licensing review, and portfolio approval.",
        "No biological, medical, mystical, or symbolic claim is made.",
    ), GREEN)
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    pdf = canvas.Canvas(str(OUT), pagesize=letter)
    pdf.setTitle("ROOT Continued Fractions Comparison")
    first_page(pdf)
    second_page(pdf)
    pdf.save()
    print(OUT)


if __name__ == "__main__":
    build()
