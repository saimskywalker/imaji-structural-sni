//! Finite input that overflows: every value here is a finite, positive number
//! that passes the input checks, yet the arithmetic behind it runs past the
//! range of `f64`. The library must return an error, never a result that
//! reads as adequate because a capacity became infinite or NaN.

use imaji_structural_sni::concrete::{check_beam_flexure, ConcreteBeamInput};
use imaji_structural_sni::deflection::{
    cantilever_point_tip, cantilever_uniform, check_deflection, simply_supported_point_at,
    simply_supported_point_centre, simply_supported_uniform, DeflectionLimit,
};
use imaji_structural_sni::loads::{evaluate, lrfd_combinations, LoadSet};
use imaji_structural_sni::seismic::{approximate_period, base_shear, SeismicInput};
use imaji_structural_sni::steel::{
    check_flexure, lateral_torsional_buckling_strength, profiles, stiffened_web_kv, FlexureInput,
    SteelSection, STEEL_E,
};
use imaji_structural_sni::units::{
    Area, Force, Length, LineLoad, LoadEffect, Moment, SecondMoment, Stress,
};
use imaji_structural_sni::SniError;

const FY: Stress = Stress::mpa(240.0);

fn wf400() -> SteelSection {
    profiles::wf("WF 400x200x8x13").expect("bundled profile")
}

fn is_not_finite<T: core::fmt::Debug>(result: Result<T, SniError>) -> bool {
    matches!(result, Err(SniError::NotFinite { .. }))
}

/// `(Lb/rts)^2` overflows, the elastic critical stress becomes `0 * inf = NaN`,
/// and `NaN.min(Mp)` is `Mp`: the beam used to come back as plastic strength.
#[test]
fn an_unbraced_length_that_overflows_is_an_error_not_full_strength() {
    let lb = Length::mm(1.0e300);
    assert!(is_not_finite(lateral_torsional_buckling_strength(
        &wf400(),
        FY,
        STEEL_E,
        lb,
        1.0
    )));
    let input = FlexureInput::new(wf400(), FY, lb, Moment::kn_m(180.0));
    assert!(is_not_finite(check_flexure(&input)));
}

#[test]
fn a_plastic_moment_that_overflows_is_an_error() {
    let mut section = wf400();
    section.zx = imaji_structural_sni::units::SectionModulus::mm3(1.0e306);
    let input = FlexureInput::new(section, FY, Length::m(2.0), Moment::kn_m(180.0));
    assert!(is_not_finite(check_flexure(&input)));
}

#[test]
fn a_stiffener_spacing_that_overflows_kv_is_an_error() {
    assert!(is_not_finite(stiffened_web_kv(1.0e-200)));
}

#[test]
fn a_concrete_capacity_that_overflows_is_an_error() {
    let input = ConcreteBeamInput::new(
        Length::mm(300.0),
        Length::mm(1.0e306),
        Area::mm2(1500.0),
        Stress::mpa(25.0),
        Stress::mpa(400.0),
        Moment::kn_m(200.0),
    );
    assert!(is_not_finite(check_beam_flexure(&input)));
}

/// A denominator so small that `span / denominator` is infinite used to allow
/// any deflection at all.
#[test]
fn a_deflection_limit_that_overflows_is_an_error() {
    let limit = DeflectionLimit::SpanOver(1.0e-320);
    assert!(is_not_finite(limit.allowable(Length::m(6.0))));
    assert!(is_not_finite(check_deflection(
        Length::mm(12.0),
        Length::m(6.0),
        limit
    )));
}

#[test]
fn deflection_formulas_that_overflow_are_errors() {
    let w = LineLoad::kn_per_m(10.0);
    let p = Force::kn(10.0);
    let span = Length::mm(1.0e110);
    let i = SecondMoment::mm4(1.0e8);
    assert!(is_not_finite(simply_supported_uniform(w, span, STEEL_E, i)));
    assert!(is_not_finite(simply_supported_point_centre(
        p, span, STEEL_E, i
    )));
    assert!(is_not_finite(simply_supported_point_at(
        p,
        Length::mm(5.0e109),
        span,
        STEEL_E,
        i
    )));
    assert!(is_not_finite(cantilever_uniform(w, span, STEEL_E, i)));
    assert!(is_not_finite(cantilever_point_tip(p, span, STEEL_E, i)));
}

#[test]
fn a_load_combination_that_overflows_is_an_error() {
    let loads = LoadSet::zero()
        .with_dead(LoadEffect::new(1.0e308))
        .with_live(LoadEffect::new(1.0e308));
    assert!(is_not_finite(evaluate(&lrfd_combinations(), &loads)));
}

#[test]
fn a_period_or_base_shear_that_overflows_is_an_error() {
    assert!(is_not_finite(approximate_period(
        0.0724,
        Length::m(20.0),
        1.0e6
    )));

    let input = SeismicInput {
        sds: 0.7,
        sd1: 0.4,
        s1: None,
        r: 1.0e-300,
        ie: 1.0,
        period: 0.8,
        tl: 20.0,
        weight: Force::n(1.0e300),
    };
    assert!(is_not_finite(base_shear(&input)));
}
