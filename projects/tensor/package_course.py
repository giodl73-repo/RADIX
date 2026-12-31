"""Build the standalone browser course for local reading, without the Folio library."""

import io
import subprocess
import sys
from hashlib import sha256
from urllib.parse import unquote, urlsplit
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from check_lessons import ROOT
from check_study import Page


START = """TENSOR · 400 lessons in four volumes
RADIX, by Gio Della-Libera · https://github.com/giodl73-repo/RADIX
See LICENSE.md for content, software and attribution terms.

Extract this whole folder before opening index.html in your browser.
Keep the concepts folder and the style and script files beside the lessons.

Where to begin
  tensor-path.html     28 lessons from a price table to a tensor bound
  proof-path.html      16 lessons from seven columns to a proof for infinitely many primes
  output/pdf/two-ways-to-get-zero.pdf    Student sheet and teacher key at 47
  instructor.html      ten placement questions, worked answers and teaching plans
  curriculum.html      search every lesson by number, topic or title
  problem-book.html    Volume II, worked problems and workshops
  tensor-methods.html  Volume III, tensor methods and related subjects
  proof-book.html      Volume IV, proofs in algebra, analysis and geometry

The examples run locally. Links to books, papers and repositories need internet
access. Browser storage for files opened from disk varies. For shared progress
across guides, serve this extracted folder from one local address. If Python is
installed, run the following from this folder and use http://127.0.0.1:8858/

  python -m http.server 8858 --bind 127.0.0.1

Folio keeps its own route progress. This copy contains no personal checkmarks.
"""


def course_files():
    """Follow local resources from the home page and exclude unrelated files."""
    pending = [ROOT / "index.html"]
    files = {}
    while pending:
        path = pending.pop()
        key = path.relative_to(ROOT).as_posix()
        if key in files:
            continue
        if path.suffix not in {".html", ".css", ".js"} and key != "output/pdf/two-ways-to-get-zero.pdf":
            raise ValueError(f"Review the linked file before packaging it: {key}")
        files[key] = path.read_bytes()
        if path.suffix == ".html":
            for link in Page(path).links:
                url = urlsplit(link)
                if url.scheme or url.netloc or not url.path:
                    continue
                pending.append((path.parent / unquote(url.path)).resolve())
    expected = {p.relative_to(ROOT).as_posix() for glob in ("*.html", "concepts/*.html")
                for p in ROOT.glob(glob)}
    missing = expected - files.keys()
    if missing:
        raise ValueError(f"Pages unreachable from the home page: {sorted(missing)}")
    files["START-HERE.txt"] = START.encode("utf-8")
    files["LICENSE.md"] = (ROOT.parents[1] / "LICENSE.md").read_bytes()
    return files


def main():
    for script in ("check_lessons.py", "check_study.py", "verify_examples.py"):
        subprocess.run([sys.executable, str(ROOT / script)], check=True)
    files = course_files()
    stream = io.BytesIO()
    with ZipFile(stream, "w") as archive:
        for name in sorted(files):
            member = ZipInfo("TENSOR/" + name, date_time=(1980, 1, 1, 0, 0, 0))
            member.create_system = 3
            member.external_attr = 0o100644 << 16
            archive.writestr(member, files[name], compress_type=ZIP_DEFLATED, compresslevel=9)
    with ZipFile(stream) as check:
        for name, content in files.items():
            if check.read("TENSOR/" + name) != content:
                raise ValueError(f"Archive does not match the source: {name}")
    data = stream.getvalue()
    target = ROOT / "TENSOR-400.zip"
    target.write_bytes(data)
    print(f"{target.name} · {len(files)} files · {len(data)} bytes · SHA-256 {sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
