# Tagged Computing Prior Art and the Squarebit Boundary

The idea that data should travel with machine-visible meaning is established
and deep.

## Descriptor and tagged machines

The Burroughs B5000 family used tagged and descriptor-based architecture to
distinguish data and control/descriptor words and to support protected system
semantics. This establishes that attaching machine-enforced meaning to words is
not a new computing concept.

## Programmable metadata propagation

PUMP, the Programmable Unit for Metadata Processing, is especially close to
the semantic-ALU direction. It attaches metadata to data and instructions and
uses programmable rules to validate operations and produce result metadata.
Any Squarebit design whose rule resembles `(opcode,left-tag,right-tag) ->
result-tag` must treat PUMP as direct architectural prior art.

## Protected tags and capabilities

CHERI capabilities pair addresses with bounds, permissions, object type, and
other metadata, plus a protected validity tag maintained by the architecture.
CHERI is not an SI-unit system, but it is strong evidence for co-designed data,
metadata, instructions, memory, and integrity rules.

## Units-of-measure types

Andrew Kennedy's units-of-measure work demonstrates that programming-language
types can enforce dimensional relationships and support invariance under unit
changes. Static units types are therefore a mandatory correctness and
developer-experience control for dynamic Y-lane descriptors.

## Precision and uncertainty

NIST guidance cautions against treating significant figures as a complete
measurement model. Reported digits, resolution, and measurement uncertainty
serve different purposes. A semantic descriptor can carry all of them, but it
must not convert a formatting convention into unsupported confidence.

## What remains distinctive to investigate

Squarebit's plausible research boundary is narrower:

- X and Y are exposed as symmetric Boolean coordinates rather than payload plus
  an inherently privileged out-of-band tag;
- the same cell primitive supports Boolean, GF(4), spatial, atomic-state, and
  descriptor interpretations under explicit types;
- partial-axis gates might manipulate value or descriptor without unpacking;
- a physical two-axis cell might co-locate the two lanes differently from an
  ordinary wider tagged word.

Those are hypotheses and design constraints, not novelty conclusions. PUMP,
CHERI, tagged machines, static units, packed structs, and ordinary atomic words
remain required controls.

## Primary sources

- Burroughs, *The Descriptor: A Definition of the B 5000 Information
  Processing System* (1961):
  https://archive.decromancer.ca/bitsavers.org/pdf/burroughs/B5000_5500_5700/5000-20002-P_The_Descriptor_-_A_Definition_of_the_B_5000_Information_Processing_System_196102.pdf
- Dhawan et al., *PUMP: A Programmable Unit for Metadata Processing* (2014):
  https://ic.ese.upenn.edu/pdf/pump_hasp2014.pdf
- CHERI C/C++ Programming Guide, capability representation:
  https://ctsrd-cheri.github.io/cheri-c-programming/background/cheri-capabilities.html
- Kennedy, *Relational Parametricity and Units of Measure* (1997):
  https://www.microsoft.com/en-us/research/wp-content/uploads/1997/01/relationalparametricityandunitsofmeasure.pdf
- NIST, Measurement Uncertainty:
  https://www.nist.gov/itl/sed/topic-areas/measurement-uncertainty
