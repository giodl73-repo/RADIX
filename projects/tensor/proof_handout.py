"""Render the optional, two-page workshop companion with ReportLab."""

from argparse import ArgumentParser
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import letter
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas


ROOT = Path(__file__).resolve().parent
OUTPUT = ROOT / "output" / "pdf" / "two-ways-to-get-zero.pdf"
WIDTH, HEIGHT = letter
LEFT, RIGHT = 44, WIDTH - 44
INK = "#153b34"
TEAL = "#086553"
RUST = "#9d411e"
FADE = "#edf3eb"
GREY = "#9baea5"
LIGHT = "#f9eee2"
WHITE = "#ffffff"


def handout(fonts, destination):
    for family, file in (("Text", "segoeui.ttf"), ("Bold", "segoeuib.ttf"),
                         ("Title", "georgiab.ttf")):
        pdfmetrics.registerFont(TTFont(family, str(fonts / file)))
    destination.parent.mkdir(parents=True, exist_ok=True)
    doc = Canvas(str(destination), pagesize=letter, invariant=1, pageCompression=1)
    doc.setTitle("Two ways to get zero | TENSOR · Volume IV")
    doc.setCreator("TENSOR workshop publisher")
    doc.setAuthor("TENSOR / RADIX")
    doc.setSubject("Local Euler factors, a two-page workshop and answer key")

    def label(x, y, value, size=11, face="Text", color=INK, align="left", limit=None):
        value = str(value)
        w = pdfmetrics.stringWidth(value, face, size)
        if limit is not None and w > limit:
            raise ValueError(f"Line too long ({w} > {limit}): {value}")
        doc.setFillColor(HexColor(color))
        doc.setFont(face, size)
        paint = {"left": doc.drawString, "center": doc.drawCentredString, "right": doc.drawRightString}
        paint[align](x, HEIGHT-y, value)

    def rule(x, y, x2, y2, color=GREY, stroke=0.6):
        doc.setStrokeColor(HexColor(color))
        doc.setLineWidth(stroke)
        doc.line(x, HEIGHT-y, x2, HEIGHT-y2)

    def panel(x, y, w, h, color=FADE):
        doc.setFillColor(HexColor(color))
        doc.roundRect(x, HEIGHT-y-h, w, h, 5, fill=1, stroke=0)

    def paragraph(x, y, value, w=522, size=11.4, gap=15.5):
        line = ""
        for word in value.split():
            trial = (line + " " + word).strip()
            if line and pdfmetrics.stringWidth(trial, "Text", size) > w:
                label(x, y, line, size, limit=w)
                y += gap
                line = word
            else:
                line = trial
        if line:
            label(x, y, line, size, limit=w)
        return y

    def frame(number, heading, subtitle):
        rule(LEFT, 32, RIGHT, 32, TEAL, 3)
        label(LEFT, 52, "TENSOR    /    IV     +     WORKSHOP 400", 9.5, "Bold", TEAL)
        label(RIGHT, 52, "STUDENT SHEET" if number == 1 else "TEACHER KEY", 9.5, "Bold", RUST, "right")
        label(LEFT, 88, heading, 29, "Title", limit=520)
        label(LEFT, 112, subtitle, 11.5, limit=520)
        rule(LEFT, 748, RIGHT, 748)
        label(LEFT, 766, "RADIX   /   TENSOR    ·    Arithmetic geometry and modular forms", 9, "Bold", TEAL)
        label(RIGHT, 766, f"{number}   /   2", 9, "Bold", RUST, "right")

    def exercise(y, i, heading, text, lines):
        label(LEFT, y, str(i).zfill(2), 12, "Bold", RUST)
        label(LEFT+26, y, heading, 14, "Title", limit=432)
        label(RIGHT, y, "2 PTS", 9.6, "Bold", TEAL, "right")
        end = paragraph(LEFT+26, y+18, text, 495, 11.4, 15.3)
        for r in range(lines):
            rule(LEFT+26, end+23+18*r, RIGHT, end+23+18*r)
        return end+23+18*(lines-1)

    def table(y, answers):
        cells = [
            ("Input x", list(range(7))),
            ("Target x³ − x", [0, 0, 6, 3, 4, 1, 0]),
            ("Heights c(x)", [1, 1, 0, 0, 2, 2, 1] if answers else [""]*7),
        ]
        for j, (title, row) in enumerate(cells):
            ty = y+24*j
            panel(LEFT, ty, 119, 22, INK if j == 0 else FADE)
            label(LEFT+10, ty+15, title, 10.6, "Bold", WHITE if j == 0 else INK)
            for i, entry in enumerate(row):
                x = 167+i*57.5
                panel(x, ty, 55.5, 22, INK if j == 0 else LIGHT if j == 2 else FADE)
                label(x+27.75, ty+15, entry, 11, "Bold", WHITE if j == 0 else INK, "center")

    frame(1, "Two ways to get zero", "Prove a match at the prime 47. Keep the curve count separate from the product calculation.")
    label(LEFT, 140, "Warm up at seven", 14, "Title")
    paragraph(LEFT, 159, "How many y solve y² = x³ − x above each x? The squares modulo 7 are 0, 1, 2 and 4. "
              "Fill the bottom row, then circle two opposite inputs whose columns look different but add to two.")
    table(186, False)
    panel(LEFT, 270, RIGHT-LEFT, 92)
    label(LEFT+13, 288, "GIVEN FOR THIS ARGUMENT", 9.5, "Bold", TEAL)
    paragraph(LEFT+13, 306, "At an odd prime p, a target b has 1 + χ(b) square roots. The sign χ is 1 for a nonzero "
              "square, −1 for a nonsquare and 0 at zero. Use χ(uv) = χ(u)χ(v). If p leaves remainder 3 modulo 4, "
              "then χ(−1) = −1.", 495, 10.8, 14)
    label(LEFT+13, 348, "Both local denominators have the form 1 − aT + pT². Identify a on each side.",
          10.8, "Bold", limit=494)
    y = exercise(388, 1, "Pair the columns", "Set p = 47 and f(x) = x³ − x. Explain why c(x) + c(−x) = 2. "
                 "Can both columns in a pair have height one? Count the nonzero pairs.", 2)
    assert y < 471
    y = exercise(490, 2, "Complete the curve", "Count the fixed input, then add the point at infinity. "
                 "Show why Y²Z = X³ − XZ² has just one projective point with Z = 0. Find the total N and the curve parameter a = 48 − N.", 2)
    assert y < 571
    y = exercise(590, 3, "Read the product independently", "Start with q. For each m = 1, 2, 3, … multiply by (1 − q⁴ᵐ)²(1 − q⁸ᵐ)². "
                 "Which exponents can occur? Explain why later factors cannot change the coefficient a of q⁴⁷.", 1)
    assert y < 661
    y = exercise(679, 4, "Compare, then test at five", "Write the common denominator at 47. At 5 the curve has eight points including infinity. "
                 "Compute both parameters at 5. Which claim fails, agreement or vanishing?", 1)
    if y > 743:
        raise ValueError(f"Student worksheet ends too low at {y}")
    doc.showPage()

    frame(2, "A proof in two columns", "Give one point for each named step. The first computation counts heights. The second counts powers.")
    label(LEFT, 140, "Check the small case", 14, "Title")
    table(154, True)
    # Pair the inputs in a diagram, preserving their original numbering.
    for i, (a, b) in enumerate(((1, 6), (2, 5), (3, 4))):
        left, right = 194.75+57.5*a, 194.75+57.5*b
        low = 265-12*i
        doc.setStrokeColor(HexColor(TEAL if i % 2 == 0 else RUST))
        doc.setLineWidth(1.3)
        doc.bezier(left, HEIGHT-228, left, HEIGHT-low, right, HEIGHT-low, right, HEIGHT-228)
    label(194.75, 245, "fixed", 9, "Bold", RUST, "center")
    paragraph(LEFT, 283, "Opposite pairs contribute 1 + 1, 0 + 2 and 0 + 2. The fixed input adds one height. "
              "The resulting seven affine points become eight after adding infinity.")
    panel(LEFT, 320, 255, 192)
    panel(313, 320, 255, 192, LIGHT)
    label(57, 344, "01 + 02   /   Curve", 14, "Title", TEAL)
    label(326, 344, "03   /   Product", 14, "Title", RUST)
    left = paragraph(57, 366, "Negation changes f to −f. Since 47 has remainder 3, χ(−1) = −1. Paired signs "
                     "sum to zero. At ±1 both targets vanish, giving one height each. The 46 nonzero inputs give 23 pairs.", 227, 10.9, 14.4)
    left = paragraph(57, left+21, "Zero has one height. At Z = 0 we need X = 0. "
                     "Scale nonzero Y to 1 to get [0:1:0].", 227, 10.9, 14.4)
    right = paragraph(326, 366, "Every exponent selected from the factors is divisible by four. "
                      "The initial q shifts every total to 1 modulo 4. But 47 leaves remainder 3.", 227, 10.9, 14.4)
    right = paragraph(326, right+21, "For m ≥ 12 the first possible increase is at least 48. "
                      "Those factors can supply only their constant term at degree 47.", 227, 10.9, 14.4)
    if max(left, right) > 480:
        raise ValueError((left, right))
    label(57, 496, "N = 46 + 1 + 1 = 48.   a = 0.", 11.4, "Bold", TEAL)
    label(326, 496, "No such power occurs.   a = 0.", 11.4, "Bold", RUST)
    label(LEFT, 541, "04   /   Same denominator, different explanations", 14, "Title")
    paragraph(LEFT, 562, "At 47 both give 1 + 47T². Its reciprocal is the Euler factor. At 5 the curve gives 6 − 8 = −2. "
              "From the product only q(1 − q⁴)² matters through degree five, giving −2 again. "
              "The denominator is 1 + 2T + 5T². Agreement survives at 5. Vanishing fails.")
    rule(LEFT, 615, RIGHT, 615)
    label(LEFT, 637, "Award eight points", 13, "Title")
    for i, (name, items) in enumerate([
        ("01", "Sign argument with paired roots. Count of 23 pairs."),
        ("02", "Fixed input and unique point at infinity. Completed count and trace."),
        ("03", "Exponents modulo four. Finite cutoff and the missing coefficient."),
        ("04", "Common denominator at 47. Two values at 5 and the scope of the claim."),
    ]):
        label(LEFT, 656+17*i, name, 10, "Bold", RUST)
        label(LEFT+24, 656+17*i, items, 10.7)
    label(LEFT, 734, "Further reading    363 · Sign of −1     /     394 · Curve     /     395-397 · Form 32.2.a.a (LMFDB)",
          9.4, "Text", TEAL, limit=524)
    doc.showPage()
    doc.save()


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--fonts", type=Path, required=True, help="Directory with Georgia Bold and Segoe UI")
    parser.add_argument("--output", type=Path, default=OUTPUT)
    args = parser.parse_args()
    handout(args.fonts, args.output)
    print(args.output)
