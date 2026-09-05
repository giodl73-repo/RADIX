from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-constructible-root-boundary.pdf"


INK = colors.HexColor("#1f262b")
MUTED = colors.HexColor("#53616b")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#dbe9e2")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BLUE = colors.HexColor("#2f5d7c")
BROWN = colors.HexColor("#7a4b20")
GOLD = colors.HexColor("#d9b45f")


def wrap(c, text, x, y, width, size=8.5, leading=10.5, font="Helvetica", color=INK):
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
    margin = 0.5 * inch
    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 21)
    c.drawString(margin, page_h - margin, "ROOT Constructible Root Boundary")
    c.setFont("Helvetica-Bold", 13.5)
    c.setFillColor(RED)
    c.drawString(margin, page_h - margin - 24, title)
    c.setFont("Helvetica", 8.2)
    c.setFillColor(MUTED)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Square roots and cube roots")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Private rendered proof sample")
    c.drawString(margin, 32, subtitle)
    c.drawRightString(page_w - margin, 32, f"page {page_num}")
    return margin, page_w, page_h


def label_box(c, x, y, width, height, title, body, fill=CARD):
    c.setFillColor(fill)
    c.setStrokeColor(LINE)
    c.setLineWidth(0.8)
    c.roundRect(x, y - height, width, height, 6, fill=1, stroke=1)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 9.2)
    c.drawString(x + 10, y - 17, title)
    wrap(c, body, x + 10, y - 32, width - 20, size=7.7, leading=9.3)


def arrow(c, x1, y1, x2, y2, color=BLUE):
    c.setStrokeColor(color)
    c.setLineWidth(1.5)
    c.line(x1, y1, x2, y2)
    dx = x2 - x1
    dy = y2 - y1
    length = max((dx * dx + dy * dy) ** 0.5, 1)
    ux = dx / length
    uy = dy / length
    c.line(x2, y2, x2 - 8 * ux - 4 * uy, y2 - 8 * uy + 4 * ux)
    c.line(x2, y2, x2 - 8 * ux + 4 * uy, y2 - 8 * uy - 4 * ux)


def draw_square_diagonal(c, x, y, size):
    c.setStrokeColor(BLUE)
    c.setLineWidth(1.2)
    c.rect(x, y - size, size, size, fill=0, stroke=1)
    c.setStrokeColor(RED)
    c.setLineWidth(1.5)
    c.line(x, y, x + size, y - size)
    c.setFont("Helvetica", 7.2)
    c.setFillColor(MUTED)
    c.drawCentredString(x + size / 2, y - size - 12, "sqrt(2) from a unit square")


def draw_tower(c, x, y, width):
    steps = [
        ("Q", "start"),
        ("K1", "sqrt(d1)"),
        ("K2", "sqrt(d2)"),
        ("K3", "sqrt(d3)"),
    ]
    box_w = width / len(steps) - 12
    for idx, (name, label) in enumerate(steps):
        px = x + idx * (box_w + 12)
        fill = GREEN if idx == 0 else CARD
        label_box(c, px, y, box_w, 47, name, label, fill)
        if idx < len(steps) - 1:
            arrow(c, px + box_w, y - 23, px + box_w + 10, y - 23)


def comparison_table(c, x, y, width):
    headers = ["Length", "Allowed?", "Why"]
    rows = [
        ("sqrt(2)", "yes", "diagonal; also square-root closure"),
        ("sqrt(3)", "yes", "space diagonal or mean proportional"),
        ("sqrt(5)", "yes", "rectangle diagonal and phi generator"),
        ("sqrt(7)", "yes", "mean proportional, not integer-rectangle"),
        ("cuberoot(2)", "no", "degree 3 obstruction"),
    ]
    col_widths = [width * 0.22, width * 0.18, width * 0.60]
    row_h = 24
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.7)
    c.setFillColor(INK)
    cx = x
    for idx, header_text in enumerate(headers):
        c.drawString(cx + 5, y - 16, header_text)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.1)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 8, cell)
            cx += col_widths[idx]


def page_boundary(c):
    margin, page_w, page_h = header(
        c,
        "The Quadratic Engine",
        "ROOT - constructible roots as a source-hardened private sample",
        1,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 63
    left_w = width * 0.52
    right_x = margin + left_w + 28
    right_w = width - left_w - 28

    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, top, "Core boundary")
    y = wrap(
        c,
        "Straightedge-compass construction is algebraically quadratic: new coordinates come from field operations or from solving quadratic equations.",
        margin,
        top - 17,
        left_w,
        size=9.0,
        leading=11.2,
    )
    y -= 4
    for text in [
        "Square roots belong to the construction engine.",
        "Cube roots can be exact without being constructible.",
        "The obstruction is degree, not aesthetic importance.",
    ]:
        y = bullet(c, text, margin, y, left_w)

    label_box(
        c,
        right_x,
        top,
        right_w,
        82,
        "Theorem posture",
        "ROOT-78 proves the ladder. ROOT-79 source-hardens the standard constructible-number facts. This PDF is private and local.",
        GREEN,
    )
    draw_square_diagonal(c, right_x + 34, top - 116, 92)

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 477, "Quadratic tower")
    draw_tower(c, margin, 455, width)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 340, "Examples")
    comparison_table(c, margin, 322, width)

    label_box(
        c,
        margin,
        178,
        width,
        58,
        "ROOT boundary",
        "Constructibility is not the same as integer-rectangle visibility. sqrt(7) is constructible even when it is not an integer-sided rectangle diagonal.",
        CARD,
    )
    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.roundRect(margin, 64, width, 50, 6, fill=1, stroke=1)
    c.setFillColor(BROWN)
    c.setFont("Helvetica-Bold", 9)
    c.drawString(margin + 12, 96, "Boundary language")
    wrap(
        c,
        "No symbolic, mystical, biological, medical, fertility, pregnancy, embryology, or developmental claim is made.",
        margin + 12,
        81,
        width - 24,
        size=7.7,
        leading=9.2,
    )
    c.showPage()


def proof_flow(c, x, y):
    box_w = 160
    box_h = 55
    gap = 20
    label_box(c, x, y, box_w, box_h, "1. Legal moves", "Lines and circles are drawn from constructed points.", GREEN)
    label_box(c, x + box_w + gap, y, box_w, box_h, "2. Intersections", "Line-line is linear; circle cases reduce to quadratics.", CARD)
    label_box(c, x + 2 * (box_w + gap), y, box_w, box_h, "3. Tower", "Each new coordinate lies in K or K(sqrt(d)).", CARD)
    arrow(c, x + box_w, y - 27, x + box_w + gap, y - 27)
    arrow(c, x + 2 * box_w + gap, y - 27, x + 2 * (box_w + gap), y - 27)
    y2 = y - 92
    label_box(c, x, y2, box_w, box_h, "4. Degree gate", "Constructible algebraic degrees divide a power of 2.", CARD)
    label_box(c, x + box_w + gap, y2, box_w, box_h, "5. Square roots", "sqrt(n) stays inside the quadratic engine.", GREEN)
    label_box(c, x + 2 * (box_w + gap), y2, box_w, box_h, "6. Cube root", "cuberoot(2) has degree 3, so it is blocked.", CARD)
    arrow(c, x + box_w, y2 - 27, x + box_w + gap, y2 - 27)
    arrow(c, x + 2 * box_w + gap, y2 - 27, x + 2 * (box_w + gap), y2 - 27, RED)


def page_custody(c):
    margin, page_w, page_h = header(
        c,
        "Proof Map And Source Custody",
        "ROOT - private rendered constructibility boundary",
        2,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 63

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "Proof flow")
    proof_flow(c, margin, top - 28)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 415, "Checked sources")
    y = 397
    for text in [
        "University of Utah, 3.2 Constructible Numbers: square-root closure, field theorem, degree gate, and cuberoot(2) corollary.",
        "Geoffrey Scott, University of Toronto: independent coordinate proof for line/circle intersection fields.",
        "Nathan Kaplan, Harvard/UPenn notes: construction rules, square-root closure, quadratic towers, and degree corollary.",
    ]:
        y = bullet(c, text, margin, y, width * 0.62, size=8.0)

    label_box(
        c,
        margin + width * 0.66,
        415,
        width * 0.34,
        122,
        "Public-release gate",
        "The artifact is source-hardened for private use. Public release still needs proof-polish review, citation formatting, rights/licensing review, and portfolio visibility approval.",
        CARD,
    )

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 244, "Exact obstruction")
    y = wrap(
        c,
        "The cube-duplication length satisfies x^3 = 2. The polynomial t^3 - 2 has no rational root among +/-1 and +/-2, so it is irreducible over Q. Its root has degree 3, and 3 does not divide a power of 2.",
        margin,
        226,
        width,
        size=8.5,
        leading=10.5,
    )

    label_box(
        c,
        margin,
        y - 6,
        width,
        62,
        "Validation posture",
        "This two-page PDF is a private rendered proof sample for ROOT-78 and ROOT-79. It does not deploy, publish, or change repository visibility.",
        GREEN,
    )
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_boundary(c)
    page_custody(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
