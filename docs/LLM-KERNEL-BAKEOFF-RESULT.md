# LLM Low-Bit Kernel Bakeoff Result

Status: **measured, reproduced, held**

The final two release processes used benchmark identity
`e85dea26963c6f1cf2f0e7515c06c2e92351dc4d1903cbc9b7db96985b0f1d96`.
Both retained reports are under
`target/research/llm-kernel-bakeoff/accepted-pass-{1,2}.txt`.

## Result

The full K7 matrix is not admitted. Both processes agreed on artifacts,
executable/build identity, output digests, byte accounting, and the
`AXIS-ADD`/`PACKED-BITPLANE-ADD` alias gate, but eight of 96 additive
nondominance directions changed:

- process one reported 12 nondominated additive lanes;
- process two reported 17;
- 11 were nondominated in both;
- one changed from nondominated to dominated;
- seven changed from dominated to nondominated.

The report therefore correctly remains held with:

```text
additive nondominance mismatch for
actual-g32.sqk:mlp-gate-proj:additive-four-level:ADD-LUT
```

Rerunning until the directions happen to agree is prohibited.

## Stable subpattern

All 11 repeatable nondominated lanes were `ADD-LUT`, group size 64, warm cache:

- all six steady-state actual/balanced tensor lanes;
- five of six one-shot actual/balanced tensor lanes.

The remaining g64 warm one-shot lane changed direction between processes. No
`PACKED-BITPLANE-ADD` lane remained nondominated in both processes.

This is a targeted follow-up hypothesis, not admitted K7 evidence. The cheapest
next test would freeze only g64 warm `ADD-LUT` on a materially distinct layer or
host. It is lower priority than row/plane switching because K5 already records
severe absolute two-bit model-quality loss.

## Benchmark corrections learned

The first measured attempts exposed and repaired three protocol defects:

1. independently timing the semantic axis alias created false all-lane noise
   failures; the alias now reuses the conventional owner's retained samples;
2. warm-style cold-cache calibration generated 2,422,170 cold calls and about
   148 TiB of untimed conditioning traffic; cold samples are now single
   executions;
3. warm calibration now targets 125 ms so retained medians robustly clear the
   100 ms admission floor.

These are benchmark-infrastructure improvements, not Squarebit advantages.

## Classification

**Held/null under the preregistered full-matrix gate.** The g64 warm
`ADD-LUT` pattern is conditional follow-up evidence only.
