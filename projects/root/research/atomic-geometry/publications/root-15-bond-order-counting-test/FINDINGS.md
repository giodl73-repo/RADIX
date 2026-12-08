# ROOT-15 Findings

F-01. Bond order is useful because it compresses orbital occupancy into a
single model statistic.

F-02. The formula is simple, but the input table is not automatic. It depends
on a molecular-orbital ordering model.

F-03. `H2` and `He2` are the safest first examples: `H2` gives bond order 1;
`He2` gives bond order 0 in the ordinary MO treatment.

F-04. `O2` is the strongest first evidence hook because MO theory accounts for
two unpaired electrons and therefore paramagnetism.

F-05. Bond order and measured bond energy should remain separate. Related
diatomic series can show trends, but ROOT should not turn a counting rule into
a universal measurement formula.

F-06. The `N2`, `O2`, and `F2` row ordering must stay source-tied because
second-row homonuclear diatomics introduce sigma/pi ordering caveats.

## Boundaries

- B-01. No electron path diagrams.
- B-02. No claim that bond order is exact bond strength.
- B-03. No quantitative magnetic-susceptibility claim.
- B-04. No computational chemistry method is introduced.
- B-05. O2 is evidence, not a symbol.

## Conclusion

ROOT-15 should be a counting-test paper. It deepens ROOT-14 by showing how
bonding and antibonding occupancy create a falsifiable qualitative distinction:
some molecules have a net bond, and oxygen has unpaired electrons.
