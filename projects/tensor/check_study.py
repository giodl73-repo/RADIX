"""Check the study guides, lesson links and concept directory with Python 3.12."""

import json
from collections import Counter
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit

from check_lessons import Curriculum, ROOT


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.name = path.relative_to(ROOT).as_posix()
        self.ids = []
        self.links = []
        self.tags = Counter()
        self.reveals = []
        self.articles = {}
        self.article = None
        self.in_list = False
        self.items = []
        self.math_targets = 0
        self.illustrations = 0
        self.feed(path.read_text(encoding="utf-8-sig"))

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        self.tags[tag] += 1
        if attrs.get("id"):
            self.ids.append(attrs["id"])
        if tag == "article" and attrs.get("id"):
            self.article = attrs["id"]
            self.articles[self.article] = []
        if tag == "ol":
            self.in_list = True
        if tag == "a" and (href := attrs.get("href")):
            self.links.append(href)
            if self.in_list:
                self.items.append(href)
            if self.article:
                self.articles[self.article].append(href)
        if tag == "link" and attrs.get("rel") == "stylesheet":
            self.links.append(attrs["href"])
        if tag == "script" and attrs.get("src"):
            self.links.append(attrs["src"])
        if tag == "details":
            self.reveals.append((attrs.get("class"), "open" in attrs))
        if tag == "svg" and attrs.get("aria-label") and attrs.get("role") == "img":
            self.illustrations += 1
        if "data-tex-display" in attrs:
            self.math_targets += 1

    def handle_endtag(self, tag):
        if tag == "article":
            self.article = None
        if tag == "ol":
            self.in_list = False


def check():
    pages = {p.relative_to(ROOT).as_posix(): Page(p) for pattern in ("*.html", "concepts/*.html")
             for p in ROOT.glob(pattern)}
    problems = []
    references = 0
    for name, page in pages.items():
        if len(page.ids) != len(set(page.ids)):
            problems.append(f"{name} contains a duplicate HTML id")
        for href in page.links:
            url = urlsplit(href)
            if url.scheme or url.netloc:
                continue
            references += 1
            path = ROOT / name
            target = (path.parent / unquote(url.path)).resolve() if url.path else path
            if not target.is_relative_to(ROOT) or not target.is_file():
                problems.append(f"{name} has a missing local target {href}")
                continue
            key = target.relative_to(ROOT).as_posix()
            if url.fragment and (key not in pages or unquote(url.fragment) not in pages[key].ids):
                problems.append(f"{name} links to an unknown anchor {href}")

    curriculum = Curriculum()
    curriculum.feed((ROOT / "curriculum.html").read_text(encoding="utf-8-sig"))
    names = curriculum.lessons
    for volume, offset in (("problem-book.html", 100), ("tensor-methods.html", 200),
                           ("proof-book.html", 300)):
        if pages[volume].items != names[offset:offset+100]:
            problems.append(f"{volume} does not have the curriculum order")
    metadata = json.loads((ROOT / "study-routes.json").read_text(encoding="utf-8"))
    if [row["unit"] for row in metadata["units"]] != list(range(11, 41)):
        problems.append("The unit guide needs one route per new unit")
    if len({row["id"] for row in metadata["units"]}) != 30:
        problems.append("Repeated study route")
    for key, path, lengths in (("path", "tensor", 7), ("proof_path", "proof", 4)):
        stops = metadata[key]["stops"]
        numbers = [n for stop in stops for n in stop["lessons"]]
        if (len(stops) != lengths or len(set(numbers)) != 4 * lengths or
                any(len(stop["lessons"]) != 4 for stop in stops)):
            problems.append(f"Expected {lengths} stops of four distinct lessons on the {path} path")
        track = "#" + path + "-track"
        path_steps = [names[n-1] + track for n in numbers]
        if pages[path + "-path.html"].items != path_steps:
            problems.append(f"The standalone {path} path and Folio sequence disagree")
        for index, n in enumerate(numbers):
            page = pages[names[n-1]]
            adjacent = [href for href in page.links if href.endswith(track)]
            required = [path_steps[i] for i in (index-1, index+1) if 0 <= i < len(path_steps)]
            if adjacent != required or track[1:] not in page.ids:
                problems.append(f"Incorrect {path} path links in {page.name}")
    if names[100] not in pages[names[99]].links:
        problems.append("The first capstone needs a link to Volume II")

    # These compact pages acquired a second case and an illustrated explanation.
    expanded = {*range(2, 11), *range(58, 91), *range(94, 101)}
    for n, name in enumerate(names[:100], 1):
        page = pages[name]
        if len({x for x in page.links if x.startswith("concepts/")}) < 2:
            problems.append(f"{name} needs first-use concept links")
        if n in expanded and (page.reveals != [("explain", False), (None, False)]
                              or page.illustrations != 2 or page.tags["figcaption"] != 2):
            problems.append(f"{name} needs both illustrated cases and separate answers")
        if n in expanded and names[n] not in page.links:
            problems.append(f"{name} skips its successor")

    directory = Counter(link for link in pages["index.html"].links
                        if link.startswith("concepts/") and "#" in link)
    cards = {f"{name}#{anchor}": links for name, page in pages.items()
             if name.startswith("concepts/") for anchor, links in page.articles.items()}
    if len(cards) != 400 or len({key.split("#")[1] for key in cards}) != len(cards):
        problems.append("Expected 400 unique portable concept identities")
    if directory != Counter(cards.keys()):
        problems.append("Every concept needs exactly one entry in the home directory")

    chart_count = 0
    all_used = set()
    for n, name in enumerate(names[100:], 101):
        page = pages[name]
        unit = (n-1)//10 + 1
        route = metadata["units"][unit-11]["id"]
        concept_links = [x for x in page.links if x.startswith("concepts/")]
        current = [x for x in concept_links if x.startswith(f"concepts/book-{route}.html#")
                   and "../" + name in cards.get(x, [])]
        if len(set(concept_links)) < 2 or len(set(current)) != 1:
            problems.append(f"{name} needs a new card, a return link and a refresher")
        if n > 300 and (not current or concept_links[0] not in current):
            problems.append(f"{name} should lead with its own concept before the proof")
        all_used.update(current)
        if page.reveals != [("compare", False), ("hint", False), ("solution", False)]:
            problems.append(f"{name} must let readers predict, get a hint and check the solution")
        if page.tags["summary"] != 3 or page.tags["math"] != page.math_targets or not page.math_targets:
            problems.append(f"{name} is missing a disclosure label or a typeset equation")
        if page.illustrations < 2 or page.tags["svg"] != page.illustrations or (
                page.tags["figcaption"] != page.illustrations):
            problems.append(f"{name} needs labelled, captioned comparisons")
        chart_count += page.illustrations
        if n < len(names) and names[n] not in page.links:
            problems.append(f"{name} skips its successor")
        if n > 101 and names[n-2] not in page.links:
            problems.append(f"{name} skips its predecessor")
    if len(all_used) != 300:
        problems.append("The lesson-to-concept relationships are incomplete")
    print(f"Checked {len(pages)} pages, {references} local links, {len(cards)} concepts, "
          f"{len(expanded)} expanded foundation lessons, {chart_count} illustrations "
          f"in Volumes II–IV, 28 tensor path steps and 16 proof path steps.")
    return problems


if __name__ == "__main__":
    errors = check()
    for error in errors:
        print(f"FAIL {error}")
    raise SystemExit(bool(errors))
