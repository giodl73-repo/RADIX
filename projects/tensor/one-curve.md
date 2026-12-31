# One curve over several fields

[Open the illustrated browser lesson](one-curve.html) to draw the real curve, inspect each finite-field column, and follow the branches in a second coordinate chart.

Start with \(y^2=x^3-x\). Over the reals you can draw its graph. Over a finite field you can count its points, and the count turns out to match information from a modular form.

## From an equation to a ring

Put \(A=\mathbf Q[x,y]/(y^2-x^3+x)\). In \(A\), the defining equation becomes a rule for simplifying expressions: replace \(y^2\) by \(x^3-x\). Every element can be written uniquely as \(f(x)+yg(x)\) with \(f,g\in\mathbf Q[x]\), because the relation is monic of degree two in \(y\).

A rational solution \((a,b)\) gives a ring homomorphism \(A\to\mathbf Q\) fixing the rational numbers. Send \(x\) to \(a\) and \(y\) to \(b\). The map descends to the quotient exactly when \(b^2-a^3+a=0\). Conversely, any such homomorphism gives a point by taking the images of \(x\) and \(y\). Try the map for \((1,0)\).

## Change the coefficients

The real coordinate ring is \(A\otimes_{\mathbf Q}\mathbf R\). Tensoring extends the coefficients of \(f\) and \(g\) to the reals while keeping the same relation. Over \(\mathbf C\) the same construction lets the coefficients be complex.

To work modulo \(p\), start with the integral model \(\mathbf Z[x,y]/(y^2-x^3+x)\) and tensor over \(\mathbf Z\) with \(\mathbf F_p\). Integral coefficients matter because a rational coefficient with denominator divisible by \(p\) cannot be reduced by division in \(\mathbf F_p\).

Close the affine curve in the projective plane using \(Y^2Z=X^3-XZ^2\). At \(Z=0\), the equation forces \(X=0\), leaving one point at infinity, \([0:1:0]\). The discriminant is \(64\), so this model has good reduction at every odd prime.

## Count by hand

For each \(x\), reduce \(x^3-x\) modulo \(p\). A zero gives one \(y\), a nonzero square gives two, and a nonsquare gives none.

| \(p\) | \(x^3-x\) for \(x=0,\dots,p-1\) | Affine points | Including infinity | \(a_p=p+1-\#E(\mathbf F_p)\) |
|---|---|---:|---:|---:|
| 5 | \(0,0,1,4,0\) | 7 | 8 | −2 |
| 7 | \(0,0,6,3,4,1,0\) | 7 | 8 | 0 |

Both fields give eight points. The traces differ because the baseline \(p+1\) differs. The [point-counting notes](https://ocw.mit.edu/courses/18-783-elliptic-curves-fall-2025/mit18_783_f25_lec07.pdf) explain why this difference is the trace of Frobenius. The [project quickstart](README.md#run-the-example) reproduces the counts.

## Find the same numbers in a modular form

The [LMFDB curve record](https://www.lmfdb.org/EllipticCurve/Q/32/a/3) links this curve to the weight-two, level-32 newform [32.2.a.a](https://www.lmfdb.org/ModularForm/GL2/Q/holomorphic/32/2/a/a/). Its series begins \(q-2q^5-3q^9+6q^{13}+\cdots\), with no \(q^7\) term. Compare the coefficients of \(q^5\) and \(q^7\) with the last column above.

The modularity theorem gives the agreement at every good prime for the newform attached to an elliptic curve over \(\mathbf Q\). The two hand counts illustrate the theorem. On the curve side the numbers come from solutions of polynomial equations over finite fields. On the modular side they are Fourier coefficients. At each good prime they give the same Euler factor, \(1/(1-a_p p^{-s}+p^{1-2s})\).

That agreement is a concrete example of the unifying idea. Local data coming from algebraic geometry also comes from analysis with symmetry. Langlands seeks correspondences of this kind much more broadly. The tensor product above changes the field of coefficients. The arithmetic tensor geometry papers pose a different question about tensors with factors placed in space and comparisons across number-field completions. That question gets its own worked example.

For the algebra behind the first two sections, see [Milne’s Algebraic Geometry](https://www.jmilne.org/math/CourseNotes/ag.html), especially the discussion of affine algebraic sets and coordinate rings.
