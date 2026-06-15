//! Integration tests exercising the safe API end to end against the statically
//! linked, data-baked xraylib.

use xraylib::consts;

#[test]
fn atomic_weight_iron() {
    let w = xraylib::atomic_weight(26).unwrap();
    assert!((w - 55.845).abs() < 0.01, "Fe atomic weight = {w}");
}

#[test]
fn cross_sections_positive() {
    let cs = xraylib::cs_total(29, 10.0).unwrap();
    assert!(cs.is_finite() && cs > 0.0, "CS_Total(Cu, 10 keV) = {cs}");
}

#[test]
fn fe_kalpha1_line_energy() {
    // KA1_LINE == KL3_LINE (Kα1); Fe Kα1 ≈ 6.40 keV.
    let e = xraylib::line_energy(26, consts::KA1_LINE).unwrap();
    assert!((e - 6.40).abs() < 0.05, "Fe Kα1 line energy = {e}");
}

#[test]
fn fe_k_edge_energy() {
    let e = xraylib::edge_energy(26, consts::K_SHELL).unwrap();
    assert!((e - 7.11).abs() < 0.05, "Fe K-edge energy = {e}");
}

#[test]
fn symbol_conversions() {
    assert_eq!(xraylib::symbol_to_atomic_number("Cu").unwrap(), 29);
    assert_eq!(xraylib::atomic_number_to_symbol(29).unwrap(), "Cu");
}

#[test]
fn errors_are_reported() {
    let err = xraylib::cs_total(0, 10.0).unwrap_err();
    assert_eq!(err.code, xraylib::ErrorCode::InvalidArgument);
    assert!(!err.message.is_empty());
}

#[test]
fn differential_and_polarized() {
    let d = xraylib::dcs_rayl(26, 10.0, std::f64::consts::FRAC_PI_4).unwrap();
    assert!(d > 0.0);
    let p = xraylib::dcsp_compt(26, 10.0, std::f64::consts::FRAC_PI_4, 0.0).unwrap();
    assert!(p >= 0.0);
}

#[test]
fn compound_parser_sio2() {
    let cd = xraylib::compound_parser("SiO2").unwrap();
    assert_eq!(cd.elements, vec![8, 14]); // O, Si ascending
    assert_eq!(cd.n_atoms, vec![2.0, 1.0]);
    assert!((cd.mass_fractions.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(
        (cd.molar_mass - 60.08).abs() < 0.1,
        "molar mass = {}",
        cd.molar_mass
    );
}

#[test]
fn add_compound_data_combines() {
    let water = xraylib::compound_parser("H2O").unwrap();
    let salt = xraylib::compound_parser("NaCl").unwrap();
    let mix = xraylib::add_compound_data(&water, 0.5, &salt, 0.5).unwrap();
    // Mixture of H, O, Na, Cl → 4 distinct elements.
    assert_eq!(mix.elements.len(), 4);
    assert!((mix.mass_fractions.iter().sum::<f64>() - 1.0).abs() < 1e-6);
}

#[test]
fn compound_cross_section() {
    let cs = xraylib::cs_total_cp("Ca5(PO4)3", 10.0).unwrap();
    assert!(cs.is_finite() && cs > 0.0);
}

#[test]
fn nist_compound_by_name() {
    let w = xraylib::get_compound_data_nist_by_name("Water, Liquid").unwrap();
    assert!(
        (w.density - 1.0).abs() < 0.01,
        "water density = {}",
        w.density
    );
    assert_eq!(w.elements, vec![1, 8]);
}

#[test]
fn nist_list_nonempty() {
    let list = xraylib::get_compound_data_nist_list().unwrap();
    assert!(list.len() >= 100);
    assert!(list.iter().any(|n| n.contains("Water")));
}

#[test]
fn refractive_index_complex() {
    let n = xraylib::refractive_index("SiO2", 10.0, 2.65).unwrap();
    // Real part is just below 1 for X-rays.
    assert!(n.re > 0.99 && n.re < 1.0, "Re(n) = {}", n.re);
    assert!(n.im > 0.0, "Im(n) = {}", n.im);
    let re = xraylib::refractive_index_re("SiO2", 10.0, 2.65).unwrap();
    assert!((n.re - re).abs() < 1e-12);
}

#[test]
fn complex_arithmetic() {
    let a = xraylib::Complex { re: 3.0, im: 4.0 };
    assert!((a.abs() - 5.0).abs() < 1e-12);
    let b = xraylib::Complex { re: 1.0, im: 2.0 };
    let c = a * b; // (3+4i)(1+2i) = -5 + 10i
    assert!((c.re + 5.0).abs() < 1e-12 && (c.im - 10.0).abs() < 1e-12);
}

#[test]
fn radionuclide_fe55() {
    let rn = xraylib::get_radionuclide_data_by_name("55Fe").unwrap();
    assert_eq!(rn.name, "55Fe");
    assert_eq!(rn.a, 55);
    assert!(!rn.xray_lines.is_empty());
    assert_eq!(rn.xray_lines.len(), rn.xray_intensities.len());
}

#[test]
fn radionuclide_list_nonempty() {
    let list = xraylib::get_radionuclide_data_list().unwrap();
    assert!(list.iter().any(|n| n == "55Fe"));
}

#[test]
fn crystal_silicon() {
    let si = xraylib::Crystal::get("Si").unwrap();
    assert_eq!(si.name(), "Si");
    assert!((si.a() - 5.431).abs() < 0.01, "Si a = {}", si.a());
    assert!(!si.atoms().is_empty());

    let v = si.unit_cell_volume().unwrap();
    assert!((v - 160.2).abs() < 1.0, "Si cell volume = {v}");

    // Si(111) d-spacing ≈ 3.1356 Å.
    let d = si.d_spacing(1, 1, 1).unwrap();
    assert!((d - 3.1356).abs() < 0.01, "Si(111) d = {d}");

    let theta = si.bragg_angle(8.0, 1, 1, 1).unwrap();
    assert!(theta > 0.0 && theta < std::f64::consts::FRAC_PI_2);

    let f = si.f_h_structure_factor(8.0, 1, 1, 1, 1.0, 1.0).unwrap();
    assert!(f.abs() > 0.0);
}

#[test]
fn crystals_list_has_silicon() {
    let list = xraylib::crystal_get_crystals_list().unwrap();
    assert!(list.iter().any(|n| n == "Si"));
}

#[test]
fn atomic_factors_iron() {
    let f = xraylib::atomic_factors(26, 10.0, 0.5, 1.0).unwrap();
    assert!(f.f0 > 0.0);
}

#[test]
fn kissel_and_auger() {
    assert!(xraylib::cs_fluor_line_kissel(26, consts::KA1_LINE, 10.0).unwrap() > 0.0);
    assert!(xraylib::auger_yield(79, consts::K_SHELL).unwrap() >= 0.0);
}
