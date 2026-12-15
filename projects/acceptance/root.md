# ROOT membership and acceptance

The host owns this record. Follow the [project entry point](../root/README.md)
and use the project review panel for verification and readiness decisions.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open the visual geometry sample packet referenced by the project README. | The packet opens and presents its geometry examples. | Passed. The published Git blob opened as a three-page PDF. Text extraction found the square diagonal and cube diagonal examples. |
| One failure and recovery | Try an unavailable sample path, then resolve the documented sample link. | The documented path opens the intended sample packet. | Passed. An unavailable path returned HTTP 404. The documented path resolved to the expected blob. |

Tested revision: RADIX `03cdf944fe5b5571d328bd2cf3853216cb0f6dfc`, ROOT tree `04d37ce96958dba2843cc3d8948086240406ae05`, PDF blob `6c2fee885ce4595335cad7a3e6a0a93168191d57`.
Reviewer and review date: Automated portfolio replay, 2026-12-15, using GitHub Contents, pdfinfo and pdftotext.
Decision and open evidence: The sample is reachable from the project entry point. The replay verifies sample access and extractable text.
