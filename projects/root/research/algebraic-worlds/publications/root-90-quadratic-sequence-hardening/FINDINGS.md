# ROOT-90 Findings

Status: private source-hardened and visually coherent sequence; no new theorem

| ID | Finding | Evidence |
|---|---|---|
| F-01 | Conrad's equations (2.1)–(2.3) directly anchor conjugation, trace, and norm used by ROOT-87. | Direct PDF inspection; `source-custody.md`. |
| F-02 | Conrad Theorem 3.4 and Chen Proposition 3.10 both state the mod-four full-ring split; Kopper Proposition 4.6 independently agrees. | Direct PDFs; ROOT-88 ledger. |
| F-03 | Chen Proposition 3.9 identifies the monic-minimal-polynomial input ROOT-88 names rather than proving general Gauss lemma. | Direct PDF; ROOT-88 §2. |
| F-04 | Conrad Theorems 3.8–3.9 and Chen Proposition 3.13 support the full-ring norm-`±1` unit criterion used by ROOT-89. | Direct PDFs; ROOT-89 ledger. |
| F-05 | ROOT's exact matrices and basis conjugacy are internal derivations, not claims attributed to those external sources. | ROOT-87 §4; ROOT-89 §§2,4; new reader map. |
| F-06 | The visible order is the even-`omega` sublattice when `d=1 mod4`; no unit-action or orbit claim is silently widened. | Coherence sheet; `scripts/check-quadratic-sequence-crosswalk.py`. |
| F-07 | ROOT-89's matrix display was ambiguous in layout and is now written as a compact equation. | Draft equation (4); mathematical content unchanged. |
| F-08 | All three packet checkers and 32,805 crosswalk cases pass. | Four scripts recorded in pulse 107. |

Unresolved for external circulation: independent human proof review, final
citations and rights, and portfolio visibility approval. Rendering is optional
future work, not a proof gate for these private Markdown packets.
