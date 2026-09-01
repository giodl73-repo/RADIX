# Oxygen Exact-Field Extraction

Status: working draft
Paper ID: ROOT-21
Claim stage: source-custody draft, not publication-ready

## Abstract

ROOT-20 answered the question "where should we look?" ROOT-21 answers the
next question:

```text
what exactly must be captured before a measurement row can be upgraded?
```

The answer is an extraction worksheet. Each oxygen-family row must record its
source field, value, unit, method or source class, context, allowed claim, and
remaining blocker. A source target is useful, but it is not evidence until the
field is inspected.

## 1. Why This Gate Exists

The oxygen-family trend is attractive because it lines up cleanly:

```text
higher bond order -> shorter O-O distance
```

But the measured rows do not share one context. Neutral `O2` is a diatomic
molecule. `O2+` may be a gas-phase cation or part of a complex/source-chain
discussion. `O2-` is often superoxide in a salt or complex. `O2^2-` is a
peroxide-context oxygen pair, not a simple free gas-phase dianion claim.

ROOT needs a gate so the model notation does not flatten those contexts.

## 2. Extraction Before Upgrade

The worksheet lives at:

[`extraction-worksheet.md`](extraction-worksheet.md)

It defines five states:

```text
target named -> field located -> field copied to card -> role-reviewed -> publication-ready
```

The important rule is:

```text
Only field copied to card or later can upgrade a measured claim.
```

This lets ROOT keep source discovery active while preventing discovery from
becoming evidence too early.

## 3. First Extraction Order

The extraction order should follow context clarity:

1. neutral `O2`, because NIST CCCBDB is the cleanest evaluated-data anchor;
2. `O2+`, because the technical source candidate is high payoff but needs
   source-chain inspection;
3. alpha-KO2, because superoxide needs compound-context wording;
4. BaO2, because peroxide may need to split into compound-specific rows.

## 4. What This Paper Does Not Do

ROOT-21 does not upgrade any measurement value. It does not add bond energy,
magnetic susceptibility, computed potential curves, or a public-ready table.

It adds the gate that future upgrades must pass.

## 5. Review Notes

Must-fix before publication:

- perform the neutral `O2` NIST exact-field extraction;
- inspect the `O2+` source chain;
- retrieve the alpha-KO2 and BaO2 primary fields;
- update ROOT-18 evidence cards only after fields are inspected.
