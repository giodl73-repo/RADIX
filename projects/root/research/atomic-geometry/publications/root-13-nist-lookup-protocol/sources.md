# ROOT-13 Source Cluster

Paper: `root-13-nist-lookup-protocol`
Title: NIST Lookup Protocol

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| NIST ASD provides critically evaluated atomic energy-level data. | data-source claim | NIST ASD Energy Levels Form. | Query parameters and display options must be recorded. |
| NIST handbook tables provide compact basic spectroscopic data. | data-source claim | NIST Handbook pages and PDF. | Handbook summary rows are not full analysis. |
| Cr I ground-state configuration includes `3d^5 4s`. | reference claim | NIST Chromium handbook table. | Need neutral atom label `Cr I`. |
| Cu I ground-state configuration includes `[Ar]3d^10 4s`. | reference claim | NIST Cu ionization/handbook table. | Need neutral atom label `Cu I`. |
| Element-specific claims need source URL and access date. | protocol claim | ROOT methodology plus source-custody practice. | Dates are protocol metadata, not scientific proof. |

## Primary Sources

| Source | Source class | Use in paper |
|---|---|---|
| NIST Atomic Spectra Database, https://www.nist.gov/pml/atomic-spectra-database | evaluated database | Entry point for evaluated energy levels and transitions. |
| NIST ASD Energy Levels Form, https://physics.nist.gov/PhysRefData/ASD/levels_form.html | evaluated database interface | Manual level/configuration lookup workflow. |
| NIST ASD Lines Form, https://physics.nist.gov/PhysRefData/ASD/lines_form.html | evaluated database interface | Future wavelength/transition lookup workflow. |
| NIST Atomic Data for Chromium, https://physics.nist.gov/PhysRefData/Handbook/Tables/chromiumtable1.htm | handbook table | Cr I ground-state and ionization evidence example. |
| NIST Energy Levels of Neutral Copper, https://physics.nist.gov/PhysRefData/Handbook/Tables/coppertable5.htm | handbook table | Cu I energy-level table interface example. |
| NIST ASD Ionization Energies query for Cu, https://physics.nist.gov/cgi-bin/ASD/ie.pl?at_num_out=on&biblio=on&e_out=0&el_name_out=on&level_out=on&seq_out=on&shells_out=on&spectra=Cu&unc_out=on&units=1 | evaluated database query | Cu I ground-shell and ionization evidence example. |
| NIST Atomic Reference Data for Electronic Structure Calculations, https://www.nist.gov/pml/atomic-reference-data-electronic-structure-calculations/atomic-reference-data-electronic-8 | reference data | Element configuration reference path for Cr/Cu. |

## Source-Custody Notes

- Record exact URL and access date for every evidence card.
- Preserve NIST species notation: `Cr I`, `Cu I`, ionization sequence, and
  neutral/ion state.
- Do not infer filling history from configuration order.
- Do not quote large table blocks; record only the fields ROOT uses.

## Next Source Tasks

1. Add screenshots or saved query outputs only after data-use policy review.
2. Define JSON/YAML evidence-card schema if ROOT later automates lookups.
3. Add one simple non-exception element, such as neon, as a control example.
