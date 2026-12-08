# Feature-Policy Switching Reference Wave

Goal: determine when classification and ordered policy changes erase the
feature selector's logical advantage.

| Stage | Status | Result | Next |
|---|---|---|---|
| Zero overhead | implemented | feature 0 versus static 6 | logical control |
| Orientation sensitivity | simulated | cost 5/6/7 => better/tie/worse by 1/0/1 | exact break-even |
| Classification | simulated | cost 2 across 3 traces ties at 6 | gain erased |
| Order | simulated | cost 4: one switch wins by 2; two switches loses by 2 | sequence matters |
| Fallback | simulated | no switch, but positive classifier makes fallback worse | negative retained |
| Physical model | held | coefficients have no sourced units | later architecture |

The mixed fixture also changes capacity once when leaving the globally trained
static capacity for the class policy. Orientation, replacement, and capacity
charges remain independent even when their current coefficients are zero.

No measured classifier/switch cost, migration/state-conversion semantics,
optimal scheduling, runtime, hardware, physical, security, reduced-defect, or
novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
