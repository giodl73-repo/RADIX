"""Export scored TENSOR pages as a Folio Drive Markdown collection."""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from html import escape
from io import BytesIO
from pathlib import Path
from urllib.parse import urlencode, urlsplit

from bs4 import BeautifulSoup
from markdownify import markdownify
from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parent
PAGES = "https://github.com/giodl73-repo/RADIX/tree/main/projects/tensor"
ROUTES = [
    ("first-class", "First class: one polynomial from two routes",
     ["one-curve", "euler-factor", "frobenius"],
     "Start here for a three-lesson orientation. Count curve points, match a modular coefficient, and use the shared polynomial to predict a new count."),
    ("foundations", "Integers, algebra, and proof",
     ["euler-product", "euclid-algorithm", "residue-tables", "prime-field-inverses", "ideals-and-quotients",
      "polynomial-evaluation", "symmetry-actions", "linear-maps-basics", "matrix-invariants", "arithmetic-workshop"],
     "Foundation route. Refresh divisibility, residue arithmetic, quotients, symmetry, and matrices before the main sequence."),
    ("primes", "Prime-wave seminar",
     ["euler-product", "complex-powers", "dirichlet-convergence", "infinite-euler-product", "prime-power-weights", "analytic-continuation", "functional-equation", "critical-line", "one-zero-pair", "zeta-waves", "primes-workshop"],
     "Main sequence, first stop. Build the Euler product and use zeta zeros to interpret waves in weighted prime-power counts."),
    ("geometry", "Algebraic geometry by examples",
     ["coordinate-rings", "evaluation-maps", "extension-of-scalars", "integral-reduction", "projective-coordinates",
      "smoothness", "one-curve", "local-rings", "curve-morphisms", "geometry-workshop"],
     "Main sequence, second stop. Turn an equation into a ring, move between fields, and count points on a completed curve."),
    ("finite-fields", "Finite fields, Frobenius, and zeta",
     ["quadratic-finite-field", "finite-field-squares", "frobenius", "frobenius-orbits", "frobenius-trace", "extension-count-recurrence", "hasse-bound", "curve-zeta", "curve-zeta-roots", "extension-count-workshop"],
     "Main sequence, third stop. Build a larger finite field and use Frobenius to explain and predict its curve point counts."),
    ("modular-forms", "Modular forms and L-functions",
     ["upper-half-plane", "modular-weight-level", "modular-q-series", "modular-cusps", "modular-hecke", "modular-newforms", "euler-factor", "local-euler-factors", "euler-product-l-function", "modularity-workshop"],
     "Main sequence, fourth stop. Learn the symmetry rule behind a modular form, then return to its matching Euler factor."),
    ("precision", "Local arithmetic and jets",
     ["padic-valuation", "padic-distance", "integer-jets", "graded-layers", "hensel-simple-root", "hensel-vanishing-derivative", "ordinary-taylor-jets", "p-derivation", "witt-coordinates", "filtration-workshop"],
     "Main sequence, fifth stop. Measure divisibility at one prime, turn it into a distance, and read a residue tower one digit at a time."),
    ("representations", "Representations and Langlands",
     ["matrix-representations", "representation-characters", "representation-tensors", "galois-actions", "adeles-restricted-product",
      "modular-to-automorphic", "unramified-local-parameters", "local-global-langlands", "dual-groups-functoriality", "langlands-dictionary-workshop"],
     "Main sequence, sixth stop. Understand the different objects that supply matching data at an unramified place."),
    ("shtukas", "Function fields and shtukas",
     ["curve-function-field", "function-field-closed-points", "local-parameter-series", "laurent-lattices", "bundle-gluing",
      "hecke-modification-point", "shtuka-legs", "shtuka-moduli-cohomology", "function-field-langlands", "shtuka-workshop"],
     "Main sequence, seventh stop. Build local modifications of bundles and see what Frobenius adds to the shtuka diagram."),
    ("geometric-langlands", "Geometric Langlands and spectra",
     ["local-systems-monodromy", "geometric-hecke-duality", "geometric-langlands-question", "higgs-local-matrices",
      "spectral-curve-polynomial", "hitchin-map-coefficients", "lagrangian-subspaces", "generic-hitchin-fibers",
      "three-spectra", "spectral-curve-workshop"],
     "Main sequence, eighth stop. Compare Hecke eigenobjects with local systems, then compute a spectral curve."),
    ("tensor", "From matrices to arithmetic tensor geometry",
     ["tensor-slices", "shared-bit", "tensor-maps", "wire-product-cost", "independent-tensor-powers",
      "archimedean-congruence-errors", "read-adelic-comparison", "audit-lean-declaration", "wire-bound-application",
      "tensor-research-capstone"],
     "Parallel tensor track. Build placed tensors, reproduce a cost calculation, and audit a claim from the sources.")
]
ROUTE_PATHS = {
    "foundations": ("Where this route fits",
                    "Use these lessons as a refresher before the Prime-wave seminar or the geometry route. "
                    "Bring quotients and evaluation into geometry, and bring matrix invariants into Frobenius.",
                    ("first-class", "primes", "geometry")),
    "representations": ("Where this route fits",
                        "Start with matrices and use them to restate the match in the modular forms route. "
                        "Continue to function fields to see how the arithmetic side is constructed in a geometric setting.",
                        ("modular-forms", "shtukas")),
    "shtukas": ("Where this route fits",
                "Bring the local rings from geometry and the language of unramified data from representations. "
                "The related geometric Langlands route uses modifications in a different geometric setting.",
                ("geometry", "representations", "geometric-langlands")),
    "geometric-langlands": ("Where this route fits",
                            "Bring Hecke modifications from the shtuka route and matrix invariants from the foundations. "
                            "Use the spectral-curve workshop to distinguish the separate geometric and zeta examples.",
                            ("shtukas", "foundations", "primes")),
    "first-class": ("Where to go after the first class",
                    "For the full explanation, start with the Prime-wave seminar, then follow Algebraic geometry by examples, "
                    "Finite fields, Frobenius, and zeta, and Modular forms and L-functions. The first class borrows lessons from those later topics "
                    "so you can see the destination early.",
                    ("primes", "geometry", "finite-fields", "modular-forms")),
    "primes": ("Where this route fits",
               "This is the first stop in the main sequence. First Class gives a quick example of the destination. "
               "Algebraic geometry by examples comes next and shows how to obtain a local factor from a curve.",
               ("first-class", "geometry")),
    "geometry": ("Where this route fits",
                 "The Prime-wave seminar assembles local factors into a global function. Here you learn how to get "
                 "local data from a curve. Continue to Finite fields, Frobenius, and zeta to see how those data predict extension counts.",
                 ("primes", "finite-fields")),
    "finite-fields": ("Where this route fits",
                      "Start after Algebraic geometry by examples. The counts you learned to compute there now "
                      "become traces and extension counts. Continue to Modular forms and L-functions to learn about the other side of the match.",
                      ("geometry", "modular-forms")),
    "modular-forms": ("Where this route fits",
                      "The finite-fields route explained the polynomial from the point-count side. Here you build up "
                      "the symmetry and series on the modular-form side. First Class gives a short view of the match.",
                      ("finite-fields", "first-class", "precision", "representations")),
    "precision": ("Where this route fits",
                  "After assembling a global function prime by prime, fix one prime and study what precision means there. "
                  "Compare the residue tower with the powers of a local parameter in Algebraic geometry by examples. "
                  "Later, the same idea of successive layers will help you read the arithmetic tensor geometry material.",
                  ("modular-forms", "geometry", "representations")),
    "tensor": ("Where this route fits",
               "Take this parallel track once you are comfortable with matrices and linear maps. "
               "It supplies tensor vocabulary for the arithmetic tensor geometry unit. "
               "Use Algebraic geometry by examples for the separate background in rings and curves that the research unit also needs.",
               ("geometry",)),
}
ROUTE_ART = {"first-class": "convergence", "primes": "wave", "geometry": "curve",
             "finite-fields": "orbits", "modular-forms": "upper-plane", "precision": "precision", "tensor": "tensor",
             "foundations": "prime", "representations": "convergence", "shtukas": "curve", "geometric-langlands": "roots"}

PRIME_WAVE_GUIDE = [
    ("What field of math is this?",
     "This is analytic number theory: we use tools from analysis, including infinite series, complex functions, "
     "and oscillations, to answer questions about integers and primes. Our object is the Riemann zeta function. "
     "Our arithmetic question is how regularly prime powers occur. The explicit formula is the bridge between the two."),
    ("Why start here if the goal is Langlands?",
     "Langlands is the unifying program this course is building toward. To understand what a correspondence "
     "matches, first learn how to package local data. For ζ, each prime p supplies a degree-one polynomial "
     "1−T. Substitute T=p raised to −s, take the reciprocal, and multiply over primes. This is the simplest "
     "L-function example: it comes from the trivial one-dimensional arithmetic representation. The product "
     "gives a global function whose analytic behavior can tell us about primes."),
    ("What you’ll recognize later",
     "The elliptic curve replaces 1−T with 1−aₚT+pT² at a good prime. You’ll compute aₚ from a point count, "
     "then see that a modular form gives the same coefficient. In a Langlands correspondence, the arithmetic "
     "and automorphic sides give matching local data. This seminar teaches what a local factor is, how factors "
     "assemble into an L-function, and how to keep a statement about that function separate from a matching theorem. "
     "Zeta-zero symmetry motivates a question about zeros; matching local data does not establish the Riemann hypothesis."),
    ("The question we’ll answer",
     "A count of prime powers jumps at particular integers. A finite sum of waves is smooth. "
     "How can the zeros of a function tell us about those jumps? By the end you’ll be able to "
     "explain where the jump weights come from, predict a wave’s period, and say what the plot can establish."),
    ("Start here",
     "You’ll use prime factorization, geometric series, and basic logarithms. The complex-power "
     "lesson introduces the rotation you need. Keep scratch paper handy, and try the prediction "
     "before moving each control. If the Euler product is new to you, begin with the first checklist item."),
    ("1. Build the staircase",
     "Start with Factorization, then use Complex Powers and Convergence to understand the terms "
     "and their tails. The Infinite Euler Product justifies the prime-by-prime construction. "
     "Prime-Power Weights then explains why a derivative turns those factors into jumps of log p. "
     "Checkpoint: explain why 12 appears in the ζ series but contributes no jump."),
    ("2. Find the wave in a zero",
     "Continuation gets ζ into the strip where its defining series no longer converges. "
     "The Functional Equation explains the symmetry there, and the Critical Line lesson separates "
     "that symmetry from the Riemann hypothesis. Isolate One Pair of Zeros and calculate its period. "
     "Checkpoint: say what the real part controls and what the imaginary part controls."),
    ("3. Read the plot and test your explanation",
     "Combine several pairs in Waves in the Primes. Compare their smooth sum with the staircase "
     "near a jump. In the final workshop, interpret an unseen plot before opening the eight-point "
     "answer key. A useful stopping point is six points with an explanation of why ten pairs cannot decide the hypothesis."),
    ("The next three steps toward Langlands",
     "First, use One Curve and Frobenius to build a local polynomial from geometry and predict new counts. "
     "Second, use Two Routes to One Euler Factor to see that the modular form yields that same polynomial. "
     "Third, in the Representations and Langlands unit, learn how the Galois and automorphic representations "
     "supply the local data. The goal is to be able to say what is matched at a place before reading a general correspondence."),
]

GEOMETRY_GUIDE = [
    ("What field of math is this?",
     "Algebraic geometry studies the solutions to polynomial equations through their rings and maps. "
     "When the fields and their prime reductions carry number-theoretic information, the subject becomes arithmetic geometry. "
     "This route uses one elliptic curve as a running example so you can see what each new definition does."),
    ("Why this route follows the primes",
     "The primes route starts with a factor at each prime and assembles them into zeta. "
     "Here you learn to produce local data from geometry. At a good prime p, reduce the curve, count its points, "
     "and form the trace p+1 minus that count. Frobenius packages that trace into a local polynomial. "
     "The modular form yields the same polynomial, a first example of the kind of matching that Langlands seeks."),
    ("1. Turn an equation into algebra",
     "Begin with coordinate rings, then read a point as a rule for evaluating expressions. "
     "Checkpoint: use y=x² to explain why xy and x³ agree on the curve and can differ off it."),
    ("2. Change the arithmetic",
     "Extension of scalars adds coefficients while retaining the equation. Integral reduction sends integers to remainders. "
     "Checkpoint: explain why the equation u²=2 gains points over the reals, and why reducing modulo 5 cannot make sense of 1/5."),
    ("3. Complete the curve and count",
     "Projective coordinates add the point at infinity. Use partial derivatives to detect a singularity, then count points in One Curve. "
     "Checkpoint: explain why modulo 5 there are seven grid points but eight points on the completed curve."),
    ("4. Zoom in, then change coordinates",
     "Use a local ring to keep only the functions defined near a point. Truncate in a parameter to connect "
     "that local picture to Local arithmetic and jets. Then follow points forward and pull functions back "
     "in the morphisms lesson. Checkpoint: explain why a translation preserves counts over a finite field."),
    ("5. Rebuild a fresh curve and produce a local factor",
     "In the geometry workshop, recover an equation from its ring, change coordinates, and count the completed "
     "curve modulo 5. Work independently modulo 7, then check the eight-point key. Use the completed count "
     "in Frobenius and the Euler-factor comparison. In the later shtuka unit, "
     "recognize a local parameter as the tool for measuring order at a place of a function field."),
]
FINITE_FIELDS_GUIDE = [
    ("Why study larger finite fields?",
     "In the geometry unit you counted points over a prime field. The same equation can gain points over a larger "
     "field, just as it can gain points when you pass from the rationals to the reals. Arithmetic geometry asks "
     "what pattern connects these counts. Start here if you want to see that pattern emerge from actual arithmetic."),
    ("1. Make room for a missing root",
     "Build the field with nine elements by adjoining a square root of 2 to the field with three elements. "
     "Checkpoint: explain why the coefficient grid has nine places and why every nonzero element has an inverse."),
    ("2. Count by hand, then look for a map",
     "Use a square grid to count the same completed curve over fields with three and nine elements. "
     "Then see how Frobenius interprets extension counts as fixed-point counts. "
     "Checkpoint: explain why a point in a two-cycle is fixed by the second iterate."),
    ("3. Tell which extension contains a point",
     "Follow cycles of lengths one, two, and three. Use divisibility of the extension degree to decide "
     "which cycles contribute. Checkpoint: use the counts in degrees two and four to recover the number "
     "of points that first appear in degree four."),
    ("4. Predict the count without enumerating",
     "Use a completed count to compute the Frobenius trace. Combine it with the determinant, then "
     "use the resulting two-term recurrence to predict point counts. Checkpoint: explain why the "
     "equal counts at 5 and 7 give different counts over their quadratic extensions."),
    ("5. Check how far the count can move",
     "Use Hasse’s bound to rule out impossible counts. Then see how the sizes of the Frobenius eigenvalues "
     "give the same constraint over extensions. Checkpoint: explain why passing the bound alone cannot "
     "confirm a count."),
    ("6. Package the counts and read the roots",
     "Put every extension count into the logarithm of the curve zeta function. Then locate the zeros and poles. "
     "Checkpoint: explain why the eigenvalues have size √p and the zeta zeros have size 1/√p."),
    ("7. Predict a count over a cubic extension",
     "Work from the geometry workshop’s base count to its cubic-extension count, then check it using the zeta "
     "function. Explain how many Frobenius three-cycles that count records. Aim for eight out of ten "
     "on the worked key."),
    ("How this brings you closer to Langlands",
     "A local polynomial packages the Frobenius data that govern extension counts. In the modular forms unit "
     "you'll compare it with a polynomial supplied by a modular form. Matching local data at good primes is one "
     "concrete example of the kind of correspondence Langlands studies."),
]
MODULAR_FORMS_GUIDE = [
    ("1. Move the input",
     "Plot the upper half-plane and apply translation and inversion. Checkpoint: explain why a matrix "
     "with determinant one keeps the imaginary part positive."),
    ("2. Compare the values",
     "Use level to decide which matrices a form must obey. Use weight to calculate the multiplier. "
     "Checkpoint: explain why translation preserves the value and leads to a series in q."),
    ("3. Compute coefficients and read the boundary",
     "Calculate the coefficient at 5 from the product for the level-32 form. Then see why a zero constant term "
     "means vanishing at infinity. Checkpoint: explain why checking one cusp does not check every cusp."),
    ("4. Read the Hecke eigenvalue",
     "Apply the coefficient rule at 5, then use normalization to explain why the first output coefficient "
     "is the eigenvalue. Checkpoint: explain why doubling the form changes the coefficients but leaves the eigenvalue fixed."),
    ("5. Match the local data",
     "Return to Two Routes to One Euler Factor to compare the prime-indexed eigenvalue with the trace from the curve. "
     "The goal is to explain "
     "how the form supplies the same local polynomial that the finite-fields route obtains from the curve."),
    ("6. Assemble the global function",
     "Compare the local polynomial at 2 with the one at 7, then expand the Euler product into a Dirichlet series. "
     "Checkpoint: explain why the coefficient at 25 uses one factor while 65 uses two."),
    ("7. Make the match at a new prime",
     "Calculate at 17 by counting points and by extracting a coefficient from the form. Build the shared "
     "Euler factor, then explain the difference between an example and the full modularity theorem. "
     "Aim for eight out of ten on the worked key."),
]
PRECISION_GUIDE = [
    ("1. Measure a difference",
     "Count powers of a prime in an integer, then do the same for the difference of two integers. "
     "Checkpoint: explain why 31 is closer than 7 to 4 in the 3-adic distance."),
    ("2. Keep all compatible residues",
     "Construct the inverse of 2 one residue at a time. The completion keeps the whole compatible "
     "tower. Checkpoint: show why the inverse modulo 243 reduces to the inverse modulo 81."),
    ("3. Read one extra layer",
     "In Jet Filtrations for Integers, keep finitely many layers and lift a polynomial root one digit. "
     "Then separate a digit from its carry using the associated graded layers. Checkpoint: explain why adding "
     "9 and 18 gives zero in layer two while the sum has a nonzero digit in layer three."),
    ("4. Solve for a correction digit",
     "Lift a root of x squared minus two from modulo 7 to modulo 49 and then 343. "
     "Checkpoint: identify the coefficient that makes the correction unique. When it vanishes, "
     "explain why either all digits or none work at the next precision."),
    ("5. Compare with ordinary Taylor jets",
     "Use a displacement from a point as the local parameter. Keep the value, slope, and higher coefficients "
     "by choosing a truncation. Checkpoint: explain what is forgotten modulo the cube of the displacement, "
     "and compare that with what is forgotten modulo 27."),
    ("6. Compare arithmetic operators",
     "Compute a first p-derivation and its correction term for addition. Then add two Witt vectors via "
     "ghost coordinates. In the final workshop compare arithmetic depth with modular weight and level."),
]
ADVANCED_GUIDES = {
    "foundations": [
        ("Build the arithmetic tools", "Start from factorization, learn to preserve the gcd, then practice "
         "arithmetic with residues and inverses. Use quotient rings to impose a relation you can test."),
        ("Move from arithmetic to linear algebra", "Turn a rotation into a group action, then read a matrix "
         "by its columns. Checkpoint: compute trace and determinant before following Frobenius."),
    ],
    "representations": [
        ("From symmetries to invariants", "Represent group elements by matrices, then use trace and tensor "
         "products to compare actions. Checkpoint: calculate the character of a permutation action."),
        ("Build the dictionary", "Read Galois actions and adeles, then compare the unramified polynomial on "
         "both sides. In the workshop distinguish a local example from the global theorem."),
    ],
    "shtukas": [
        ("Build the local vocabulary", "Distinguish a function field from a local ring, then calculate one "
         "residue field and one lattice quotient."),
        ("Add the Frobenius arrow", "Glue bundles, make a modification at a marked point, and identify the "
         "extra isomorphism in a shtuka. Checkpoint: compare the degrees of the endpoints."),
    ],
    "geometric-langlands": [
        ("Read the geometric question", "Compute monodromy, compare geometrically modified bundles, and "
         "locate the local system and Hecke eigenobject on their respective spaces."),
        ("Compute a spectral cover", "Turn a local Higgs matrix into a polynomial, then distinguish the "
         "Hitchin base from its fiber. In the workshop check a repeated eigenvalue and a smooth branch."),
    ],
    "tensor": [
        ("Build a placed tensor", "Read a coefficient table, position its factors, and compare two wire "
         "products. Checkpoint: explain what changes when a placement moves."),
        ("Reproduce and audit", "Keep real and local errors distinct, read the quantifiers in a comparison "
         "statement, and document the status of a pinned Lean declaration. Finish with a reproducible calculation."),
    ],
}
VARIANTS = {
    "euler-product": "prime", "prime-power-weights": "prime", "zeta-waves": "wave",
    "complex-powers": "wave", "dirichlet-convergence": "prime", "infinite-euler-product": "prime",
    "analytic-continuation": "wave", "functional-equation": "roots", "critical-line": "roots",
    "one-zero-pair": "wave", "primes-workshop": "wave",
    "coordinate-rings": "curve", "evaluation-maps": "curve", "one-curve": "curve",
    "extension-of-scalars": "curve", "integral-reduction": "curve", "projective-coordinates": "curve",
    "smoothness": "curve", "local-rings": "curve", "curve-morphisms": "curve", "geometry-workshop": "curve",
    "quadratic-finite-field": "curve", "finite-field-squares": "curve",
    "frobenius": "roots", "frobenius-orbits": "roots", "frobenius-trace": "roots",
    "extension-count-recurrence": "roots", "hasse-bound": "roots", "curve-zeta": "roots", "curve-zeta-roots": "roots", "extension-count-workshop": "roots", "upper-half-plane": "upper-plane", "modular-weight-level": "upper-plane",
    "modular-q-series": "wave", "modular-cusps": "upper-plane", "modular-hecke": "upper-plane", "modular-newforms": "upper-plane",
    "local-euler-factors": "curve", "euler-product-l-function": "prime", "modularity-workshop": "convergence", "euler-factor": "roots", "integer-jets": "precision", "padic-valuation": "precision", "padic-distance": "precision", "graded-layers": "precision", "hensel-simple-root": "precision",
    "hensel-vanishing-derivative": "precision", "ordinary-taylor-jets": "curve",
    "tensor-slices": "tensor", "tensor-maps": "tensor", "shared-bit": "tensor",
}


def volume_for(lesson_number):
    """Map a lesson to the corresponding hundred-lesson volume."""
    return ("I", "II", "III", "IV")[(lesson_number - 1) // 100]


def teaching_routes(curriculum, numbers):
    """Use the listed lessons for each unit, preserving all existing route IDs."""
    routes = list(ROUTES)
    paths = dict(ROUTE_PATHS)
    guides = {
        "primes": PRIME_WAVE_GUIDE, "geometry": GEOMETRY_GUIDE,
        "finite-fields": FINITE_FIELDS_GUIDE, "modular-forms": MODULAR_FORMS_GUIDE,
        "precision": PRECISION_GUIDE, **ADVANCED_GUIDES,
    }
    units = json.loads((ROOT / "study-routes.json").read_text(encoding="utf-8"))
    if [entry["unit"] for entry in units["units"]] != list(range(11, 41)):
        raise ValueError("Expected a route for each unit from 11 through 40")
    unit_ids = {entry["unit"]: entry["id"] for entry in units["units"]}
    art = {}
    route_examples = {}
    for entry in units["units"]:
        unit = entry["unit"]
        name = entry["id"]
        section = curriculum.find(id=f"unit-{unit}")
        if section.h2.get_text(strip=True) != f'{unit}. {entry["title"]}':
            raise ValueError(f"Unit {unit} disagrees with its route")
        volume = volume_for(10 * unit)
        title = f'{unit} · {entry["title"]}'
        members = [Path(a["href"]).stem for a in section.select("ol li a")]
        routes.append((name, title, members, f'Volume {volume} · {entry["intro"]}'))
        previous = entry["base"]
        following = unit_ids.get(unit + 1)
        related = [previous]
        if following and following != previous:
            related.append(following)
        if unit in (12, 20, 21, 24, 25, 26, 30):
            related.append("tensor-path")
        if unit in (31, 37, 40):
            related.append("proof-path")
        paths[name] = ("What this field contributes", entry["field"], tuple(related))
        guides[name] = [
            ("Start here", entry["first"]), ("Work through the change", entry["middle"]),
            ("Bring the ideas together", entry["last"]), ("Ready to teach?", entry["checkpoint"]),
            ("Use the workshop", "Predict the second diagram before revealing it. Try the final "
             "workshop before looking at the hint. Aim for six of eight points and a clear "
             "explanation of the assumptions. Revisit the comparison behind any missed step."),
        ]
        art[name] = entry["art"]
        route_examples[name] = members[0]

    # Make the continuation discoverable from the existing foundation routes.
    for parent, extras in {
        "first-class": ("trace-lab", "tensor-path", "proof-path"),
        "foundations": ("tensor-path", "symmetry-lab"),
        "primes": ("wave-lab",), "geometry": ("fibers-lab",),
        "finite-fields": ("trace-lab", "square-characters"), "modular-forms": ("zeta-lab", "prime-proof"),
        "precision": ("lift-lab",), "representations": ("symmetry-lab", "reciprocity-lab"),
        "shtukas": ("legs-lab",), "geometric-langlands": ("spectral-lab",),
        "tensor": ("tensor-path", "tensor-rank-lab", "comparison-lab", "tensor-frames"),
    }.items():
        heading, description, links = paths[parent]
        paths[parent] = heading, description, links + extras

    by_number = {v: k for k, v in numbers.items()}
    answers = {}
    short_paths = [
        ("path", "tensor", 231,
         ("tensor", "tensor-rank-lab", "tensor-frames", "network-lab",
          "comparison-lab", "langlands-capstone")),
        ("proof_path", "curve", 301,
         ("proof-tools", "square-characters", "prime-proof", "determinant-proofs", "tensor-path")),
    ]
    for index, (key, motif, example, related) in enumerate(short_paths, 1):
        path = units[key]
        name = path["id"]
        members = [by_number[n] for stop in path["stops"] for n in stop["lessons"]]
        routes.insert(index, (name, path["title"], members, path["intro"]))
        paths[name] = ("Where this path leads", path["field"], related)
        guides[name] = [
            (f'{i} · {stop["title"]}', stop["guide"] + " Read lessons " +
             ", ".join(str(n) for n in stop["lessons"]) + ". " + stop["prompt"])
            for i, stop in enumerate(path["stops"], 1)]
        answers[name] = [(stop["title"], stop["answer"]) for stop in path["stops"]]
        art[name] = motif
        route_examples[name] = by_number[example]
    return routes, paths, guides, art, route_examples, answers



def lesson_id(name):
    return "tensor.lesson." + Path(name).stem


def concept_id(anchor):
    return "tensor.concept." + anchor


def folio_link(identity):
    return "/#" + urlencode({"collection": "tensor", "kind": "markdown", "id": identity})


def payload(root, relative, data, **extra):
    digest = hashlib.sha256(data).hexdigest()
    path = Path(relative)
    path = path.with_stem(path.stem + "-" + digest[:16])
    destination = root / path
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists():
        if destination.read_bytes() != data:
            raise ValueError(f"Existing payload differs from its digest: {destination}")
    else:
        destination.write_bytes(data)
    return {"path": path.as_posix(), "bytes": len(data), "sha256": digest, **extra}


def cover(root, name, title, fonts, *, route=False, number=None, example=None, artwork=None):
    image = Image.new("RGB", (768, 960), "#f7f1e2")
    draw = ImageDraw.Draw(image)
    ink, green, rust = "#173c34", "#085c4e", "#9b4827"
    draw.rectangle((0, 0, 768, 85), fill=ink)
    label = "TENSOR  /  ROUTE" if route else "TENSOR  /  LESSON"
    if number:
        label += "  " + str(number)
    draw.text((54, 28), label, fill="white", font=fonts[0])
    lines = []
    for word in title.split():
        candidate = (lines[-1] + " " + word) if lines else word
        if lines and draw.textlength(candidate, font=fonts[1]) <= 650:
            lines[-1] = candidate
        else:
            lines.append(word)
    if len(lines) > 4 or any(draw.textlength(line, font=fonts[1]) > 660 for line in lines):
        raise ValueError(f"Cover title needs editing: {title}")
    for i, line in enumerate(lines):
        draw.text((54, 132 + 63 * i), line, fill=ink, font=fonts[1])
    draw.rounded_rectangle((54, 408, 714, 870), radius=34, fill="#e3eee0")
    kind = artwork or (ROUTE_ART[name] if route else VARIANTS.get(name, "roots"))
    if example:
        # Reuse a reviewed diagram at its own aspect ratio. This also keeps
        # the navigation image identifiable in a small thumbnail.
        with Image.open(example) as graphic:
            graphic = graphic.convert("RGB")
            graphic.thumbnail((626, 424), Image.Resampling.LANCZOS)
            image.paste(graphic, (384 - graphic.width // 2, 639 - graphic.height // 2))
    elif kind == "convergence":
        for y, color in ((521, green), (755, rust)):
            draw.line([(130, y), (280, y), (475, 638), (617, 638)], fill=color, width=10)
            draw.ellipse((114, y - 16, 146, y + 16), fill=color)
        draw.polygon([(625, 638), (591, 615), (591, 661)], fill=ink)
    elif kind == "orbits":
        for bounds, color in (((118, 510, 375, 767), green), ((400, 510, 657, 767), rust)):
            draw.ellipse(bounds, outline=color, width=9)
            x1, y1, x2, y2 = bounds
            for x, y in (((x1 + x2) // 2, y1), ((x1 + x2) // 2, y2)):
                draw.ellipse((x - 14, y - 14, x + 14, y + 14), fill=color)
    elif kind == "upper-plane":
        draw.line([(110, 768), (655, 768)], fill="#9daea1", width=5)
        draw.line([(217, 820), (217, 457)], fill="#9daea1", width=5)
        draw.arc((130, 486, 650, 900), 207, 315, fill=green, width=10)
        draw.ellipse((196, 520, 232, 556), fill=green)
        draw.ellipse((510, 522, 546, 558), fill=rust)
    elif kind == "wave":
        from math import sin
        draw.line([(87 + x, 638 + 35 * sin(x / 22) + 20 * sin(x / 9)) for x in range(594)],
                  fill=green, width=8)
    elif kind == "prime":
        draw.line([(95, 790), (180, 790), (180, 724), (260, 724), (260, 675),
                   (345, 675), (345, 609), (459, 609), (459, 542), (556, 542),
                   (556, 479), (671, 479)], fill=green, width=11)
    elif kind == "curve":
        draw.line([(95, 778), (681, 778)], fill="#9daea1", width=4)
        draw.line([(384 + x, 778 - x * x / 275) for x in range(-277, 278)], fill=green, width=9)
        for x in (-185, 185):
            y = 778 - x * x / 275
            draw.ellipse((374 + x, y - 10, 394 + x, y + 10), fill=rust)
    elif kind == "precision":
        for i, digit in enumerate("2112"):
            x = 100 + 143 * i
            draw.rounded_rectangle((x, 553, x + 126, 713), radius=14,
                                   fill=green if i >= 2 else "#f9f4e7")
            draw.text((x + 63, 630), digit, anchor="mm", fill="white" if i >= 2 else ink, font=fonts[1])
    elif kind == "tensor":
        triangle = [(178, 746), (593, 746), (385, 502), (178, 746)]
        draw.line(triangle, fill=green, width=9)
        for x, y in triangle[:3]:
            draw.ellipse((x-15, y-15, x+15, y+15), fill=rust)
    else:
        draw.line([(160, 639), (608, 639)], fill="#9daea1", width=4)
        draw.line([(384, 448), (384, 830)], fill="#9daea1", width=4)
        draw.ellipse((223, 478, 545, 800), outline=green, width=8)
        for y in (508, 770):
            draw.ellipse((275, y-14, 303, y+14), fill=rust)

    identity = "tensor.route." + name if route else lesson_id(name)
    rows = {}
    for variant, size in (("full", (768, 960)), ("thumbnail", (320, 400))):
        output = BytesIO()
        resized = image if image.size == size else image.resize(size, Image.Resampling.LANCZOS)
        resized.save(output, format="JPEG", quality=87, optimize=True)
        rows[variant] = payload(root, f"Covers/{identity}/{variant}.jpg", output.getvalue(),
                                mime="image/jpeg", width=size[0], height=size[1])
    return rows


def lesson_text(path, registered, figures, drive_folder, concepts):
    soup = BeautifulSoup(path.read_text(encoding="utf-8-sig"), "html.parser")
    title = soup.h1.get_text(" ", strip=True)
    lead = soup.h1.find_next_sibling("p").get_text(" ", strip=True)
    main = soup.main
    inline_images = {}
    pictures = main.select("svg")
    if figures and pictures:
        directory = figures / path.stem
        reviewed = (directory / "reviewed-sha256.txt").read_text(encoding="utf-8").strip()
        if reviewed != registered[path.name]["reviewed_sha256"]:
            raise ValueError(f"Re-capture the figures for {path.name}")
        for index, svg in enumerate(pictures):
            png = directory / f"{index}.png"
            with Image.open(png) as picture:
                width, height = picture.size
            reference = f"figures/{path.stem}-{index + 1}.png"
            inline_images[reference] = payload(
                drive_folder, f"Figures/{lesson_id(path.name)}/{index + 1}.png",
                png.read_bytes(), mime="image/png", width=width, height=height,
            )
            img = soup.new_tag("img", src=reference)
            img["alt"] = svg.title.get_text(" ", strip=True) if svg.title else (
                svg.get("aria-label") or f"Figure {index + 1} for {title}")
            svg.replace_with(img)
    for widget in main.select("script, svg, input, select, button, fieldset, output, noscript, label"):
        widget.decompose()
    for table in main.select("table"):
        if not table.find("td"):
            table.decompose()
    equations = {}
    for tag in main.select("[data-tex], [data-tex-display]"):
        key = f"FOLIOFORMULAPLACEHOLDER{len(equations)}END"
        if "data-tex-display" in tag.attrs:
            equations[key] = "```math\n" + tag["data-tex-display"] + "\n```"
            tag.clear()
            tag.append(key)
        else:
            equations[key] = r"\(" + tag["data-tex"] + r"\)"
            tag.replace_with(key)
    for tag in main.select("sup, sub"):
        text = tag.get_text("", strip=True)
        tag.replace_with(("^(" if tag.name == "sup" else "_(") + text + ")")
    for link in main.find_all("a", href=True):
        parsed = urlsplit(link["href"])
        if parsed.scheme or parsed.netloc or not parsed.path:
            continue
        if identity := lesson_reference(link["href"], registered, concepts):
            link["href"] = folio_link(identity)
        else:
            link["href"] = PAGES + "/" + link["href"]
    for summary in main.select("summary"):
        summary.name = "strong"
    for link in main.select(".book-links a"):
        link.wrap(soup.new_tag("p"))
    body = markdownify(str(main), heading_style="ATX", bullets="-").strip()
    for key, tex in equations.items():
        body = body.replace(key, tex)
    return title, lead, inline_images, f"# {title}\n\n{lead}\n\n{body}\n\n[Interactive browser lesson source]({PAGES}/{path.name})\n"


def lesson_reference(href, registered, concepts):
    parsed = urlsplit(href)
    if parsed.scheme or parsed.netloc:
        return None
    if parsed.path in registered:
        return lesson_id(parsed.path)
    if parsed.path.startswith("concepts/") and parsed.fragment:
        if (parsed.path, parsed.fragment) not in concepts:
            raise ValueError(f"Unregistered concept reference: {href}")
        return concept_id(parsed.fragment)
    return None


def portable_lesson(source, snapshot_directory, revision, registered, concepts):
    """Build one edition with an interactive lesson and a script-free default state."""
    if (snapshot_directory / "reviewed-sha256.txt").read_text(encoding="utf-8").strip() != revision:
        raise ValueError(f"Re-capture the portable edition for {source.name}")
    original = BeautifulSoup(source.read_text(encoding="utf-8-sig"), "html.parser")
    captured = BeautifulSoup((snapshot_directory / "rendered.html").read_text(encoding="utf-8"), "html.parser")
    formulas = json.loads((snapshot_directory / "math.json").read_text(encoding="utf-8"))
    mathml = {(formula["tex"], formula["display"]): formula["mathml"] for formula in formulas}

    lesson = BeautifulSoup('<!doctype html><html lang="en" data-folio-edition=""><head></head><body></body></html>', "html.parser")
    lesson.head.append(lesson.new_tag("meta", charset="utf-8"))
    lesson.head.append(lesson.new_tag("meta", attrs={"name":"viewport", "content":"width=device-width, initial-scale=1"}))
    lesson.head.append(original.title.extract())
    stylesheet = lesson.new_tag("style")
    stylesheet.string = (ROOT / "course.css").read_text(encoding="utf-8-sig")
    lesson.head.append(stylesheet)
    for style in original.select("style"):
        lesson.head.append(style.extract())

    def prepare(section, interactive=False):
        for link in section.select("a[href]:not([href^='#'])"):
            identity = lesson_reference(link["href"], registered, concepts)
            if interactive and identity:
                link["href"] = folio_link(identity)
                link["data-folio-link"] = identity
            else:
                link.unwrap()
        for element in section.select("[data-tex], [data-tex-display]"):
            display = "data-tex-display" in element.attrs
            tex = element["data-tex-display" if display else "data-tex"]
            element.clear()
            element.append(BeautifulSoup(mathml[tex, display], "html.parser"))
            if display:
                element["class"] = [*element.get("class", []), "lesson-equation"]

    # The standalone shortcut and checkbox are replaced by Folio's own route.
    for node in original.select("[data-standalone]"):
        node.decompose()
    if original.select_one("script[src]"):
        raise ValueError(f"Portable scripts must be inline: {source.name}")
    scripts = [script.extract() for script in original.select("script")]
    header = original.header.extract()
    for nav in header.select("nav"):
        nav.decompose()
    prepare(header)
    lesson.body.append(header)
    live = original.main.extract()
    live["data-folio-live"] = ""
    prepare(live, interactive=True)
    lesson.body.append(live)

    still = captured.main.extract()
    for node in still.select("script,input,select,button,label,noscript,[data-standalone]"):
        node.decompose()
    for fieldset in still.select("fieldset"):
        fieldset.decompose()
    # Live controls replace the starting result. Restore it when scripts are off.
    for result in still.select(".static-answer[hidden]"):
        del result["hidden"]
    for node in still.select("[id]"):
        node["id"] = "still-" + node["id"]
    for node in still.select("[aria-labelledby],[aria-describedby],a[href^='#']"):
        for attr in ("aria-labelledby","aria-describedby"):
            if attr in node.attrs:
                node[attr] = " ".join("still-" + part for part in node[attr].split())
        if node.get("href", "").startswith("#"):
            node["href"] = "#still-" + node["href"][1:]
    for footer in still.select(".book-links"):
        footer.decompose()
    prepare(still)
    fallback = lesson.new_tag("noscript")
    style = lesson.new_tag("style")
    style.string = "[data-folio-live]{display:none}"
    fallback.append(style)
    fallback.append(still)
    lesson.body.append(fallback)

    for script in scripts:
        lesson.body.append(script)
    reader = lesson.new_tag("script")
    reader.string = (ROOT / "folio-reading.js").read_text(encoding="utf-8-sig")
    lesson.body.append(reader)
    return str(lesson).encode()


def portable_reference(title, category, description, steps=(), guide=(), answers=()):
    """Use the lesson theme for short references and ordered routes."""
    theme = (ROOT / "course.css").read_text(encoding="utf-8-sig")
    reader = (ROOT / "folio-reading.js").read_text(encoding="utf-8-sig")
    sections = "".join(f"<section><h2>{escape(heading)}</h2><p>{escape(text)}</p></section>"
                       for heading, text in guide)
    if answers:
        sections += "<section><h2>Check your explanations</h2>" + "".join(
            f"<details><summary>{escape(heading)}</summary><p>{escape(answer)}</p></details>"
            for heading, answer in answers) + "</section>"
    entries = "".join(f"<li>{escape(step)}</li>" for step in steps)
    contents = (f"<section><h2>Read in this order</h2><ol>{entries}</ol></section>"
                if steps else "")
    if category.startswith("Volume ") or answers:
        theme += ("\nheader h1, h2, p{overflow-wrap:anywhere}header h1{font-size:clamp(2rem,5vw,3.2rem)}"
                  "details{padding:.7rem 0;border-top:1px solid var(--line)}"
                  "summary{cursor:pointer;font-weight:650;color:var(--link)}")
    return (
        '<!doctype html><html lang="en" data-folio-edition><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        f"<title>{escape(title)} · TENSOR</title><style>{theme}</style></head>"
        f'<body><header><div class="shell"><p>{escape(category)}</p><h1>{escape(title)}</h1></div></header>'
        f'<main class="shell"><p>{escape(description)}</p>{sections}{contents}</main><script>{reader}</script></body></html>'
    ).encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--drive-folder", type=Path, required=True)
    parser.add_argument("--catalog", type=Path, required=True)
    parser.add_argument("--fonts", type=Path, required=True, help="Directory with Georgia fonts")
    parser.add_argument("--figures", type=Path, help="Reviewed lesson snapshots from capture_folio_snapshot.cjs")
    args = parser.parse_args()
    subprocess.run([sys.executable, str(ROOT / "check_lessons.py")], check=True)
    scores = json.loads((ROOT / "lesson-scores.json").read_text(encoding="utf-8"))
    curriculum = BeautifulSoup((ROOT / "curriculum.html").read_text(encoding="utf-8"), "html.parser")
    fonts = (ImageFont.truetype(str(args.fonts / "georgia.ttf"), 23),
             ImageFont.truetype(str(args.fonts / "georgiab.ttf"), 48))
    rows = []
    titles = {}
    numbers = {Path(link["href"]).stem: i for i, link in
               enumerate(curriculum.select("section[id^=unit-] ol li a"), 1)}
    routes, paths, guides, artwork, examples, answers = teaching_routes(curriculum, numbers)
    previous = json.loads(args.catalog.read_text(encoding="utf-8-sig")) if args.catalog.exists() else {"rows":[]}
    if not args.figures and any(row.get("inline_images") for row in previous["rows"]):
        raise ValueError("This catalog has lesson figures; pass --figures to keep them in the reading copies.")
    concepts = {
        (path.relative_to(ROOT).as_posix(), card["id"])
        for path in (ROOT / "concepts").glob("*.html")
        for card in BeautifulSoup(path.read_text(encoding="utf-8-sig"), "html.parser").select("article[id]")
    }
    for unit in curriculum.select("section[id^=unit-]"):
        category = unit.h2.get_text(" ", strip=True).split(". ", 1)[1]
        for link in unit.select("ol li a"):
            name = link["href"]
            identity = lesson_id(name)
            title, lead, images, text = lesson_text(ROOT / name, scores, args.figures, args.drive_folder, concepts)
            stem = Path(name).stem
            number = numbers[stem]
            example = args.figures / stem / "0.png" if args.figures and number > 100 else None
            titles[stem] = f"{number} · {title}" if number > 100 else title
            rows.append(dict(work_id=identity, title=titles[stem], section="Lessons", category=category,
                             description=lead, byline="TENSOR / RADIX",
                             cover_images=cover(args.drive_folder, stem, title, fonts,
                                                number=number if number > 100 else None, example=example),
                             **({"inline_images": images} if images else {}),
                             **payload(args.drive_folder, f"Lessons/{identity}.md", text.encode())))

    previous_html = {item["work_id"]:item["portable_html"] for item in previous["rows"] if "portable_html" in item}
    for row in rows:
        identity = row["work_id"]
        stem = identity.removeprefix("tensor.lesson.")
        name = stem + ".html"
        revision = scores[name]["reviewed_sha256"]
        if args.figures:
            row["portable_html"] = payload(
                args.drive_folder, f"Lessons/{identity}.html",
                portable_lesson(ROOT / name, args.figures / stem, revision, scores, concepts),
                schema="folio.lesson-html.v1", source_sha256=revision,
                links=list(dict.fromkeys(
                    target for link in BeautifulSoup((ROOT / name).read_text(encoding="utf-8-sig"), "html.parser")
                    .select("main a[href]") if (target := lesson_reference(link["href"], scores, concepts))
                )),
            )
        elif identity in previous_html:
            rendition = previous_html[identity]
            if rendition.get("source_sha256") != revision:
                raise ValueError(f"{name} changed; supply fresh --figures snapshots")
            row["portable_html"] = rendition

    for path in sorted((ROOT / "concepts").glob("*.html")):
        soup = BeautifulSoup(path.read_text(encoding="utf-8-sig"), "html.parser")
        category = soup.h1.get_text(" ", strip=True)
        group_links = list(dict.fromkeys(lesson_id(link["href"].removeprefix("../"))
                       for link in soup.select('a[href^="../"]')
                       if link["href"].removeprefix("../") in scores))
        for card in soup.select("article[id]"):
            identity = concept_id(card["id"])
            applications = list(dict.fromkeys(lesson_id(link["href"][3:]) for link in
                                card.select('a[href^="../"]') if link["href"][3:] in scores))
            related = applications or group_links
            title = card.h3.get_text(" ", strip=True)
            description = card.p.get_text(" ", strip=True)
            text = f"# {title}\n\n{description}\n\n[Concept in the course source]({PAGES}/{path.relative_to(ROOT).as_posix()}#{card['id']})\n"
            examples_for_card = [("Example", p.get_text(" ", strip=True))
                                 for p in card.select("p.illustration")]
            for heading, example in examples_for_card:
                text += f"\n## {heading}\n\n{example}\n"
            concept_category = category
            if applications:
                app = applications[0].removeprefix("tensor.lesson.")
                volume = volume_for(numbers[app])
                concept_category = f"Volume {volume} · {category}"
                text += f"\n[Apply in {titles[app]}]({folio_link(applications[0])})\n"
            illustrated = payload(args.drive_folder, f"Concepts/{identity}.html",
                                  portable_reference(title, concept_category, description,
                                                     guide=examples_for_card),
                                  schema="folio.lesson-html.v1", links=related)
            rows.append(dict(work_id=identity, title=title, section="Concepts", category=category,
                             description=description, portable_html=illustrated,
                             **payload(args.drive_folder, f"Concepts/{identity}.md", text.encode())))

    route_titles = {name: title for name, title, _, _ in routes}
    for name, title, lessons, description in routes:
        identity = "tensor.route." + name
        steps = "\n".join(f"{i}. [{titles[lesson]}]({folio_link(lesson_id(lesson))})"
                          for i, lesson in enumerate(lessons, 1))
        guide = guides.get(name, ())
        heading, place, related = paths[name]
        guide = [(heading, place), *guide]
        related_links = " · ".join(f"[{route_titles[key]}]({folio_link('tensor.route.' + key)})" for key in related)
        notes = "".join(f"## {heading}\n\n{detail}\n\n" for heading, detail in guide)
        if name in answers:
            notes += "## Check your explanations\n\n" + "".join(
                f"**{heading}**\n\n{answer}\n\n" for heading, answer in answers[name])
        if name == "primes":
            notes += ("[Reference on the zeta example and the Langlands correspondence]"
                      "(https://www.maths.usyd.edu.au/u/geordie/LanglandsAndBezrukavnikov/AnnasNotes.pdf#page=5)\n\n")

        text = f"# {title}\n\n{description}\n\n{notes}## Related routes\n\n{related_links}\n\n## Read in this order\n\n{steps}\n"
        label = "Teaching route"
        if name in examples and name not in answers:
            volume = volume_for(numbers[lessons[0]])
            label = f"Volume {volume} · Teaching route"
        example = args.figures / examples[name] / "0.png" if args.figures and name in examples else None
        illustrated = payload(args.drive_folder, f"Routes/{identity}.html",
                              portable_reference(title, label, description, guide=guide,
                                                 answers=answers.get(name, ())),
                              schema="folio.lesson-html.v1", sequence=True,
                              links=[lesson_id(lesson) for lesson in lessons],
                              related=["tensor.route." + key for key in related])
        rows.append(dict(work_id=identity, title=title, section="Routes", category="Teaching routes",
                         description=description, portable_html=illustrated,
                         cover_images=cover(args.drive_folder, name, title, fonts, route=True,
                                            artwork=artwork.get(name), example=example),
                         **payload(args.drive_folder, f"Routes/{identity}.md", text.encode())))

    if len({row["work_id"] for row in rows}) != len(rows):
        raise ValueError("Duplicate publication IDs")
    known = {row["work_id"] for row in rows}
    for row in rows:
        html = row.get("portable_html", {})
        for field in ("links", "related"):
            links = html.get(field, [])
            if len(links) > 40 or len(links) != len(set(links)) or set(links) - known:
                raise ValueError(f"Invalid {field} for {row['work_id']}")
    args.catalog.parent.mkdir(parents=True, exist_ok=True)
    args.catalog.write_text(json.dumps({"schema":"folio.drive-markdown.v1", "rows":rows},
                                       ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Staged {len(rows)} TENSOR records in {args.catalog}.")


if __name__ == "__main__":
    main()
