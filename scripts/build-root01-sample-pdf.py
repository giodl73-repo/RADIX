from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-01-square-diagonal-sample.pdf"


def draw_wrapped(c, text, x, y, width, size=9.5, leading=12, font="Helvetica", color=colors.HexColor("#27313a")):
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


def draw_bullet(c, text, x, y, width):
    c.setFillColor(colors.HexColor("#b42318"))
    c.circle(x + 3, y + 3, 2.2, fill=1, stroke=0)
    return draw_wrapped(c, text, x + 13, y, width - 13, size=8.8, leading=11)


def draw_square_diagonal(c, x, y, size):
    c.setStrokeColor(colors.HexColor("#1f2933"))
    c.setFillColor(colors.HexColor("#fffdf8"))
    c.setLineWidth(1.8)
    c.rect(x, y, size, size, fill=1, stroke=1)
    c.setStrokeColor(colors.HexColor("#b42318"))
    c.setLineWidth(2.4)
    c.line(x, y, x + size, y + size)
    c.setStrokeColor(colors.HexColor("#1f2933"))
    c.setLineWidth(1.2)
    c.line(x, y, x + size * 0.22, y)
    c.line(x, y, x, y + size * 0.22)
    c.line(x + 18, y, x + 18, y + 18)
    c.line(x, y + 18, x + 18, y + 18)
    c.setFont("Helvetica-Bold", 10)
    c.setFillColor(colors.HexColor("#1f2933"))
    c.drawCentredString(x + size / 2, y - 15, "1")
    c.drawRightString(x - 12, y + size / 2 - 4, "1")
    c.saveState()
    c.translate(x + size * 0.58, y + size * 0.58)
    c.rotate(45)
    c.setFillColor(colors.HexColor("#b42318"))
    c.drawCentredString(0, 0, "d = sqrt(2)")
    c.restoreState()


def draw_claim_table(c, x, y, width):
    headers = ["Claim", "Class", "Safe Use"]
    rows = [
        ("unit-square diagonal = sqrt(2)", "theorem", "teach with construction"),
        ("sqrt(2) is irrational", "theorem", "teach with parity proof"),
        ("YBC 7289 approximates sqrt(2)", "source claim", "history, not proof"),
        ("diagonal broke ratio", "interpretation", "ROOT framing only"),
    ]
    col_widths = [width * 0.43, width * 0.2, width * 0.37]
    row_h = 20
    c.setLineWidth(0.5)
    c.setStrokeColor(colors.HexColor("#aab5b0"))
    c.setFillColor(colors.HexColor("#d8e7e1"))
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.8)
    c.setFillColor(colors.HexColor("#1d252c"))
    cx = x
    for idx, header in enumerate(headers):
        c.drawString(cx + 5, y - 13, header)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else colors.HexColor("#f7f3ea"))
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.2)
        c.setFillColor(colors.HexColor("#27313a"))
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 7, cell)
            cx += col_widths[idx]
    cx = x
    for col_width in col_widths[:-1]:
        cx += col_width
        c.line(cx, y - row_h * 5, cx, y)


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_w, page_h = letter
    margin = 0.55 * inch

    c.setFillColor(colors.HexColor("#f7f3ea"))
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)

    c.setFillColor(colors.HexColor("#1d252c"))
    c.setFont("Helvetica-Bold", 24)
    c.drawString(margin, page_h - margin, "ROOT Visual Geometry Brief")
    c.setFont("Helvetica-Bold", 15)
    c.setFillColor(colors.HexColor("#b42318"))
    c.drawString(margin, page_h - margin - 25, "Sample Module: The Square Diagonal")
    c.setFont("Helvetica", 9)
    c.setFillColor(colors.HexColor("#51606a"))
    c.drawRightString(page_w - margin, page_h - margin - 5, "Roots, Phi, and Form")
    c.drawRightString(page_w - margin, page_h - margin - 20, "Private buyer sample")

    left_x = margin
    right_x = page_w * 0.55
    top_y = page_h - margin - 62

    c.setFillColor(colors.HexColor("#27313a"))
    c.setFont("Helvetica-Bold", 11)
    c.drawString(left_x, top_y, "Teaching promise")
    y = draw_wrapped(
        c,
        "A square is simple enough to draw in one stroke. Its diagonal already forces a new kind of number into view: an exact length no whole-number ratio can name.",
        left_x,
        top_y - 17,
        265,
        size=9.2,
        leading=12,
    )
    y -= 5
    y = draw_bullet(c, "Construct the diagonal.", left_x, y, 260)
    y = draw_bullet(c, "Compute d^2 = 1^2 + 1^2, so d = sqrt(2).", left_x, y, 260)
    y = draw_bullet(c, "Prove no lowest-term fraction can equal sqrt(2).", left_x, y, 260)
    y = draw_bullet(c, "Separate theorem, source claim, and interpretation.", left_x, y, 260)

    draw_square_diagonal(c, right_x + 22, top_y - 134, 135)

    c.setFillColor(colors.HexColor("#27313a"))
    c.setFont("Helvetica-Bold", 11)
    c.drawString(right_x, top_y - 175, "Proof sketch")
    proof = [
        "Assume sqrt(2) = a / b in lowest terms.",
        "Then a^2 = 2b^2, so a is even.",
        "Write a = 2k. Then b^2 = 2k^2, so b is even.",
        "Both a and b are even, contradicting lowest terms.",
        "Therefore sqrt(2) is irrational.",
    ]
    yy = top_y - 192
    for line in proof:
        yy = draw_bullet(c, line, right_x, yy, 255)

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(colors.HexColor("#27313a"))
    c.drawString(left_x, 328, "Claim boundaries")
    draw_claim_table(c, left_x, 312, page_w - 2 * margin)

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(colors.HexColor("#27313a"))
    c.drawString(left_x, 183, "Source posture")
    source_text = (
        "Euclid I.47 anchors the right-triangle square theorem; Euclid Book X "
        "anchors commensurable and incommensurable magnitudes. YBC 7289 is used "
        "as approximation history, not as an irrationality proof."
    )
    draw_wrapped(c, source_text, left_x, 166, page_w - 2 * margin, size=8.7, leading=11)

    c.setFillColor(colors.HexColor("#fffdf8"))
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.setLineWidth(0.8)
    c.roundRect(left_x, 78, page_w - 2 * margin, 60, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9.5)
    c.setFillColor(colors.HexColor("#7a4b20"))
    c.drawString(left_x + 12, 119, "ROOT boundary")
    c.setFont("Helvetica", 8.5)
    c.setFillColor(colors.HexColor("#27313a"))
    c.drawString(left_x + 12, 103, "The diagonal 'broke ratio' is ROOT interpretation, not an ancient quotation.")
    c.drawString(left_x + 12, 88, "Commercial reuse of ROOT text or diagrams requires separate written permission.")

    c.setFont("Helvetica", 7)
    c.setFillColor(colors.HexColor("#6b747c"))
    c.drawString(margin, 38, "Sources: Euclid I.47; Euclid Book X; NYU ISAW YBC 7289; Yale Peabody YPM BC 021354.")
    c.drawRightString(page_w - margin, 38, "ROOT - private pre-publication sample")

    c.showPage()
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
