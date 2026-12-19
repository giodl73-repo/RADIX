# Contributing to RADIX

Consult the [review panel](.roles/ROLE.md), the [project contract](contracts/projects.md),
and the [scoped license notice](LICENSE.md) before submitting changes.

Contribute destination software and ordinary technical documentation under MIT
and original non-software content under CC BY-NC 4.0. Follow the imported project's
own notice when changing its files. Include the original license, attribution,
provenance, and any reuse limits when proposing source data or third-party material.

## Rust workspace architecture check

From the repository root, run the [CHARTER BICK architecture check](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/bick.md).

```sh
charter-repo bick . --discover --enforce --exclude projects/miser/evidence/exp010-builds
```

The excluded manifests preserve the inputs to historical MISER builds.
They refer to the original experiment checkouts. Discovery still checks
MISER, its three standalone IceLines adapters, and SQUAREBIT.
