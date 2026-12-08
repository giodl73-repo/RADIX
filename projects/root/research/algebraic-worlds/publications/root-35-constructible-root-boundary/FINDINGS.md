# ROOT-35 Findings

F-01. ROOT's early square-root constructions all fit a broader pattern:
straightedge-compass geometry preserves algebraic control.

F-02. Starting from a unit segment and rational operations, classical
constructions can build new lengths using intersections of lines and circles.
Algebraically, those intersections require solving equations of degree at most
two at each step.

F-03. The repeatable algebraic move is a quadratic extension:

```text
K -> K(sqrt(d))
```

where `d` is already expressible inside the current field `K`.

F-04. This explains why square roots are central to ROOT's geometry program:
diagonals, mean proportionals, and circle intersections all naturally produce
quadratic relations.

F-05. Constructible does not mean arbitrary algebraic. A length requiring an
irreducible field degree that is not a power of two cannot be obtained by a
straightedge-compass tower of quadratic extensions.

## Boundaries

- B-01. ROOT-35 is a theorem-boundary draft, not a full proof of the
  constructible-number classification.
- B-02. The paper does not claim that all roots are constructible.
- B-03. The paper does not treat constructibility as aesthetic rank or hidden
  symbolic force.
- B-04. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

Square roots are not just recurring examples in ROOT. They are the basic
extension step of classical constructible geometry. That gives ROOT a deeper
organizing principle while also introducing a hard boundary: geometry by
straightedge and compass has algebraic limits.
