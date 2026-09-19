# ROOT-91 Visual Inspection

Date: 2026-09-19
Artifact: `output/pdf/root-quadratic-worlds-comparison.pdf`
Status: pass for private rendered sample

The PDF reports two letter-size pages. Text extraction contains both page
titles, all four matrix rows, `N(u)=+1: M -> M`, `N(u)=-1: M -> -M`, the
`d=-3` finite-cycle contrast, and the private-use gate. No mathematical
glyph is missing in the rendered pages. `pdftoppm` emitted local font lookup
warnings, but both raster pages rendered and were visually inspected.

| Page | Inspection |
|---|---|
| 1 | Three domain cards have readable hierarchy. The `d=5` qualifier limits strict inclusion. The coefficient grid labels axes and every `y` row; filled even rows and open odd rows remain distinct without color. A leader and label identify the actual `(0,1)` omega point. No overlap or clipping seen. |
| 2 | Visible/full matrices, determinant/norm identities, `+M`/`-M` branch arrows, exact `d=5` crosswalk, and `d=-3` contrast are legible. Source pointers and private gate remain separate and visible. No overlap or clipping seen. |

The initial render placed “omega” beside the whole row, which could imply
the wrong point. The final render points to `(0,1)`. A two-page PDF is not
external-release approval; final citations, rights, independent proof review,
and portfolio approval remain open.
