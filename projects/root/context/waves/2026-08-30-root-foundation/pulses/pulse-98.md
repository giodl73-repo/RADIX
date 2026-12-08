# Pulse 98: Prime Root Buyer Sample

Date: 2026-09-05
Status: complete

## Intent

Adapt the source-hardened prime-root atlas into a private buyer-facing PDF
sample.

## Actions

- Add a ReportLab builder for the buyer-facing prime-root sample.
- Render a two-page artifact under `output/pdf/`.
- Add ROOT-81 buyer-sample packet.
- Preserve private visibility and public-release gates.

## Result

ROOT now has a private buyer-facing prime-root sample:

```text
output/pdf/root-prime-root-buyer-sample.pdf
```

## Validation

- Render both PDF pages to PNG and visually inspect them.
- Run `git diff --check`.
- Confirm no visibility, deployment, or TRACKER pointer update is requested.
- Confirm no numerology, symbolic, mystical, biological, medical, fertility,
  pregnancy, embryology, or developmental claim is made.
