from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-negative-pell-period-parity-brief.pdf"


INK = colors.HexColor("#1d252c")
MUTED = colors.HexColor("#51606a")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BROWN = colors.HexColor("#7a4b20")
BLUE = colors.HexColor("#2f5d7c")


def draw_wrapped(c, text, x, y, width, size=9.0, leading=11, font="Helvetica", color=INK):
    c.setFont(font, size)
    c.setFillColor(color)
    words = text.split()
    line = []
    line_width = 0
    space = c.stringWidth(" ", font, size)
    for word in words:
        word_width = c.stringWidth(word, font, size)
        if line and line_width + space + word_width > width:
            c.drawString(x, y, " ".join(line))
            y -= leading
            line = [word]
            line_width = word_width
        else:
            if line:
                line_width += space
            line.append(word)
            line_width += word_width
    if line:
        c.drawString(x, y, " ".join(line))
        y -= leading
    return y


def bullet(c, text, x, y, width, size=8.5):
    c.setFillColor(RED)
    c.circle(x + 3, y + 3, 2, fill=1, stroke=0)
    return draw_wrapped(c, text, x + 12, y, width - 12, size=size, leading=10.3)


def header(c, title, subtitle, page_num):
    page_w, page_h = letter
    margin = 0.5 * inch
    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 21)
    c.drawString(margin, page_h - margin, "ROOT Algebraic Worlds Brief")
    c.setFont("Helvetica-Bold", 13.5)
    c.setFillColor(RED)
    c.drawString(margin, page_h - margin - 24, title)
    c.setFont("Helvetica", 8.2)
    c.setFillColor(MUTED)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Negative Pell period parity")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Private rendered proof sample")
    c.drawRightString(page_w - margin, 32, f"page {page_num}")
    c.drawString(margin, 32, subtitle)
    return margin, page_w, page_h


def label_box(c, x, y, width, height, title, body, fill=CARD):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.setLineWidth(0.8)
    c.roundRect(x, y - height, width, height, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9.2)
    c.setFillColor(INK)
    c.drawString(x + 10, y - 17, title)
    draw_wrapped(c, body, x + 10, y - 32, width - 20, size=7.8, leading=9.5)


def arrow(c, x1, y1, x2, y2, color=BLUE):
    c.setStrokeColor(color)
    c.setLineWidth(1.5)
    c.line(x1, y1, x2, y2)
    dx = x2 - x1
    dy = y2 - y1
    length = max((dx * dx + dy * dy) ** 0.5, 1)
    ux = dx / length
    uy = dy / length
    left_x = x2 - 8 * ux - 4 * uy
    left_y = y2 - 8 * uy + 4 * ux
    right_x = x2 - 8 * ux + 4 * uy
    right_y = y2 - 8 * uy - 4 * ux
    c.setFillColor(color)
    c.line(x2, y2, left_x, left_y)
    c.line(x2, y2, right_x, right_y)


def proof_flow(c, x, y):
    box_w = 160
    box_h = 54
    gap = 22
    label_box(c, x, y, box_w, box_h, "1. Period endpoint", "Q_L = 1 and the norm identity gives endpoint norm (-1)^L.", GREEN)
    label_box(c, x + box_w + gap, y, box_w, box_h, "2. Odd period", "If L is odd, the endpoint convergent solves x^2 - D y^2 = -1.", CARD)
    arrow(c, x + box_w, y - 27, x + box_w + gap, y - 27)
    y2 = y - 86
    label_box(c, x, y2, box_w, box_h, "3. Negative solution", "Legendre pulls any positive negative-Pell solution into the convergents.", CARD)
    label_box(c, x + box_w + gap, y2, box_w, box_h, "4. Return", "The norm identity forces Q_(n+1) = 1 at an odd index.", GREEN)
    label_box(c, x + 2 * (box_w + gap), y2, box_w, box_h, "5. Odd period", "Reduced-state return proof gives L | (n+1), so L is odd.", CARD)
    arrow(c, x + box_w, y2 - 27, x + box_w + gap, y2 - 27)
    arrow(c, x + 2 * box_w + gap, y2 - 27, x + 2 * (box_w + gap), y2 - 27)


def claim_table(c, x, y, width):
    headers = ["Claim", "Status", "ROOT Support"]
    rows = [
        ("Negative Pell solvable iff L odd", "theorem", "ROOT-59 through ROOT-70"),
        ("Mollin/Srinivasan support", "checked source", "peer-reviewed article"),
        ("Olds and Mollin textbook text", "unchecked", "cross-check targets only"),
        ("Rendered output", "current PDF", "ROOT-72 artifact decision"),
    ]
    col_widths = [width * 0.36, width * 0.24, width * 0.40]
    row_h = 21
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.6)
    c.setFillColor(INK)
    cx = x
    for idx, header_text in enumerate(headers):
        c.drawString(cx + 5, y - 14, header_text)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.0)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 7, cell)
            cx += col_widths[idx]


def page_theorem(c):
    margin, page_w, page_h = header(c, "Theorem: Negative Pell Period Parity", "ROOT - theorem packet with proof map and source custody", 1)
    left = margin
    right = page_w * 0.55
    top = page_h - margin - 63

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, top, "The question")
    y = draw_wrapped(
        c,
        "For which nonsquare D does x^2 - D y^2 = -1 have integer solutions? ROOT answers through the continued fraction of sqrt(D).",
        left,
        top - 17,
        260,
        size=9.0,
        leading=11.2,
    )
    y -= 5
    for text in [
        "Write sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)].",
        "Count L as the full repeated block, including the closing 2a0.",
        "Then negative Pell is solvable exactly when L is odd.",
    ]:
        y = bullet(c, text, left, y, 260)

    label_box(
        c,
        right,
        top,
        255,
        86,
        "Theorem",
        "Let D be a positive nonsquare integer. In ROOT's full-block convention, x^2 - D y^2 = -1 has integer solutions if and only if the period length L of sqrt(D) is odd.",
        GREEN,
    )
    label_box(
        c,
        right,
        top - 108,
        255,
        66,
        "Example",
        "sqrt(2) = [1; overline(2)] has L = 1, and 1^2 - 2*1^2 = -1. For sqrt(14), the period is even, so the negative branch is absent.",
        CARD,
    )

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, 425, "Proof map")
    proof_flow(c, left, 405)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 198, "Publication boundaries")
    claim_table(c, left, 182, page_w - 2 * margin)

    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.roundRect(left, 76, page_w - 2 * margin, 48, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9)
    c.setFillColor(BROWN)
    c.drawString(left + 12, 106, "ROOT boundary")
    draw_wrapped(
        c,
        "This brief makes a mathematical theorem claim only. It makes no symbolic, mystical, biological, medical, fertility, pregnancy, embryology, or developmental claim.",
        left + 12,
        91,
        page_w - 2 * margin - 24,
        size=7.7,
        leading=9.2,
    )
    c.showPage()


def page_appendix(c):
    margin, page_w, page_h = header(c, "Appendix Map And Attribution", "ROOT - proof-complete, render-first PDF", 2)
    left = margin
    top = page_h - margin - 63
    width = page_w - 2 * margin

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, top, "ROOT proof ladder")
    y = top - 18
    for text in [
        "ROOT-59: a negative Pell solution is a continued-fraction convergent.",
        "ROOT-60: a negative-norm convergent forces Q_(n+1) = 1 at an odd index.",
        "ROOT-69: recurrence, determinant, and norm identities are proved in ROOT notation.",
        "ROOT-70: reduced-state return proves Q_k = 1 -> L divides k.",
        "Together: negative solution -> L divides an odd integer -> L is odd.",
    ]:
        y = bullet(c, text, left, y, width * 0.55, size=8.4)

    label_box(
        c,
        left + width * 0.60,
        top,
        width * 0.40,
        88,
        "Central identity",
        "A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1). This links continued-fraction convergents to Pell-style norms.",
        GREEN,
    )
    label_box(
        c,
        left + width * 0.60,
        top - 108,
        width * 0.40,
        88,
        "Return identity",
        "In reduced square-root states, Q_k = 1 forces (P_k,Q_k) = (a0,1), the closing 2a0 state. Therefore L divides k.",
        CARD,
    )

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, 410, "Primary checked source")
    y = draw_wrapped(
        c,
        "R. A. Mollin and A. Srinivasan, Pell Equations: Non-Principal Lagrange Criteria and Central Norms, Canadian Mathematical Bulletin 55(4), 2012, 774-782. DOI: 10.4153/CMB-2011-118-9.",
        left,
        392,
        width,
        size=8.3,
        leading=10,
    )

    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, y - 8, "Supporting checks")
    y -= 26
    for text in [
        "Bosma and Kraaikamp, Continued Fractions, Nijmegen course notes, 2012-2013.",
        "Eric W. Weisstein, Pell Equation, MathWorld.",
        "Bruce Ikenaga, The Fermat-Pell Equation, Millersville University.",
    ]:
        y = bullet(c, text, left, y, width, size=8.2)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, y - 8, "Unchecked cross-check targets")
    y -= 26
    for text in [
        "R. A. Mollin, Fundamental Number Theory with Applications, second edition, Corollary 5.7, page 236.",
        "C. D. Olds, Continued Fractions, Anneli Lax New Mathematical Library 9.",
    ]:
        y = bullet(c, text, left, y, width, size=8.2)

    c.setFillColor(CARD)
    c.setStrokeColor(LINE)
    c.roundRect(left, 88, width, 70, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9.2)
    c.setFillColor(INK)
    c.drawString(left + 12, 137, "Validation posture")
    draw_wrapped(
        c,
        "This is ROOT's first negative Pell rendered artifact. Visual QA is complete; PROOF integration remains a later formal publication-bundle step.",
        left + 12,
        121,
        width - 24,
        size=8,
        leading=9.5,
    )
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_theorem(c)
    page_appendix(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
