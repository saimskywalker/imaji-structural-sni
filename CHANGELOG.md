# Changelog

The crate is not published to crates.io yet. Versions refer to `Cargo.toml`
on `main`.

## 0.1.1

No public item is renamed or removed, and every result for ordinary input is
unchanged; the two example reports print the same numbers as before.

### Fixed

- `loads::lrfd_combinations_with_vertical_seismic` dropped the wind uplift
  combination `0.9D + 1.0W` and kept the unshifted `1.2D + 1.0E + 1.0L`, so a
  reversal check built on it could miss net wind uplift. It now returns the
  six combinations without a seismic effect, in their usual order, followed
  by the two shifted seismic ones. The last two entries are the same as
  before.
- Finite input whose arithmetic overflows now returns `SniError::NotFinite`
  naming the computed quantity, instead of a result. Before, an unbraced
  length large enough to overflow `(Lb/rts)^2` gave the full plastic moment
  (`NaN.min(Mp)` is `Mp`), a deflection limit like `SpanOver(1e-320)` allowed
  any deflection, and other overflows produced infinite capacities or load
  effects. This covers `lp`, `lr`, `check_flexure`, both buckling strengths,
  `stiffened_web_kv`, `check_shear`, `check_beam_flexure`,
  `DeflectionLimit::allowable`, the five deflection formulas,
  `LoadCombination::apply`, `approximate_period` and `base_shear`.
- `rust-version` said 1.75, but the crate has never compiled on anything
  older than 1.82: the unit constructors are `const fn` with floating point
  arithmetic, which Rust 1.82 stabilised. It now says 1.82, and CI builds and
  tests on 1.82 as well as on the newest stable.

### Added

- `tests/architecture.rs` checks the module layering in AGENTS.md, and fails
  if library code gains file, network, environment or console access, an
  `unwrap`, `expect` or `panic!`, or a dependency.
- `tests/hardening.rs` covers the overflow cases above.
- The Rust code in README.md is compiled and run as a doc test.

### Security and privacy

- The `PR rules` workflow printed file names and added lines from a pull
  request straight into the log, so a file named `::error title=Fake::x` ran
  as a workflow command. They are now printed with workflow commands
  stopped.
- README and SECURITY.md say what the crate reads, writes and sends:
  nothing.

### Docs

- README rewritten: a status table with the clause behind each check, units,
  a tested example, "Your data" and a contributor guide.
- AGENTS.md and CONTRIBUTING.md: the layer table, the minimum Rust version
  and the MSRV CI job.
- `SniError::NotFinite` documents that it also reports an overflowed result.
- The packaged crate leaves out `.github/` and `doc/images/`.

## 0.1.0

The first version on GitHub: steel flexure and shear to SNI 1729 with a
catalogue of 20 WF and H profiles, singly reinforced concrete beams to
SNI 2847, deflection limits and formulas, LRFD load combinations to SNI 1727
and equivalent lateral force base shear to SNI 1726. Later changes on `main`
at the same version: `kv = 5.34` above `a/h = 3`, the steel deflection limit
as a project requirement, `Cb` shown in the example report, and a committed
`Cargo.lock` with CI run under `--locked`.
