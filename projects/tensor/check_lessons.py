"""Check that every linked TENSOR lesson has a current, passing rubric score."""

import json
from hashlib import sha256
from html.parser import HTMLParser
from pathlib import Path


ROOT = Path(__file__).resolve().parent
DIMENSIONS = (
    "reason_to_read", "through_line", "worked_example", "graphics",
    "prerequisites", "practice", "correctness", "browser_use",
)
MINIMUM_TOTAL = 24
MINIMUM_REQUIRED_DIMENSION = 3
LESSONS_PER_UNIT = 10
UNITS = 40


class Curriculum(HTMLParser):
    """Collect lesson slots from the ordered lists in the curriculum."""

    def __init__(self):
        super().__init__()
        self.in_list = False
        self.unit_ids = []
        self.starts = []
        self.item_links = []
        self.unit_lengths = []
        self.slots = 0
        self.lessons = []

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag == "section" and attributes.get("id", "").startswith("unit-"):
            self.unit_ids.append(attributes["id"])
        if tag == "ol":
            self.in_list = True
            self.starts.append(attributes.get("start", "1"))
            self.unit_lengths.append(0)
        if self.in_list and tag == "li":
            self.slots += 1
            self.unit_lengths[-1] += 1
            self.item_links.append(0)
        if self.in_list and tag == "a":
            self.lessons.append(attributes.get("href", ""))
            if self.item_links:
                self.item_links[-1] += 1

    def handle_endtag(self, tag):
        if tag == "ol":
            self.in_list = False


def check_lesson(name, review):
    problems = []
    page = ROOT / name
    if not page.is_file():
        return ["lesson page is missing"], None
    revision = sha256(page.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
    if revision != review.get("reviewed_sha256"):
        problems.append("page changed since its last scorecard")

    dimensions = review.get("dimensions", {})
    if set(dimensions) != set(DIMENSIONS):
        problems.append("scorecard must contain the eight rubric dimensions")
        return problems, None

    scores = {}
    for key in DIMENSIONS:
        rating = dimensions[key]
        score = rating.get("score")
        if type(score) is not int or not 0 <= score <= 4:
            problems.append(f"{key} must be an integer from 0 to 4")
            continue
        if not str(rating.get("evidence") or "").strip():
            problems.append(f"{key} is missing evidence")
        scores[key] = score
    if len(scores) != len(DIMENSIONS):
        return problems, None

    total = sum(scores.values())
    if total < MINIMUM_TOTAL:
        problems.append(f"total below {MINIMUM_TOTAL}/32")
    for key in ("reason_to_read", "correctness"):
        if scores[key] < MINIMUM_REQUIRED_DIMENSION:
            problems.append(f"{key} below {MINIMUM_REQUIRED_DIMENSION}/4")
    if review.get("blockers"):
        problems.extend(f"open blocker: {finding}" for finding in review["blockers"])
    if not str(review.get("next_check") or "").strip():
        problems.append("missing next review check")
    return problems, total


def main():
    curriculum = Curriculum()
    curriculum.feed((ROOT / "curriculum.html").read_text(encoding="utf-8-sig"))
    registry = json.loads((ROOT / "lesson-scores.json").read_text(encoding="utf-8-sig"))
    failures = []
    expected = UNITS * LESSONS_PER_UNIT
    if curriculum.slots != expected or len(curriculum.lessons) != expected:
        failures.append(f"expected {expected} lessons, found {curriculum.slots} slots "
                        f"with {len(curriculum.lessons)} links")
    if curriculum.item_links != [1] * expected:
        failures.append("each lesson slot needs exactly one link")
    if curriculum.unit_ids != [f"unit-{i + 1}" for i in range(UNITS)]:
        failures.append("unit anchors are missing or out of order")
    if curriculum.unit_lengths != [LESSONS_PER_UNIT] * UNITS:
        failures.append(f"every unit needs {LESSONS_PER_UNIT} lesson slots")
    if curriculum.starts != [str(i + 1) for i in range(0, expected, LESSONS_PER_UNIT)]:
        failures.append("lesson numbering must be continuous across units")
    if len(curriculum.lessons) != len(set(curriculum.lessons)):
        failures.append("a lesson page is linked more than once in the curriculum")
    for name in sorted(set(curriculum.lessons) - set(registry)):
        failures.append(f"{name}: no scorecard")
    for name in sorted(set(registry) - set(curriculum.lessons)):
        failures.append(f"{name}: scorecard has no curriculum link")

    passed = 0
    for name in curriculum.lessons:
        if name not in registry:
            continue
        problems, total = check_lesson(name, registry[name])
        if problems:
            failures.extend(f"{name}: {problem}" for problem in problems)
        else:
            passed += 1
            print(f"{total:2}/32  {name}")
    print(f"\n{passed}/{len(curriculum.lessons)} linked lessons pass. "
          f"{curriculum.slots - len(curriculum.lessons)} slots remain planned.")
    for failure in failures:
        print(f"FAIL {failure}")
    return bool(failures)


if __name__ == "__main__":
    raise SystemExit(main())
