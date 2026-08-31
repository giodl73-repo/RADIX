from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-visual-geometry-sample-packet.pdf"


INK = colors.HexColor("#1d252c")
MUTED = colors.HexColor("#51606a")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BROWN = colors.HexColor("#7a4b20")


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


def bullet(c, text, x, y, width, size=8.4):
    c.setFillColor(RED)
    c.circle(x + 3, y + 3, 2, fill=1, stroke=0)
    return draw_wrapped(c, text, x + 12, y, width - 12, size=size, leading=10.4)


def header(c, title, subtitle, page_num):
    page_w, page_h = letter
    margin = 0.5 * inch
    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 22)
    c.drawString(margin, page_h - margin, "ROOT Visual Geometry Brief")
    c.setFont("Helvetica-Bold", 14)
    c.setFillColor(RED)
    c.drawString(margin, page_h - margin - 24, title)
    c.setFont("Helvetica", 8.5)
    c.setFillColor(MUTED)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Roots, Phi, and Form")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Private buyer sample")
    c.drawRightString(page_w - margin, 32, f"page {page_num}")
    c.drawString(margin, 32, subtitle)
    return margin, page_w, page_h


def claim_table(c, x, y, width, rows):
    headers = ["Claim", "Class", "Safe Use"]
    col_widths = [width * 0.43, width * 0.2, width * 0.37]
    row_h = 20
    c.setLineWidth(0.5)
    c.setStrokeColor(LINE)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.5)
    c.setFillColor(INK)
    cx = x
    for idx, h in enumerate(headers):
        c.drawString(cx + 5, y - 13, h)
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
    cx = x
    for col_width in col_widths[:-1]:
        cx += col_width
        c.line(cx, y - row_h * (len(rows) + 1), cx, y)


def boundary_box(c, text, x, y, width):
    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.setLineWidth(0.8)
    c.roundRect(x, y - 54, width, 54, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9)
    c.setFillColor(BROWN)
    c.drawString(x + 12, y - 17, "ROOT boundary")
    draw_wrapped(c, text, x + 12, y - 33, width - 24, size=8.1, leading=10, color=INK)


def draw_square(c, x, y, size):
    c.setStrokeColor(INK)
    c.setFillColor(CARD)
    c.setLineWidth(1.8)
    c.rect(x, y, size, size, fill=1, stroke=1)
    c.setStrokeColor(RED)
    c.setLineWidth(2.4)
    c.line(x, y, x + size, y + size)
    c.setStrokeColor(INK)
    c.setLineWidth(1.1)
    c.line(x + 18, y, x + 18, y + 18)
    c.line(x, y + 18, x + 18, y + 18)
    c.setFont("Helvetica-Bold", 10)
    c.setFillColor(INK)
    c.drawCentredString(x + size / 2, y - 15, "1")
    c.drawRightString(x - 12, y + size / 2 - 4, "1")
    c.saveState()
    c.translate(x + size * 0.58, y + size * 0.58)
    c.rotate(45)
    c.setFillColor(RED)
    c.drawCentredString(0, 0, "d = sqrt(2)")
    c.restoreState()


def draw_cube(c, x, y, size):
    dx = size * 0.32
    dy = size * 0.24
    c.setStrokeColor(INK)
    c.setLineWidth(1.4)
    front = [(x, y), (x + size, y), (x + size, y + size), (x, y + size)]
    back = [(x + dx, y + dy), (x + size + dx, y + dy), (x + size + dx, y + size + dy), (x + dx, y + size + dy)]
    for pts in (front, back):
        for i in range(4):
            x1, y1 = pts[i]
            x2, y2 = pts[(i + 1) % 4]
            c.line(x1, y1, x2, y2)
    for i in range(4):
        c.line(front[i][0], front[i][1], back[i][0], back[i][1])
    c.setStrokeColor(colors.HexColor("#50606b"))
    c.setLineWidth(1.4)
    c.line(x, y, x + size, y + size)
    c.setStrokeColor(RED)
    c.setLineWidth(2.6)
    c.line(x, y, x + size + dx, y + size + dy)
    c.setFont("Helvetica-Bold", 9.5)
    c.setFillColor(INK)
    c.drawCentredString(x + size / 2, y - 14, "base diagonal = sqrt(2)")
    c.setFillColor(RED)
    c.drawCentredString(x + size * 0.68, y + size * 0.72, "D = sqrt(3)")


def draw_phi_segment(c, x, y, width):
    a = width * 0.62
    b = width - a
    c.setStrokeColor(INK)
    c.setLineWidth(5)
    c.line(x, y, x + width, y)
    c.setStrokeColor(RED)
    c.line(x, y, x + a, y)
    c.setStrokeColor(INK)
    c.setLineWidth(1)
    for px in [x, x + a, x + width]:
        c.line(px, y - 12, px, y + 12)
    c.setFont("Helvetica-Bold", 10)
    c.setFillColor(RED)
    c.drawCentredString(x + a / 2, y + 17, "larger part a")
    c.setFillColor(INK)
    c.drawCentredString(x + a + b / 2, y + 17, "smaller part b")
    c.setFont("Helvetica", 9)
    c.drawCentredString(x + width / 2, y - 24, "(a + b) / a = a / b")


def page_square(c):
    margin, page_w, page_h = header(c, "Sample 1: The Square Diagonal", "ROOT - theorem, construction, source claim, interpretation", 1)
    left = margin
    right = page_w * 0.55
    top = page_h - margin - 62
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, top, "Teaching promise")
    y = draw_wrapped(c, "A square is simple enough to draw in one stroke. Its diagonal creates an exact length no whole-number ratio can name.", left, top - 17, 265)
    y -= 5
    for text in [
        "Construct the diagonal.",
        "Compute d^2 = 1^2 + 1^2, so d = sqrt(2).",
        "Prove no lowest-term fraction can equal sqrt(2).",
        "Keep the phrase 'broke ratio' as interpretation.",
    ]:
        y = bullet(c, text, left, y, 260)
    draw_square(c, right + 22, top - 134, 135)
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(right, top - 175, "Proof sketch")
    yy = top - 192
    for text in [
        "Assume sqrt(2) = a / b in lowest terms.",
        "Then a^2 = 2b^2, so a is even.",
        "Write a = 2k. Then b^2 = 2k^2, so b is even.",
        "Both are even, a contradiction.",
    ]:
        yy = bullet(c, text, right, yy, 255)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 328, "Claim boundaries")
    claim_table(c, left, 312, page_w - 2 * margin, [
        ("unit-square diagonal = sqrt(2)", "theorem", "teach with construction"),
        ("sqrt(2) is irrational", "theorem", "teach with parity proof"),
        ("YBC 7289 approximates sqrt(2)", "source claim", "history, not proof"),
        ("diagonal broke ratio", "interpretation", "ROOT framing only"),
    ])
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 183, "Source posture")
    draw_wrapped(c, "Euclid I.47 anchors the theorem route; Euclid Book X anchors commensurability language. YBC 7289 is approximation history, not an irrationality proof.", left, 166, page_w - 2 * margin, size=8.5)
    boundary_box(c, "Commercial reuse of ROOT text or diagrams requires separate written permission.", left, 138, page_w - 2 * margin)
    c.showPage()


def page_cube(c):
    margin, page_w, page_h = header(c, "Sample 2: From Square to Cube", "ROOT - dimensional extension without mystery inflation", 2)
    left = margin
    right = page_w * 0.55
    top = page_h - margin - 62
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, top, "Teaching promise")
    y = draw_wrapped(c, "The cube diagonal turns the square result into a volume result. sqrt(3) comes from three unit directions, not a new hidden law.", left, top - 17, 265)
    y -= 5
    for text in [
        "Use the base diagonal from the unit square: sqrt(2).",
        "Add one vertical unit edge.",
        "Apply the same right-triangle theorem again.",
        "Label 'dimension made visible' as interpretation.",
    ]:
        y = bullet(c, text, left, y, 260)
    draw_cube(c, right + 8, top - 135, 135)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(right, top - 184, "Computation")
    yy = top - 202
    for text in ["D^2 = (sqrt(2))^2 + 1^2", "D^2 = 2 + 1", "D = sqrt(3)", "Coordinate check: distance from (0,0,0) to (1,1,1)."]:
        yy = bullet(c, text, right, yy, 255)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 328, "Claim boundaries")
    claim_table(c, left, 312, page_w - 2 * margin, [
        ("cube space diagonal = sqrt(3)", "theorem", "teach with construction"),
        ("coordinate proof gives same result", "theorem", "modern notation"),
        ("Euclid gives solid-geometry context", "source claim", "cite carefully"),
        ("sqrt(3) makes dimension visible", "interpretation", "ROOT framing only"),
    ])
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 183, "Source posture")
    draw_wrapped(c, "Euclid I.47 anchors the Pythagorean route. Euclid Book XI is solid-geometry context. OpenStax anchors the modern 3D distance formula.", left, 166, page_w - 2 * margin, size=8.5)
    boundary_box(c, "The projection is a teaching picture; the proof is the relationship among actual cube segments.", left, 138, page_w - 2 * margin)
    c.showPage()


def page_phi(c):
    margin, page_w, page_h = header(c, "Sample 3: The Root Inside Phi", "ROOT - beauty after equation and construction", 3)
    left = margin
    right = page_w * 0.55
    top = page_h - margin - 62
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, top, "Teaching promise")
    y = draw_wrapped(c, "Phi is often sold as a rumor about beauty or nature. ROOT starts with the equation x^2 = x + 1 and shows why sqrt(5) appears.", left, top - 17, 265)
    y -= 5
    for text in [
        "Solve x^2 - x - 1 = 0.",
        "Name phi as the positive root.",
        "Connect the equation to a self-similar segment.",
        "Keep Fibonacci and nature claims behind a boundary.",
    ]:
        y = bullet(c, text, left, y, 260)
    draw_phi_segment(c, right, top - 88, 218)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(right, top - 142, "Algebra")
    yy = top - 160
    for text in ["x^2 = x + 1", "x = (1 +/- sqrt(5)) / 2", "phi = (1 + sqrt(5)) / 2", "1 / phi = phi - 1"]:
        yy = bullet(c, text, right, yy, 255)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 328, "Claim boundaries")
    claim_table(c, left, 312, page_w - 2 * margin, [
        ("phi = (1 + sqrt(5)) / 2", "theorem", "teach with quadratic formula"),
        ("Euclid names extreme/mean ratio", "source claim", "cite vocabulary"),
        ("Fibonacci ratios approach phi", "theorem", "recurrence, not nature proof"),
        ("phi explains all beauty", "unsafe claim", "do not use"),
    ])
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left, 183, "Source posture")
    draw_wrapped(c, "Euclid Book VI anchors extreme and mean ratio. MacTutor and NRICH support historical and teaching context. Natural-form claims wait for the phyllotaxis boundary module.", left, 166, page_w - 2 * margin, size=8.5)
    boundary_box(c, "First the equation. Then the construction. Then interpretation. That is the ROOT sales promise.", left, 138, page_w - 2 * margin)
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_square(c)
    page_cube(c)
    page_phi(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
