# ROOT-91 Render Design

Status: design input for a private two-page PDF; no public release claim.

## Page 1 — Which integers belong to the root world?

Use portrait letter format, the existing ROOT palette and typography, and a
clear private-use header. The top third presents three stacked horizontal
cards: field (`Q(sqrt(d))`, rational coordinates), visible order
(`Z[sqrt(D)]`, integer root coordinates), and full ring (`O_K`, dependent on
`d mod 4`). The inclusion labels must say `R subset K`, and, for `d=5`,
`R subset O_K subset K` with a printed `d=5` qualifier; no generic
strict-inclusion claim for `d=2,3 mod4`.

The lower half uses a discrete coordinate grid for `d=5` in the `1,omega`
basis. Every plotted dot is a full-ring integer pair `(x,y)`. Even-`y` rows
are emphasized as visible `Z[sqrt(5)]` and marked `even y`; odd-`y` rows
remain visibly present and are marked `odd y: full ring only`. Do not rely
on color alone. The grid is a lattice of coefficients,
not a Euclidean drawing of algebraic numbers or a norm contour. The map
`x=a-b, y=2b` appears adjacent to the grid. A small callout identifies
`omega=(1+sqrt(5))/2` at `(0,1)` as integral but outside the visible order.

## Page 2 — What unit multiplication does

Top cards compare matrices in the two bases: visible
`[[a,Db],[b,a]]`, and full `[[r,-ks],[s,r+s]]`, with
`omega=(1+sqrt(d))/2` and `k=(1-d)/4` repeated beside the latter.
Determinants equal the respective unit norms. State
`N(u)=+1: M -> M` and `N(u)=-1: M -> -M`, and note that the latter is the
ROOT-89 full-ring case. Include the exact `d=5` visible/full unit crosswalk
`9+4sqrt(5)=5+8omega`, with matrices `[[9,20],[4,9]]` and
`[[5,8],[8,13]]`. A distinct `d=-3` row notes that its omega action has
order six, so determinant one does not mean an unbounded ladder.

Reserve the bottom quarter as a fixed source/release band. It carries
proof/source pointers: ROOT-87 field and visible
order, ROOT-88 full ring, ROOT-89 full action, ROOT-90 source custody;
Conrad Theorems 3.4 and 3.9, Chen Propositions 3.10 and 3.13. It also
states the release boundary: private teaching sample; no all-orbit,
fundamental-unit, factorization, biological, or symbolic claim. Final
citations, rights, independent proof review, and portfolio approval open.

## Build and inspection contract

The builder computes displayed matrices and norm values from integer input,
asserts the rows against the ROOT checkers, and writes
`output/pdf/root-quadratic-worlds-comparison.pdf`. Inspect page count, text
extraction, and both rendered page images, recording the inspection result.
Keep all diagram annotations readable
at ordinary print size and in grayscale by using labels as well as color.
