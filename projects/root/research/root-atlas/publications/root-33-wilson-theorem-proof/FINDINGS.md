# ROOT-33 Findings

F-01. For prime `p`, every nonzero residue modulo `p` has a multiplicative
inverse modulo `p`.

F-02. A residue is self-inverse exactly when:

```text
x^2 == 1 mod p
```

or:

```text
(x - 1)(x + 1) == 0 mod p
```

Since `p` is prime, this gives:

```text
x == 1 mod p
```

or:

```text
x == -1 mod p
```

F-03. All other nonzero residues can be paired with a distinct inverse, and
each inverse pair multiplies to `1`.

F-04. The full product of nonzero residues modulo `p` is therefore:

```text
1 * (-1) == -1 mod p
```

F-05. Since the product of all nonzero residues is `(p - 1)!`, Wilson's theorem
follows:

```text
(p - 1)! == -1 mod p
```

## Boundaries

- B-01. ROOT-33 proves Wilson's theorem as an internal draft, but publication
  still needs external citation or expanded exposition.
- B-02. ROOT-33 does not re-prove the Gaussian UFD chain.
- B-03. ROOT-33 does not attach symbolic meaning to inverse pairs.
- B-04. No historical priority claim is made.

## Conclusion

ROOT-33 closes the Wilson blocker in the internal proof chain. ROOT-31 can now
depend on an internal Wilson proof, and ROOT-32's two-square theorem assembly
is no longer conditional on an unwritten theorem inside ROOT.
