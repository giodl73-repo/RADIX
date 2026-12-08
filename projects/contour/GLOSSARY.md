# CONTOUR Controlled Vocabulary

This glossary prevents a shared word from silently substituting one domain's
state variable or mechanism for another. Modules may use narrower domain-native
terms, but must link back here and state any departure.

| Term | Operational meaning in CONTOUR | Required qualification |
|---|---|---|
| contour | a level set or boundary defined from a named variable and level | space, variable, level, units, and observation operator |
| structure | a reproducible regularity in a specified representation | persistence, uncertainty, and coordinate/operator sensitivity |
| selector | a constraint or process that changes which structures persist or are observed | selectors may compose, compete, maintain, or only reveal |
| state | the variables sufficient for the model's evolution or probability assignment | classical, quantum, reduced, fitted, or observed |
| shell | a domain-native bounded region or label; never a mechanism by itself | physical, orbital, quantum, catalog, or purely fitted |
| resonance | enhanced response or persistent phase relation tied to frequencies and coupling | frequencies, phase diagnostic, bandwidth, energy/action path, damping |
| mode | an eigenfunction, normal mode, or empirically decomposed component | operator/decomposition, boundary conditions, norm, and observable |
| barrier | a material, dynamical, probabilistic, or observational impediment to crossing | transported quantity, permeability, timescale, and diagnostic |
| current | transport rate or velocity field, not automatically a separate body of matter | transported quantity, reference frame, cross-section/kernel, averaging |
| body of water | a geographically or dynamically bounded water mass | boundary criterion, persistence, exchange, and vertical extent |
| quantized | restricted to discrete outcomes or eigenvalues under a named operator/model | operator, boundary conditions, action scale, and measurement rule |
| transition | change between defined states, regimes, or labels | state definition, pathway, rate/hazard, trigger, and observation |
| decay | loss of population, amplitude, coherence, or occupancy | quantity, model, products/pathways, hazard, and units |
| tunnelling | quantum barrier penetration, or an explicitly marked mathematical analogy | Hamiltonian/action scale or paired non-quantum domain term |
| topology | properties invariant under the stated class of transformations | object, invariant, allowed transformation, and failure event |
| architecture | an organized set of states, regions, relations, and transitions | representation, construction rule, robustness, and evidence level |
| universality | shared reduced behavior under stated limits and controls | variables, scaling regime, equivalence class, and breakdown boundary |

## Translation rule

At first cross-system use, write both domain-native terms, for example
“potential-vorticity transport barrier / resonance separatrix,” before adopting
a compact bridge term. A visual analogy alone remains L1; a shared equation
with an explicit variable map may reach L2; predictive or mechanistic language
requires the corresponding tests in [`PROGRAM.md`](PROGRAM.md).
