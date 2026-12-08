# Negative Pell Stark Source Audit

Status: active source audit
Owner packet: ROOT-57

## Scope

ROOT-56 named Stark's `An Introduction to Number Theory`, Theorem 7.26, as the
most important current source target for the reverse direction of the negative
Pell parity theorem.

This audit checks the citation trail without pretending direct access to the
book theorem has been completed.

## Theorem Target

ROOT needs publication support for:

```text
x^2 - D y^2 = -1 has integer solutions
iff
the simple continued fraction period of sqrt(D) is odd.
```

The exact citation must be checked against ROOT's period convention:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

## Citation Trail

| Source | What was checked | Result | Use in ROOT |
|---|---|---|---|
| Gawron and Kobos, arXiv:2106.02895v1 | Lemma 2.3 proof and references | States the negative Pell iff odd-period criterion and cites Stark, Theorem 7.26. | Strong reference trail to Stark; not a replacement for checking Stark. |
| Google Books record for Stark | Bibliographic record and searchable metadata | Confirms the book identity and publication record; does not expose the theorem text. | Bibliographic locator only. |
| Scribd-hosted Stark scan | Search result indicated a scan exists | Not used as authority because access/provenance is not clean enough for ROOT source custody. | Excluded from citation evidence. |
| Fouvry and Kluners, Annals of Mathematics 2010 | Official Annals record | Confirms high-level negative Pell research context. | Context source, not the exact elementary theorem proof. |
| Paderborn record for Fouvry 2010 period-parity paper | Repository metadata/abstract | States that odd period is equivalent to negative Pell solvability in the paper abstract. | Peer-reviewed context for the equivalence; still not a line-by-line proof source for ROOT. |
| Ikenaga lecture notes | Theorem statement and examples | States the continued-fraction parity theorem directly. | Usable theorem-orientation source. |

## Audit Finding

The Stark target is real and repeatedly cited, but ROOT has not yet checked the
theorem text directly. The strongest current path is:

```text
Ikenaga statement
+ Gawron-Kobos reference trail to Stark Theorem 7.26
+ Fouvry/Kluners peer-reviewed context
-> Stark/textbook direct access still required
```

## Why This Matters

The reverse direction is exactly where citation discipline matters:

```text
negative Pell solution -> odd period
```

Without the direct theorem proof or a full internal derivation, ROOT must keep
that implication source-gated.

## Next Source Targets

1. Obtain a legitimate copy of Stark's `An Introduction to Number Theory` and
   check Theorem 7.26.
2. Find an accessible textbook source that proves the same equivalence using
   the same period convention.
3. Search university course notes only as orientation, not final authority.
4. If source access remains blocked, write a least-unit proof internally and
   cite only the standard continued-fraction lemmas used in the proof.

## Boundary

- This audit does not upgrade the theorem to publication-ready status.
- It excludes questionable scan access from evidence.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
