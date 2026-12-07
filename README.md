# imaji-structural-sni

**Structural design checks to Indonesian SNI standards, in Rust, with the
working shown.**

Steel beams to SNI 1729, reinforced concrete beams to SNI 2847, LRFD load
combinations to SNI 1727 and seismic base shear to SNI 1726. Much of this
work in Indonesia still runs on spreadsheets passed between offices by email,
with no tests and no way to tell whether the copy you were sent matches the
one that was checked. Here the arithmetic can be reviewed, every assumption is
written down, and a change that breaks a result fails a test. Each check
returns the intermediate values an engineer needs to repeat it by hand, not
just pass or fail.

[![CI](https://github.com/saimskywalker/imaji-structural-sni/actions/workflows/ci.yml/badge.svg)](https://github.com/saimskywalker/imaji-structural-sni/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-%E2%89%A5%201.82-orange?logo=rust)](https://www.rust-lang.org/tools/install)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/saimskywalker/imaji-structural-sni/blob/main/LICENSE-MIT)
![crates.io: not published](https://img.shields.io/badge/crates.io-not%20published-lightgrey)

![SNI 1729](https://img.shields.io/badge/SNI%201729-steel-555)
![SNI 2847](https://img.shields.io/badge/SNI%202847-concrete-555)
![SNI 1727](https://img.shields.io/badge/SNI%201727-loads-555)
![SNI 1726](https://img.shields.io/badge/SNI%201726-seismic-555)
![dependencies: none](https://img.shields.io/badge/dependencies-none-success)
![runs offline](https://img.shields.io/badge/network-none-success)

![The first three steps of the steel beam example: load combinations, section classification and flexural strength of a WF 350x175x7x11 floor beam](https://raw.githubusercontent.com/saimskywalker/imaji-structural-sni/main/doc/images/terminal.png)

<sub>The first three of five steps printed by `cargo run --example steel_beam_check`: a 6 m WF 350x175x7x11 floor beam in BJ 41, braced at midspan.</sub>

[Install](#install) · [What it checks](#what-it-checks) · [Units](#units) · [Use it](#use-it) · [Your data](#your-data) · [Contributing](#contributing)

## Install

Needs Rust 1.82 or newer. The crate is not on crates.io yet
([#3](https://github.com/saimskywalker/imaji-structural-sni/issues/3)), so
depend on it from git:

```toml
[dependencies]
imaji-structural-sni = { git = "https://github.com/saimskywalker/imaji-structural-sni" }
```

It uses only the standard library and contains no `unsafe` code. CI tests
it on Linux with the newest stable Rust and with 1.82.

## What it checks

Every check cites the clause it implements in its doc comment. A case that
falls outside the implemented clauses returns an error instead of an
approximate answer.

**Status:**
![implemented](https://img.shields.io/badge/-implemented-2da44e) computed ·
![refused](https://img.shields.io/badge/-refused-d73a4a) returns
`SniError::UnsupportedSection` ·
![not covered](https://img.shields.io/badge/-not%20covered-8c959f) out of
scope, do it by hand.

| Check | Function | Clause | Status |
|---|---|---|:---:|
| Flange and web slenderness | `steel::classify_flexural_section` | SNI 1729 B4, Table B4.1b | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Yielding and lateral torsional buckling, `Lp`, `Lr` | `steel::check_flexure` | SNI 1729 F2 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Flange local buckling | `steel::check_flexure` | SNI 1729 F3 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Non-compact or slender web | `steel::check_flexure` | SNI 1729 F4, F5 | ![refused](https://img.shields.io/badge/-refused-d73a4a) |
| Web shear, `Vn = 0.6*Fy*Aw*Cv`, four web slenderness cases | `steel::check_shear` | SNI 1729 G2.1 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Tension field action | | SNI 1729 G2.2 | ![not covered](https://img.shields.io/badge/-not%20covered-8c959f) |
| Singly reinforced rectangular beam: `beta1`, strain-based `phi`, `As,min`, `As,max` | `concrete::check_beam_flexure` | SNI 2847 22.2.2.4, 21.2.2, 9.6.1.2, 9.3.3.1 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Compression steel, flanged sections, prestressing | | SNI 2847 | ![not covered](https://img.shields.io/badge/-not%20covered-8c959f) |
| Span over ratio limits, elastic deflection formulas | `deflection::check_deflection` | SNI 2847 24.2.2 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| LRFD strength combinations, governing and reversal cases | `loads::evaluate` | SNI 1727 2.3.1 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Equivalent lateral force base shear `V = Cs*W` | `seismic::base_shear` | SNI 1726 7.8 | ![implemented](https://img.shields.io/badge/-implemented-2da44e) |
| Vertical distribution, torsion, drift, modal analysis | | SNI 1726 | ![not covered](https://img.shields.io/badge/-not%20covered-8c959f) |

`steel::profiles` bundles 20 common Indonesian WF and H profiles. The code
cites clause numbers but not yet the edition of each standard; that is
[#5](https://github.com/saimskywalker/imaji-structural-sni/issues/5) and
[#33](https://github.com/saimskywalker/imaji-structural-sni/issues/33).

Limits worth knowing before you rely on a result:

- Steel flexure covers doubly symmetric I sections bent about the strong
  axis, with a compact web.
- `Cb` is an input, not derived from the moment diagram. The default of 1.0
  is always conservative.
- Without tension field action, a stiffened girder that could mobilise it
  gets a conservative shear capacity.
- The named deflection limits come from SNI 2847, a concrete clause. SNI 1729
  sets no numeric limit for steel (AISC 360-16 clause L2 leaves it to the
  project), so pass the project requirement as `DeflectionLimit::SpanOver`.
- Values an engineer reads from a table are inputs, never stored: `Sds`,
  `Sd1`, the site coefficients, `R`, `Ie`, `Ct`, `x`, `Cu` and `kv`.

## Units

Strict SI everywhere, and every public signature takes and returns a
newtype, so kN cannot be passed where N is expected:

| Quantity | Unit | Type |
|---|---|---|
| Length | mm | `Length` |
| Area, second moment, section modulus | mm2, mm4, mm3 | `Area`, `SecondMoment`, `SectionModulus` |
| Force | N | `Force` |
| Line load | N/mm, equal to kN/m | `LineLoad` |
| Moment | N.mm | `Moment` |
| Stress, modulus | MPa | `Stress` |

Conversion happens only in named constructors (`Force::kn`, `Moment::kn_m`,
`Length::m`, `Area::cm2`, `SecondMoment::cm4`) and the matching accessors
(`to_kn`, `to_kn_m`, `to_m`). Load combinations are the one exception: they
are linear, so they use `LoadEffect`, which carries your promise that every
effect in one `LoadSet` shares a unit. `LoadEffect::from_force` and
`LoadEffect::from_moment` pin it to N or N.mm.

## Use it

A floor beam from load combination to flexural check. This block is compiled
and run by `cargo test`, so the numbers in it are current:

```rust
use imaji_structural_sni::loads::{evaluate, lrfd_combinations, LoadSet};
use imaji_structural_sni::steel::{check_flexure, profiles, FlexureInput, LimitState};
use imaji_structural_sni::units::{Length, LoadEffect, Moment, Stress};
use imaji_structural_sni::SniError;

fn main() -> Result<(), SniError> {
    // Unfactored midspan moments, kN.m.
    let loads = LoadSet::zero()
        .with_dead(LoadEffect::new(36.0))
        .with_live(LoadEffect::new(54.0));
    let report = evaluate(&lrfd_combinations(), &loads)?;

    // 1.2*36 + 1.6*54 = 129.6 kN.m
    let mu = Moment::kn_m(report.governing().value.value());

    let section = profiles::wf("WF 350x175x7x11").expect("bundled profile");
    let check = check_flexure(&FlexureInput::new(
        section,
        Stress::mpa(250.0), // BJ 41
        Length::m(3.0),     // compression flange braced at midspan
        mu,
    ))?;

    // Lp = 1965 mm, Lr = 5779 mm, so Lb = 3000 mm is in the inelastic zone.
    assert_eq!(check.governing, LimitState::LateralTorsionalBuckling);
    assert!((check.phi_mn.to_kn_m() - 170.97).abs() < 0.01);
    assert!((check.ratio - 0.758).abs() < 0.001);
    assert!(check.adequate);
    Ok(())
}
```

Two examples print a full calculation report, the steel one shown above and
a concrete beam:

```bash
cargo run --example steel_beam_check
cargo run --example concrete_beam_check
```

What you can rely on in every check:

- **No panics.** Input that is not physically meaningful returns
  `Err(SniError)` naming the parameter, and so does finite input whose
  arithmetic overflows, rather than a capacity that reads as infinite.
- **No bare booleans.** A result carries the demand, the capacity, the ratio,
  the governing limit state, and the values in between: `Lp`, `Lr`, `Cv`,
  `beta1`, the strain at nominal strength, the slenderness ratios and their
  limits.
- **Refuse rather than guess.** A non-compact web is refused, not answered
  from a clause that does not apply to it.

The [API documentation](https://github.com/saimskywalker/imaji-structural-sni/blob/main/src/lib.rs)
is in the doc comments; `cargo doc --open` renders it.

## Your data

The library does no I/O. It reads no files, opens no network connection,
reads no environment variable and prints nothing; only the two examples
write to the terminal. It has no dependencies, so adding it pulls in no
other crate. `tests/architecture.rs` fails the build if library code gains
file, network, environment or console access, a panic, or a dependency.

Report a security problem privately, as
[SECURITY.md](https://github.com/saimskywalker/imaji-structural-sni/blob/main/SECURITY.md)
describes.

## The SNI documents

SNI standards are copyrighted by BSN and sold commercially. This crate
implements the equations and procedures they set out, which are methods and
facts rather than copyrightable expression, and cites clause numbers so a
result can be traced back. It reproduces no text and no table.

The profile catalogue is manufacturer data for the JIS G3192 / SNI 07-0329
hot-rolled series, not standard text. Its `Zx` values are computed from the
plate geometry, ignoring root fillets, which is slightly conservative.

You still need the standards. This crate is not a substitute for them.

**Disclaimer.** This library is a calculation aid. It is not a substitute
for a licensed engineer's judgement, and no result from it should be used in
a real design without being checked against the governing edition of the
relevant SNI standard. The author accepts no liability for the use of these
calculations.

For irrigation and hydraulic structures, see
[imaji-tirta](https://github.com/saimskywalker/imaji-tirta).

## Contributing

Contributions are welcome, from a doc fix to a new check. The issues below
say what to change, where, and how to tell you are done; some need no
structural engineering at all.

[![good first issue](https://img.shields.io/github/issues/saimskywalker/imaji-structural-sni/good%20first%20issue?label=good%20first%20issue&color=7057ff)](https://github.com/saimskywalker/imaji-structural-sni/issues?q=is%3Aopen+label%3A%22good+first+issue%22+label%3Aaccepted)
[![help wanted](https://img.shields.io/github/issues/saimskywalker/imaji-structural-sni/help%20wanted?label=help%20wanted&color=008672)](https://github.com/saimskywalker/imaji-structural-sni/issues?q=is%3Aopen+label%3A%22help+wanted%22+label%3Aaccepted)
[![documentation](https://img.shields.io/github/issues/saimskywalker/imaji-structural-sni/documentation?label=documentation&color=0075ca)](https://github.com/saimskywalker/imaji-structural-sni/issues?q=is%3Aopen+label%3Adocumentation+label%3Aaccepted)

### Pick something

| Label | What it means |
|---|---|
| `good first issue` | Small and self-contained, with the files to touch and a "Done when" checklist. |
| `help wanted` | Bigger, or needs steel or concrete design background. Ask in the issue if anything is unclear. |
| `documentation` | Docs and wording. Often no Rust needed. |
| `web` | The planned browser version of the steel beam check ([#19](https://github.com/saimskywalker/imaji-structural-sni/issues/19)). |
| `accepted` | Ready to work on. Only issues with this label can be closed by a pull request. |

Comment on the issue before you start, so two people do not do the same
work. If no issue fits, a worked example that the crate gets wrong is the
most useful thing you can bring: open an issue with the input, the expected
value and where it comes from.

### Make the change

```bash
git clone https://github.com/<you>/imaji-structural-sni && cd imaji-structural-sni
cargo run --example steel_beam_check                    # see it work
cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo doc --no-deps              # before a PR
```

### What a pull request needs

The `PR rules` check enforces the first four:

- **`Closes #N`** pointing at an `accepted` issue, one issue per pull
  request, and at most 2 open pull requests per person.
- **A test** for every change under `src/`. A bug fix comes with a test that
  fails without it.
- **At most 400 changed lines** (`Cargo.lock` not counted).
- **No suppressions**: no `#[allow(`, `#[expect(` or `#[rustfmt::skip]`, and
  no lint set to `"allow"`.
- **Sources, not memory.** A new check names its SNI clause and has a test
  built on a worked example whose document, edition and page are in a
  comment. Never copy text or tables from a standard.
- **AI use is fine.** Say which tool and model in the template's "AI use"
  section, write the description yourself, and make sure you understand
  every line you submit.

[CONTRIBUTING.md](https://github.com/saimskywalker/imaji-structural-sni/blob/main/CONTRIBUTING.md)
has the details, and
[AGENTS.md](https://github.com/saimskywalker/imaji-structural-sni/blob/main/AGENTS.md)
is the brief to give a coding agent.

### What you can expect

A reply on new issues and pull requests within 3 days, and a review within
7 days of the checks going green. If that slips, a comment pinging the
maintainer is welcome.

Please follow the
[code of conduct](https://github.com/saimskywalker/imaji-structural-sni/blob/main/CODE_OF_CONDUCT.md).
Changes are listed in the
[CHANGELOG](https://github.com/saimskywalker/imaji-structural-sni/blob/main/CHANGELOG.md).

## License

MIT. See [LICENSE-MIT](https://github.com/saimskywalker/imaji-structural-sni/blob/main/LICENSE-MIT).
