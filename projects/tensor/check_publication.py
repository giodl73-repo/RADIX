"""Verify asset bytes, route order, references and fallbacks in a TENSOR export."""

import argparse
import json
from collections import Counter
from hashlib import sha256
from pathlib import Path

from bs4 import BeautifulSoup

from check_lessons import Curriculum, ROOT


def check_lesson(work, doc, rendition, md, figures, is_new):
    source = ROOT / (work.removeprefix("tensor.lesson.") + ".html")
    digest = sha256(source.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
    if digest != rendition["source_sha256"]:
        raise ValueError(f"Stale edition for {work}")
    live, still = doc.select_one("main[data-folio-live]"), doc.select_one("noscript main")
    if not live or not still:
        raise ValueError(f"Missing interactive or script-free edition in {work}")
    inline = {a["data-folio-link"] for a in live.select("a[data-folio-link]")}
    if inline != set(rendition["links"]):
        raise ValueError(f"HTML and catalog links disagree in {work}")
    if 'class="second-case"' in source.read_text(encoding="utf-8-sig"):
        for main in (live, still):
            if (len(main.select("svg")) != 2 or not main.select_one(".second-case figcaption")
                    or not main.select_one(".second-case details.explain p")
                    or main.select_one("details[open]")):
                raise ValueError(f"Incomplete foundation comparison in {work}")
        if len(figures) != 2 or "**Check your reasoning**" not in md:
            raise ValueError(f"Text edition lacks the second example in {work}")
    if live.select_one(".static-answer"):
        if not still.select_one(".static-answer:not([hidden])") or still.select_one("fieldset"):
            raise ValueError(f"Missing script-free result in {work}")
    if not is_new:
        return
    for main in (live, still):
        if (len(main.select("svg")) != len(figures) or len(main.select("math")) != 1 or
                not main.select_one("details.solution p") or main.select_one("details[open]")):
            raise ValueError(f"Missing image, formula or solution in {work}")
    if md.count(chr(96)*3+"math") != 1 or md.count("**Worked answer**") != 1:
        raise ValueError(f"Text edition incomplete for {work}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--drive-folder", type=Path, required=True)
    parser.add_argument("--catalog", type=Path, required=True)
    args = parser.parse_args()
    root = args.drive_folder.resolve()
    catalog = json.loads(args.catalog.read_text(encoding="utf-8-sig"))
    rows = catalog["rows"]
    counts = Counter(row["section"] for row in rows)
    if catalog["schema"] != "folio.drive-markdown.v1" or counts != {
            "Lessons": 400, "Concepts": 400, "Routes": 43}:
        raise ValueError(f"Unexpected schema or counts: {counts}")
    known = {row["work_id"] for row in rows}
    if len(known) != len(rows):
        raise ValueError("Duplicate work identity")
    curriculum = Curriculum()
    curriculum.feed((ROOT / "curriculum.html").read_text(encoding="utf-8-sig"))
    lesson_ids = ["tensor.lesson." + Path(name).stem for name in curriculum.lessons]
    if [r["work_id"] for r in rows if r["section"] == "Lessons"] != lesson_ids:
        raise ValueError("Lesson order in catalog differs from the curriculum")
    route_data = json.loads((ROOT / "study-routes.json").read_text(encoding="utf-8"))
    sequences = {"tensor.route." + unit["id"]: lesson_ids[10*unit["unit"]-10:10*unit["unit"]]
                 for unit in route_data["units"]}
    for key in ("path", "proof_path"):
        path = route_data[key]
        sequences["tensor.route." + path["id"]] = [
            lesson_ids[n-1] for stop in path["stops"] for n in stop["lessons"]]
    actual = set()
    assets = Counter()
    refs = {}

    def verify(record, kind):
        path = (root / record["path"]).resolve()
        if not path.is_relative_to(root):
            raise ValueError(f"Invalid path {path}")
        data = path.read_bytes()
        digest = sha256(data).hexdigest()
        if (len(data) != record["bytes"] or digest != record["sha256"] or
                not path.stem.endswith(digest[:16])):
            raise ValueError(f"Asset does not match its binding: {path}")
        assets[kind] += 1
        return data

    for row in rows:
        work = row["work_id"]
        md = verify(row, "Markdown").decode("utf-8")
        rendition = row["portable_html"]
        data = verify(rendition, "HTML")
        if rendition["schema"] != "folio.lesson-html.v1" or len(data) > 2*1024*1024:
            raise ValueError(f"Invalid HTML edition in {work}")
        doc = BeautifulSoup(data.decode("utf-8"), "html.parser")
        if doc.select_one('script[src], link, iframe, base, embed, form, [data-standalone]'):
            raise ValueError(f"Unexpected external resource or standalone control in {work}")
        for field in ("links", "related"):
            targets = rendition.get(field, [])
            if len(targets) > 40 or len(set(targets)) != len(targets) or set(targets) - known:
                raise ValueError(f"Invalid {field} list in {work}")
        links = rendition["links"]
        refs[work] = set(links)
        covers = row.get("cover_images", {})
        if row["section"] in ("Lessons", "Routes") and set(covers) != {"full", "thumbnail"}:
            raise ValueError(f"Missing cover pair in {work}")
        for variant, image in covers.items():
            verify(image, variant)
        figures = row.get("inline_images", {})
        for relative, image in figures.items():
            verify(image, "PNG")
            if relative not in md:
                raise ValueError(f"Unused figure {relative} in {work}")
        if row["section"] == "Lessons":
            check_lesson(work, doc, rendition, md, figures, work in lesson_ids[100:])
        elif row["section"] == "Concepts" and set(links).intersection(lesson_ids[300:]):
            if not doc.select_one("main section h2") or "## Example" not in md:
                raise ValueError(f"Missing worked example in {work}")
        elif row["section"] == "Routes":
            if not rendition.get("sequence") or not links or set(links) - set(lesson_ids):
                raise ValueError(f"Invalid lesson checklist in {work}")
            if work in sequences and links != sequences[work]:
                raise ValueError(f"Route order disagrees with the study guide in {work}")
            actual.update(links)
    if set(sequences) - known or actual != set(lesson_ids):
        raise ValueError("Missing route or lesson outside the route network")
    linked = {key for key, links in refs.items()
              if key.startswith("tensor.concept.") and links & set(lesson_ids[100:])}
    if len(linked) != 300:
        raise ValueError("Expected 300 new concepts with worked applications")
    for concept in linked:
        if len(refs[concept]) != 1 or any(concept not in refs[lesson] for lesson in refs[concept]):
            raise ValueError(f"New concept lacks a reciprocal lesson link: {concept}")
    print(f"Verified {len(known)} works, {sum(assets.values())} asset bindings and "
          f"{len(actual)} lessons in ordered routes. {dict(assets)}")


if __name__ == "__main__":
    main()
