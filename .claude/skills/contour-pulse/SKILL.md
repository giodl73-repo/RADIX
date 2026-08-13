---
name: contour-pulse
description: Execute the next CONTOUR pulse with evidence, review, validation, and commit-ready updates.
allowed-tools: [Read, Write, Glob, Grep, Bash]
---

# CONTOUR Pulse

Read `CONTEXT.md`, `context/waves/PHASES.md`, the active wave, and target pulse.
Implement the smallest complete slice. Update provenance and evidence level,
apply relevant `.roles`, record dispositions in `reviews/`, validate, and update
status. Never transmit; only Giovanni pushes.
