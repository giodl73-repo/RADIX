# ROOT-56 Figure Plan

Status: draft-started

## Figure 1: Proof Ledger

Purpose: show the split between local endpoint derivation and the externally
gated reverse theorem.

Required labels:

- `proof ledger`
- `Q_L = 1`
- `endpoint sign`
- `odd period seed`
- `reverse gate`
- `Stark target`

Visual structure:

```text
complete quotient identity
  -> Q_L = 1
  -> endpoint sign (-1)^L
  -> odd period seed

negative Pell solution
  -> reverse gate
  -> Stark target
  -> odd period
```

Validation:

- SVG parses as XML.
- Required labels are present.
- No decimal approximations are used.
- No symbolic or biological imagery is used.
