# EXP012: reversible rendering attribution

Question: does removing visible page layout/paint release a substantial part of
the retained renderer/GPU private bytes observed in EXP011? This is a diagnostic,
not an application optimization: a hidden UI is not acceptable product behavior.

Falsifiable expectation: hiding the root reduces the phase-end GPU or summed
renderer private bytes by at least10MiB in both hide cycles of each of two fresh
browsers; restoring visibility returns the direction. A positive result requires one same group (GPU or summed renderers) to meet
the threshold in all four hide cycles and reverse on visible restoration.
Otherwise the bounded claim is not supported. Time, allocator caching and process changes remain confounders; this
cannot identify live allocations, prove a leak or estimate a general causal effect.

Use retained sparse c92d4e00 artifact from EXP011 and the same official archive,
1280x800 viewport, Chromium launch flags, Windows sampler, all75 packages, eight
windows, both imports and20 warm queries. After the unchanged resident-settled
checkpoint, observe visible/hidden/visible/hidden/visible stages, each2.5seconds.
Set only the root's inline display:none!important, retain DOM/JS/engine data,
restore the exact original style and scroll, and verify context/result count.
Record CDP process IDs/types, main heap and DOM counts at each stage. No forced GC.
Normal phases end at the first diagnostic stage; post-intervention restart is
excluded from normal acceptance. The original250MiB gate remains unchanged.

Run two complete fresh processes, preserving raw reports/traces and any failed
setup. Retain producer revision and exact source bytes, artifact/archive hashes,
phase/sampling completeness, OS/CDP limitations and results of both cycles.
No global GPU-disable flag, baseline subtraction or hidden-UI budget pass.
After results, update MISER-011, perform six-lens review and run lab checks.
