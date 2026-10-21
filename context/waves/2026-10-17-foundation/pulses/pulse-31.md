# Pulse31: full Chromium cold-resident comparison

EXP026 stages exact EXP025 sparse warm/cold bytes with unchanged9bae UI/data and
runs four fresh full normal browser workloads ABBA. Byte integrity and composite
source identity are separate; original sampler/250MiB/500ms/data/counts remain.
Capture results before adoption decisions. See experiments/EXP-026-cold-browser.md.

Measured:4 corrected ABBA runs plus4 preliminary compression-metadata runs retained. Final private387.793/386.047/399.109/386.371MiB: mixed pairs, all250MiB fail, one warm control529.244ms exceeds500ms. All five cold browser semantic suites and24-page/933-row PDF pass.68 tests/Clippy,13 corruption/1 synthetic budget checks pass;159 exact archives. Reject whole-browser adoption claim; MISER012/011 and external gates remain open.
