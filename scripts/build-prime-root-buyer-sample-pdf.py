from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.pagesizes import letter
from reportlab.lib.units import inch
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "output" / "pdf" / "root-prime-root-buyer-sample.pdf"


INK = colors.HexColor("#20272d")
MUTED = colors.HexColor("#56646f")
RED = colors.HexColor("#b42318")
GREEN = colors.HexColor("#d8e7e1")
PAPER = colors.HexColor("#f7f3ea")
CARD = colors.HexColor("#fffdf8")
LINE = colors.HexColor("#aab5b0")
BLUE = colors.HexColor("#2f5d7c")
BROWN = colors.HexColor("#7a4b20")
GOLD = colors.HexColor("#d9b45f")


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
    margin = 0.52 * inch
    c.setFillColor(PAPER)
    c.rect(0, 0, page_w, page_h, fill=1, stroke=0)
    c.setFillColor(INK)
    c.setFont("Helvetica-Bold", 22)
    c.drawString(margin, page_h - margin, "ROOT Prime Root Atlas")
    c.setFillColor(RED)
    c.setFont("Helvetica-Bold", 14)
    c.drawString(margin, page_h - margin - 25, title)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 8.3)
    c.drawRightString(page_w - margin, page_h - margin - 4, "Buyer-facing proof sample")
    c.drawRightString(page_w - margin, page_h - margin - 18, "Roots, geometry, and source custody")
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


def mini_rectangle(c, x, y, w, h, label):
    c.setStrokeColor(BLUE)
    c.setLineWidth(1.1)
    c.rect(x, y - h, w, h, fill=0, stroke=1)
    c.setStrokeColor(RED)
    c.setLineWidth(1.4)
    c.line(x, y, x + w, y - h)
    c.setFillColor(MUTED)
    c.setFont("Helvetica", 6.8)
    c.drawCentredString(x + w / 2, y - h - 11, label)


def sample_grid(c, x, y, width):
    cards = [
        ("sqrt(2)", "1 by 1", "visible rectangle"),
        ("sqrt(5)", "1 by 2", "phi gateway"),
        ("sqrt(13)", "2 by 3", "prime class 1 mod 4"),
        ("sqrt(17)", "1 by 4", "prime class 1 mod 4"),
        ("sqrt(7)", "mean proportional", "constructible, not rectangle"),
        ("sqrt(11)", "mean proportional", "constructible, not rectangle"),
    ]
    card_w = (width - 24) / 3
    card_h = 58
    gap_x = 12
    gap_y = 15
    for idx, (root, route, note) in enumerate(cards):
        col = idx % 3
        row = idx // 3
        px = x + col * (card_w + gap_x)
        py = y - row * (card_h + gap_y)
        fill = GREEN if "rectangle" in note and "not" not in note else CARD
        c.setFillColor(fill)
        c.setStrokeColor(LINE)
        c.roundRect(px, py - card_h, card_w, card_h, 6, fill=1, stroke=1)
        c.setFillColor(INK)
        c.setFont("Helvetica-Bold", 10.5)
        c.drawString(px + 9, py - 16, root)
        c.setFont("Helvetica", 7.4)
        c.setFillColor(MUTED)
        c.drawString(px + 9, py - 31, route)
        wrap(c, note, px + 9, py - 43, card_w - 18, size=6.8, leading=8.0, color=BROWN if fill == CARD else BLUE)


def offer_table(c, x, y, width):
    rows = [
        ("Educator sample", "one theorem brief", "ready for review"),
        ("Designer packet", "visual grammar + diagrams", "license scoped"),
        ("Custom research", "new root family or proof path", "source gated"),
    ]
    headers = ["Use case", "Deliverable", "Boundary"]
    col_widths = [width * 0.26, width * 0.40, width * 0.34]
    row_h = 28
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.setFillColor(GREEN)
    c.rect(x, y - row_h, width, row_h, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 7.8)
    c.setFillColor(INK)
    cx = x
    for idx, header_text in enumerate(headers):
        c.drawString(cx + 5, y - 18, header_text)
        cx += col_widths[idx]
    for i, row in enumerate(rows):
        top = y - row_h * (i + 2)
        c.setFillColor(colors.white if i % 2 == 0 else PAPER)
        c.rect(x, top, width, row_h, fill=1, stroke=1)
        c.setFont("Helvetica", 7.3)
        c.setFillColor(INK)
        cx = x
        for idx, cell in enumerate(row):
            c.drawString(cx + 5, top + 10, cell)
            cx += col_widths[idx]


def arrow(c, x1, y1, x2, y2, color=BLUE):
    c.setStrokeColor(color)
    c.setLineWidth(1.4)
    c.line(x1, y1, x2, y2)
    c.line(x2, y2, x2 - 7, y2 + 4)
    c.line(x2, y2, x2 - 7, y2 - 4)


def proof_strip(c, x, y, width):
    steps = [
        ("Pythagoras", "p = a^2 + b^2"),
        ("Residue class", "p = 2 or 1 mod 4"),
        ("Gaussian norm", "N(a+bi)=p"),
        ("Atlas row", "rectangle or other route"),
    ]
    box_w = (width - 54) / 4
    for idx, (title, body) in enumerate(steps):
        px = x + idx * (box_w + 18)
        box(c, px, y, box_w, 50, title, body, GREEN if idx in (0, 3) else CARD)
        if idx < 3:
            arrow(c, px + box_w, y - 25, px + box_w + 16, y - 25)


def page_sample(c):
    margin, page_w, page_h = header(
        c,
        "Sample: When Is A Prime Root A Rectangle?",
        "ROOT - buyer-facing private sample",
        1,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 64
    left_w = width * 0.55
    right_x = margin + left_w + 28
    right_w = width - left_w - 28

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "The question")
    y = wrap(
        c,
        "Some square roots appear immediately as integer-sided rectangle diagonals. Others are still constructible, but need a different geometric route.",
        margin,
        top - 17,
        left_w,
        size=9.1,
        leading=11.3,
    )
    y -= 4
    for text in [
        "sqrt(13) is visible in a 2 by 3 rectangle.",
        "sqrt(7) is not an integer-rectangle diagonal.",
        "Both can still live inside a disciplined geometry packet.",
    ]:
        y = bullet(c, text, margin, y, left_w)

    box(
        c,
        right_x,
        top,
        right_w,
        84,
        "Sample theorem",
        "For prime p, sqrt(p) is an integer-rectangle diagonal iff p = 2 or p == 1 mod 4.",
        GREEN,
    )
    mini_rectangle(c, right_x + 22, top - 122, 60, 90, "1 by 2 -> sqrt(5)")
    mini_rectangle(c, right_x + 122, top - 122, 90, 60, "2 by 3 -> sqrt(13)")

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 475, "Atlas preview")
    sample_grid(c, margin, 454, width)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 272, "What the buyer gets")
    offer_table(c, margin, 255, width)

    c.setFillColor(CARD)
    c.setStrokeColor(colors.HexColor("#d4b28c"))
    c.roundRect(margin, 78, width, 70, 6, fill=1, stroke=1)
    c.setFont("Helvetica-Bold", 9)
    c.setFillColor(BROWN)
    c.drawString(margin + 12, 128, "What this is not")
    wrap(
        c,
        "This sample does not rank primes or sell numerology. It makes no symbolic, mystical, biological, medical, fertility, pregnancy, embryology, or developmental claim.",
        margin + 12,
        112,
        width - 24,
        size=7.8,
        leading=9.4,
    )
    c.showPage()


def page_custody(c):
    margin, page_w, page_h = header(
        c,
        "Proof Custody And Scope",
        "ROOT - buyer-facing private sample",
        2,
    )
    width = page_w - 2 * margin
    top = page_h - margin - 64

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, top, "Proof path")
    proof_strip(c, margin, top - 28, width)

    c.setFont("Helvetica-Bold", 11)
    c.drawString(margin, 514, "Source-hardened spine")
    y = 496
    for text in [
        "Conrad's Gaussian integer notes support norm, divisibility, Euclidean division, unique factorization, and two-square classification.",
        "Conrad's modular note supports Wilson's theorem and the square root of -1 modulo primes p == 1 mod 4.",
        "MIT OCW independently checks the Gaussian-prime classification and sum-of-squares corollary.",
    ]:
        y = bullet(c, text, margin, y, width * 0.62, size=8.0)

    box(
        c,
        margin + width * 0.66,
        514,
        width * 0.34,
        128,
        "Private sample",
        "This is buyer-facing in language, but still private. Public release needs final citation formatting, rights/licensing review, and portfolio visibility approval.",
        CARD,
    )

    c.setFont("Helvetica-Bold", 11)
    c.setFillColor(INK)
    c.drawString(margin, 302, "Position in ROOT")
    y = 284
    for text in [
        "Prime-root atlas: rectangle visibility for sqrt(p).",
        "Constructible-root sheet: square roots versus cuberoot(2).",
        "Negative Pell brief: period parity and norm equations.",
        "Together these show ROOT can move from visual curiosity to proof custody.",
    ]:
        y = bullet(c, text, margin, y, width, size=8.2)

    box(
        c,
        margin,
        148,
        width,
        66,
        "Delivery boundary",
        "A paid version should name audience, theorem depth, source standard, rights scope, revision count, and whether the output is classroom, editorial, workshop, or commercial-design material.",
        GREEN,
    )
    c.showPage()


def build():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    c = canvas.Canvas(str(OUT), pagesize=letter)
    page_sample(c)
    page_custody(c)
    c.save()
    print(OUT)


if __name__ == "__main__":
    build()
