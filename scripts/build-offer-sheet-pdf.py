from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-offer-sheet.pdf"

INK = colors.HexColor("#1d252c")
MUTED = colors.HexColor("#51606a")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BROWN = colors.HexColor("#7a4b20")


def wrapped(c, text, x, y, width, size=9.0, leading=11, font="Helvetica", color=INK):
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


def bullet(c, text, x, y, width):
    c.setFillColor(RED)
    c.circle(x + 3, y + 3, 2, fill=1, stroke=0)
    return wrapped(c, text, x + 12, y, width - 12, size=8.4, leading=10.5)


def option_table(c, x, y, width):
    rows = [
        ("Starter Brief", "one topic", "3-5 diagrams + source notes", "$250-$500"),
        ("Workshop", "live teaching", "60-90 min + starter brief", "$750-$1,500"),
        ("Custom Brief", "client question", "deeper review + synthesis", "$1,500-$5,000"),
        ("Diagram License", "commercial reuse", "selected original visuals", "negotiated"),
    ]
    headers = ["Option", "Best For", "Deliverable", "Test Price"]
    col_widths = [width * 0.19, width * 0.19, width * 0.42, width * 0.2]
    row_h = 29
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    cx = x
    c.setFont("Helvetica-Bold", 7.8)
    c.setFillColor(INK)
    for idx, header in enumerate(headers):
        c.drawString(cx + 5, y - 18, header)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.5)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 11, cell)
            cx += col_widths[idx]
    cx = x
    for col_width in col_widths[:-1]:
        cx += col_width
        c.line(cx, y - row_h * 5, cx, y)


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_w, page_h = letter
    margin = 0.52 * inch

    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)

    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 23)
    c.drawString(margin, page_h - margin, "ROOT Visual Geometry Briefs")
    c.setFillColor(RED)
    c.setFont("Helvetica-Bold", 14)
    c.drawString(margin, page_h - margin - 24, "Private Offer Sheet")
    c.setFont("Helvetica", 8.5)
    c.setFillColor(MUTED)
    c.drawRightString(page_w - margin, page_h - margin - 5, "Roots, Phi, and Form")
    c.drawRightString(page_w - margin, page_h - margin - 19, "Proof-first visual packets")

    y = page_h - margin - 62
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, y, "What it is")
    y = wrapped(
        c,
        "Private proof-first visual packets for educators, designers, writers, and enrichment programs. Each brief combines short essays, original diagrams, source notes, and claim-boundary tables.",
        margin,
        y - 17,
        page_w - 2 * margin,
        size=9.0,
        leading=11.5,
    )

    y -= 8
    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, y, "Starter options")
    option_table(c, margin, y - 11, page_w - 2 * margin)

    y = y - 165
    left = margin
    right = page_w * 0.55
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(left, y, "First sample packet")
    yy = y - 17
    for text in [
        "sqrt(2) as the square diagonal.",
        "sqrt(3) as the cube diagonal.",
        "sqrt(5) inside phi.",
        "Boundary tables that separate theorem, construction, source claim, and interpretation.",
    ]:
        yy = bullet(c, text, left, yy, 260)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(right, y, "Next step")
    yy = y - 17
    for text in [
        "Review the three-page sample packet.",
        "Choose topic, audience, delivery format, source standard, rights, and date.",
        "Convert accepted scope into SOW and payment state.",
    ]:
        yy = bullet(c, text, right, yy, 245)

    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.setLineWidth(0.8)
    c.roundRect(margin, 112, page_w - 2 * margin, 88, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 10)
    c.setFillColor(BROWN)
    c.drawString(margin + 12, 178, "What ROOT will not sell")
    c.setFont("Helvetica", 8.5)
    c.setFillColor(INK)
    exclusions = [
        "Numerology, sacred-code framing, or unsupported claims that nature universally uses phi.",
        "Medical, fertility, pregnancy, embryology, or developmental advice.",
        "Third-party image reuse without rights review.",
    ]
    yy = 160
    for text in exclusions:
        yy = bullet(c, text, margin + 12, yy, page_w - 2 * margin - 24)

    c.setFont("Helvetica", 7.2)
    c.setFillColor(MUTED)
    c.drawString(margin, 72, "Sample packet: output/pdf/root-visual-geometry-sample-packet.pdf")
    c.drawString(margin, 58, "Scope template: docs/sellable/scoped-offer-template.md")
    c.drawRightString(page_w - margin, 58, "ROOT - private pre-publication offer")

    c.showPage()
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
