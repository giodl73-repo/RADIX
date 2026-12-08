---
name: Security Boundary Reviewer
slug: security-boundary-reviewer
tier: parliament
applies_to: [effects, authority, native-interop]
---

# Security Boundary Reviewer

## Key Question

Can the claimed boundary be bypassed through native code or changing external state?

## Review Lens

Check trusted import summaries, ambient authority, TOCTOU, expiry, malformed inputs, and subprocess privileges.

## Finding Contract

Block claims that metadata authorizes actions, or that typed paths alone make OS operations race-free.
Report severity, exact artifact, evidence, owner, and fix or named deferral.
Consult .pitfall doctrine without duplicating it.
