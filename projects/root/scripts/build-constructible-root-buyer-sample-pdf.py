from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-constructible-root-buyer-sample.pdf"


INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#56646f")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BLUE = colors.HexColor("#2f5d7c")
BROWN = colors.HexColor("#7a4b20")


def wrap(c, text, x, y, width, size=8.8, leading=10.8, font="Helvetica", color=INK):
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


def bullet(c, text, x, y, width, size=8.2):
    c.setFillColor(RED)
    c.circle(x + 3, y + 3, 2, fill=1, stroke=0)
    return wrap(c, text, x + 12, y, width - 12, size=size, leading=9.8)


def header(c, title, subtitle, page_num):
    page_w, page_h = letter
    margin = 37.5
    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 22)
    c.drawString(margin, page_h - margin, "ROOT Constructible Roots")
    c.setFillColor(RED)
    c.setFont("Helvetica-Bold", 14)
    c.drawString(margin, page_h - margin - 25, title)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 8.3)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Buyer-facing proof sample")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Geometry, algebra, and source custody")
    c.drawString(margin, 33, subtitle)
    c.drawRightString(page_w - margin, 33, f"page {page_num}")
    return margin, page_w, page_h


def box(c, x, y, width, height, title, body, fill=CARD):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.setLineWidth(0.8)
    c.roundRect(x, y - height, width, height, 6, fill=1, stroke=1)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 9.2)
    c.drawString(x + 10, y - 17, title)
    wrap(c, body, x + 10, y - 32, width - 20, size=7.7, leading=9.3)


def square_diagonal(c, x, y, size, label):
    c.setStrokeColor(BLUE)
    c.setLineWidth(1.1)
    c.rect(x, y - size, size, size, fill=0, stroke=1)
    c.setStrokeColor(RED)
    c.setLineWidth(1.4)
    c.line(x, y, x + size, y - size)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 6.9)
    c.drawCentredString(x + size / 2, y - size - 11, label)


def cube_obstruction(c, x, y, width):
    box(c, x, y, width, 68, "Blocked by degree", "cuberoot(2) solves x^3 = 2. Its degree is 3, outside quadratic towers.", CARD)


def comparison(c, x, y, width):
    headers = ["Question", "Sample answer", "Reader payoff"]
    rows = [
        ("Can sqrt(7) be built?", "yes", "constructible is broader than rectangle-visible"),
        ("Can cuberoot(2) be built?", "no", "exact length can still be impossible by rules"),
        ("What is the proof engine?", "degree", "geometry becomes algebra without losing diagrams"),
    ]
    col_widths = [width * 0.32, width * 0.22, width * 0.46]
    row_h = 31
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.7)
    c.setFillColor(INK)
    cx = x
    for idx, header_text in enumerate(headers):
        c.drawString(cx + 5, y - 19, header_text)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.2)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 12, cell)
            cx += col_widths[idx]


def page_sample(c):
    margin, page_w, page_h = header(
        c,
        "Sample: What Can Straightedge And Compass Build?",
        "ROOT - buyer-facing private constructibility sample",
        1,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 64
    left_w = width * 0.54
    right_x = margin + left_w + 28
    right_w = width - left_w - 28

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "The hook")
    y = wrap(
        c,
        "A root can be exact and still fail under a rule set. This sample turns that boundary into a visual proof packet.",
        margin,
        top - 17,
        left_w,
        size=9.1,
        leading=11.3,
    )
    y -= 4
    for text in [
        "Square roots fit the straightedge-compass engine.",
        "cuberoot(2) is the clean first obstruction.",
        "The explanation is algebraic degree, not taste.",
    ]:
        y = bullet(c, text, margin, y, left_w)

    box(
        c,
        right_x,
        top,
        right_w,
        78,
        "Sample boundary",
        "Constructible numbers live in quadratic-extension towers. Degree 3 does not fit that ladder.",
        GREEN,
    )
    square_diagonal(c, right_x + 35, top - 115, 82, "sqrt(2): allowed")
    cube_obstruction(c, right_x, top - 235, right_w)

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 393, "Buyer preview")
    comparison(c, margin, 376, width)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 220, "What the buyer gets")
    y = 202
    for text in [
        "A proof-first visual explanation suitable for classroom, editorial, workshop, or design research use.",
        "A clean split between theorem, construction, source claim, and interpretation.",
        "A scoped output that can become a brief, slide segment, poster, or custom research packet.",
    ]:
        y = bullet(c, text, margin, y, width, size=8.2)

    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.roundRect(margin, 76, width, 64, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9)
    c.setFillColor(BROWN)
    c.drawString(margin + 12, 122, "What this is not")
    wrap(
        c,
        "No numerology, no symbolic or mystical ranking of roots, and no biological, medical, fertility, pregnancy, embryology, or developmental claim.",
        margin + 12,
        106,
        width - 24,
        size=7.8,
        leading=9.4,
    )
    c.showPage()


def flow(c, x, y, width):
    labels = [
        ("Legal moves", "lines and circles"),
        ("Field step", "arithmetic"),
        ("Quadratic step", "sqrt(d)"),
        ("Degree gate", "power of 2"),
    ]
    box_w = (width - 54) / 4
    for idx, (title, body) in enumerate(labels):
        px = x + idx * (box_w + 18)
        box(c, px, y, box_w, 54, title, body, GREEN if idx in (0, 3) else CARD)
        if idx < 3:
            c.setStrokeColor(BLUE)
            c.setLineWidth(1.4)
            c.line(px + box_w, y - 27, px + box_w + 16, y - 27)
            c.line(px + box_w + 16, y - 27, px + box_w + 9, y - 23)
            c.line(px + box_w + 16, y - 27, px + box_w + 9, y - 31)


def page_scope(c):
    margin, page_w, page_h = header(
        c,
        "Proof Custody And Scope",
        "ROOT - buyer-facing private constructibility sample",
        2,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 64

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "Proof path")
    flow(c, margin, top - 28, width)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 512, "Source-hardened spine")
    y = 494
    for text in [
        "ROOT-78 proves the internal constructibility ladder.",
        "ROOT-79 maps the ladder to university-hosted constructible-number references.",
        "ROOT-80 renders the private proof sheet that this buyer sample adapts.",
    ]:
        y = bullet(c, text, margin, y, width * 0.62, size=8.1)

    box(
        c,
        margin + width * 0.66,
        512,
        width * 0.34,
        124,
        "Private sample",
        "Buyer-facing language does not equal public release. Publication still needs proof-polish, citation formatting, rights/licensing, and portfolio visibility approval.",
        CARD,
    )

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 304, "Where it fits")
    y = 286
    for text in [
        "Prime-root buyer sample: when sqrt(p) is an integer-rectangle diagonal.",
        "Constructible-root buyer sample: why square roots fit but cuberoot(2) does not.",
        "Negative Pell brief: how continued fractions govern a norm equation.",
        "Together: visual curiosity, proof engine, source custody, and scoped delivery.",
    ]:
        y = bullet(c, text, margin, y, width, size=8.2)

    box(
        c,
        margin,
        150,
        width,
        68,
        "Delivery boundary",
        "A paid version must name audience, depth, source standard, rights scope, revision count, and final medium before publication or commercial reuse.",
        GREEN,
    )
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_sample(c)
    page_scope(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
