from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-prime-root-atlas.pdf"

INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#56646f")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BLUE = colors.HexColor("#2f5d7c")
BROWN = colors.HexColor("#7a4b20")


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


def bullet(c, text, x, y, width, size=8.1):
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
    c.drawString(margin, page_h - margin, "ROOT Prime Root Atlas")
    c.setFont("Helvetica-Bold", 13.5)
    c.setFillColor(RED)
    c.drawString(margin, page_h - margin - 24, title)
    c.setFont("Helvetica", 8.2)
    c.setFillColor(MUTED)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Prime roots and rectangle visibility")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Private proof-complete sample")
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


def theorem_table(c, x, y, width):
    headers = ["Prime class", "Rectangle diagonal?", "Reason"]
    rows = [
        ("p = 2", "yes", "2 = 1^2 + 1^2"),
        ("odd p == 1 mod 4", "yes", "Gaussian converse gives p = a^2 + b^2"),
        ("odd p == 3 mod 4", "no", "mod-4 obstruction"),
    ]
    col_widths = [width * 0.28, width * 0.27, width * 0.45]
    row_h = 27
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 7.7)
    cx = x
    for idx, header_text in enumerate(headers):
        c.drawString(cx + 5, y - 17, header_text)
        cx += col_widths[idx]
    c.setFont("Helvetica", 7.2)
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 10, cell)
            cx += col_widths[idx]


def root_row_grid(c, x, y):
    rows = [
        ("sqrt(2)", "1 by 1", "yes"),
        ("sqrt(3)", "mean proportional", "no"),
        ("sqrt(5)", "1 by 2", "yes"),
        ("sqrt(7)", "mean proportional", "no"),
        ("sqrt(11)", "mean proportional", "no"),
        ("sqrt(13)", "2 by 3", "yes"),
        ("sqrt(17)", "1 by 4", "yes"),
        ("sqrt(19)", "mean proportional", "no"),
        ("sqrt(29)", "2 by 5", "yes"),
        ("sqrt(37)", "1 by 6", "yes"),
        ("sqrt(41)", "4 by 5", "yes"),
        ("sqrt(43)", "mean proportional", "no"),
    ]
    card_w = 122
    card_h = 44
    gap_x = 13
    gap_y = 14
    for idx, (root, route, visible) in enumerate(rows):
        col = idx % 4
        row = idx // 4
        px = x + col * (card_w + gap_x)
        py = y - row * (card_h + gap_y)
        fill = GREEN if visible == "yes" else CARD
        c.setFillColor(fill)
        c.setStrokeColor(LINE)
        c.roundRect(px, py - card_h, card_w, card_h, 5, fill=1, stroke=1)
        c.setFillColor(INK)
        c.setFont("Helvetica-Bold", 10)
        c.drawString(px + 8, py - 15, root)
        c.setFont("Helvetica", 7.5)
        c.setFillColor(MUTED)
        c.drawString(px + 8, py - 29, route)
        c.setFillColor(BLUE if visible == "yes" else RED)
        c.setFont("Helvetica-Bold", 7)
        c.drawRightString(px + card_w - 8, py - 29, "rect" if visible == "yes" else "other")


def arrow(c, x1, y1, x2, y2):
    c.setStrokeColor(BLUE)
    c.setLineWidth(1.4)
    c.line(x1, y1, x2, y2)
    c.line(x2, y2, x2 - 7, y2 + 4)
    c.line(x2, y2, x2 - 7, y2 - 4)


def proof_flow(c, x, y):
    boxes = [
        ("1. Pythagoras", "sqrt(p) is a rectangle diagonal exactly when p = a^2 + b^2."),
        ("2. Mod 4", "Odd p == 3 mod 4 cannot be a sum of two squares."),
        ("3. Wilson", "p == 1 mod 4 gives x^2 == -1 mod p."),
        ("4. Gaussian UFD", "Gaussian integers turn modular input into a nontrivial factor of p."),
        ("5. Norm", "A Gaussian factor alpha has N(alpha) = a^2 + b^2 = p."),
    ]
    box_w = 153
    box_h = 58
    gap = 21
    for idx, (title, body) in enumerate(boxes):
        row = 0 if idx < 3 else 1
        col = idx if idx < 3 else idx - 3
        px = x + col * (box_w + gap)
        py = y - row * 88
        label_box(c, px, py, box_w, box_h, title, body, GREEN if idx in (0, 4) else CARD)
    arrow(c, x + box_w, y - 29, x + box_w + gap, y - 29)
    arrow(c, x + 2 * box_w + gap, y - 29, x + 2 * (box_w + gap), y - 29)
    arrow(c, x + box_w, y - 117, x + box_w + gap, y - 117)


def page_atlas(c):
    margin, page_w, page_h = header(c, "Theorem Sheet", "ROOT - prime roots as classified rectangle visibility", 1)
    width = page_w - 2 * margin
    top = page_h - margin - 63
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "The theorem")
    wrap(
        c,
        "For prime p, sqrt(p) is the diagonal of an integer-sided rectangle iff p = 2 or p == 1 mod 4. This is a representation theorem, not a ranking of primes.",
        margin,
        top - 17,
        width * 0.55,
        size=9,
        leading=11,
    )
    label_box(
        c,
        margin + width * 0.62,
        top + 2,
        width * 0.38,
        80,
        "Equivalent form",
        "Prime p = a^2 + b^2 for integers a,b iff p = 2 or p == 1 mod 4.",
        GREEN,
    )
    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 585, "Classification")
    theorem_table(c, margin, 568, width)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 438, "Atlas rows")
    root_row_grid(c, margin, 414)
    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.roundRect(margin, 74, width, 52, 6, fill=1, stroke=1)
    c.setFillColor(BROWN)
    c.setFont("Helvetica-Bold", 9)
    c.drawString(margin + 12, 108, "ROOT boundary")
    wrap(
        c,
        "Non-rectangle prime roots remain constructible by other routes. This sheet makes no symbolic, mystical, biological, medical, fertility, pregnancy, embryology, or developmental claim.",
        margin + 12,
        93,
        width - 24,
        size=7.7,
        leading=9.2,
    )
    c.showPage()


def page_proof(c):
    margin, page_w, page_h = header(c, "Proof Map And Publication Gate", "ROOT - private theorem atlas with source gates", 2)
    width = page_w - 2 * margin
    top = page_h - margin - 63
    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "Proof chain")
    proof_flow(c, margin, top - 28)
    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 372, "Internal proof custody")
    y = 354
    for text in [
        "ROOT-23 proves the rectangle condition and the 3 mod 4 obstruction.",
        "ROOT-27 through ROOT-30 build the Gaussian integer machinery.",
        "ROOT-31 and ROOT-33 supply the Wilson route to x^2 == -1 mod p.",
        "ROOT-32 assembles the hard direction of the two-square theorem.",
        "ROOT-74 consolidates the chain as private proof-complete.",
    ]:
        y = bullet(c, text, margin, y, width * 0.58)
    label_box(
        c,
        margin + width * 0.64,
        372,
        width * 0.36,
        122,
        "Public-release gate",
        "Before public release, add standard citations and proof-polish review for Wilson, Gaussian Euclidean-domain/UFD facts, and Fermat's two-square theorem.",
        CARD,
    )
    label_box(
        c,
        margin,
        170,
        width,
        72,
        "Validation posture",
        "This is a private rendered atlas sample. Visual QA is complete; PROOF integration remains a later publication-bundle decision.",
        GREEN,
    )
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_atlas(c)
    page_proof(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
