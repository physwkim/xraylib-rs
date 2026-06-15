//! Scalar (`f64`-returning) xraylib functions: atomic data, cross sections,
//! differential/polarized scattering, scattering factors, fluorescence and
//! Kissel cross sections, anomalous factors, Compton profiles, and the
//! compound-parser (`*_CP`) and refractive-index variants.

use crate::error::{check, cstring};
use crate::{Complex, Result, sys};

// --- (Z) -------------------------------------------------------------------
wrap_z! {
    /// Atomic weight of element `z` (g/mol).
    atomic_weight => AtomicWeight,
    /// Density of pure element `z` (g/cm³).
    element_density => ElementDensity,
}

// --- (Z, f64) --------------------------------------------------------------
wrap_zd! {
    /// Total cross section at energy `e` (keV) for element `z` (cm²/g).
    cs_total(e) => CS_Total,
    /// Photoelectric absorption cross section (cm²/g).
    cs_photo(e) => CS_Photo,
    /// Rayleigh (coherent) scattering cross section (cm²/g).
    cs_rayl(e) => CS_Rayl,
    /// Compton (incoherent) scattering cross section (cm²/g).
    cs_compt(e) => CS_Compt,
    /// Mass-energy absorption cross section (cm²/g).
    cs_energy(e) => CS_Energy,
    /// Total cross section (barn/atom).
    csb_total(e) => CSb_Total,
    /// Photoelectric cross section (barn/atom).
    csb_photo(e) => CSb_Photo,
    /// Rayleigh cross section (barn/atom).
    csb_rayl(e) => CSb_Rayl,
    /// Compton cross section (barn/atom).
    csb_compt(e) => CSb_Compt,
    /// Total photoelectric cross section using Kissel data (cm²/g).
    cs_photo_total(e) => CS_Photo_Total,
    /// Total photoelectric cross section using Kissel data (barn/atom).
    csb_photo_total(e) => CSb_Photo_Total,
    /// Total cross section using Kissel photoelectric data (cm²/g).
    cs_total_kissel(e) => CS_Total_Kissel,
    /// Total cross section using Kissel photoelectric data (barn/atom).
    csb_total_kissel(e) => CSb_Total_Kissel,
    /// Real part of the anomalous scattering factor.
    fi(e) => Fi,
    /// Imaginary part of the anomalous scattering factor.
    fii(e) => Fii,
    /// Atomic form factor for Rayleigh scattering at momentum transfer `q`.
    ff_rayl(q) => FF_Rayl,
    /// Incoherent scattering function at momentum transfer `q`.
    sf_compt(q) => SF_Compt,
    /// Compton profile at electron momentum `pz` (total).
    compton_profile(pz) => ComptonProfile,
}

// --- (Z, i32) --------------------------------------------------------------
wrap_zi! {
    /// Energy (keV) of fluorescence `line` for element `z`.
    line_energy(line) => LineEnergy,
    /// Fractional radiative rate of `line` for element `z`.
    rad_rate(line) => RadRate,
    /// Fluorescence yield of `shell` for element `z`.
    fluor_yield(shell) => FluorYield,
    /// Absorption-edge energy (keV) of `shell` for element `z`.
    edge_energy(shell) => EdgeEnergy,
    /// Absorption-edge jump factor of `shell` for element `z`.
    jump_factor(shell) => JumpFactor,
    /// Coster–Kronig transition probability for `trans` of element `z`.
    cos_kron_trans_prob(trans) => CosKronTransProb,
    /// Electron configuration (Kissel) of `shell` for element `z`.
    electron_config(shell) => ElectronConfig,
    /// Atomic level width (keV) of `shell` for element `z`.
    atomic_level_width(shell) => AtomicLevelWidth,
    /// Auger non-radiative rate for transition `auger_trans` of element `z`.
    auger_rate(auger_trans) => AugerRate,
    /// Auger yield of `shell` for element `z`.
    auger_yield(shell) => AugerYield,
}

// --- (Z, i32, f64) ---------------------------------------------------------
wrap_zid! {
    /// Fluorescent-line cross section (cm²/g).
    cs_fluor_line(line, e) => CS_FluorLine,
    /// Fluorescent-line cross section (barn/atom).
    csb_fluor_line(line, e) => CSb_FluorLine,
    /// Fluorescence cross section for an entire `shell` (cm²/g).
    cs_fluor_shell(shell, e) => CS_FluorShell,
    /// Fluorescence cross section for an entire `shell` (barn/atom).
    csb_fluor_shell(shell, e) => CSb_FluorShell,
    /// Partial photoelectric cross section for `shell` (cm²/g).
    cs_photo_partial(shell, e) => CS_Photo_Partial,
    /// Partial photoelectric cross section for `shell` (barn/atom).
    csb_photo_partial(shell, e) => CSb_Photo_Partial,
    /// Compton profile of `shell` at electron momentum `pz` (partial).
    compton_profile_partial(shell, pz) => ComptonProfile_Partial,
    /// Fluorescent-line cross section, Kissel (cm²/g).
    cs_fluor_line_kissel(line, e) => CS_FluorLine_Kissel,
    /// Fluorescent-line cross section, Kissel (barn/atom).
    csb_fluor_line_kissel(line, e) => CSb_FluorLine_Kissel,
    /// Fluorescent-line cross section, Kissel with full cascade (cm²/g).
    cs_fluor_line_kissel_cascade(line, e) => CS_FluorLine_Kissel_Cascade,
    /// Fluorescent-line cross section, Kissel with full cascade (barn/atom).
    csb_fluor_line_kissel_cascade(line, e) => CSb_FluorLine_Kissel_Cascade,
    /// Fluorescent-line cross section, Kissel non-radiative cascade (cm²/g).
    cs_fluor_line_kissel_nonradiative_cascade(line, e) => CS_FluorLine_Kissel_Nonradiative_Cascade,
    /// Fluorescent-line cross section, Kissel non-radiative cascade (barn/atom).
    csb_fluor_line_kissel_nonradiative_cascade(line, e) => CSb_FluorLine_Kissel_Nonradiative_Cascade,
    /// Fluorescent-line cross section, Kissel radiative cascade (cm²/g).
    cs_fluor_line_kissel_radiative_cascade(line, e) => CS_FluorLine_Kissel_Radiative_Cascade,
    /// Fluorescent-line cross section, Kissel radiative cascade (barn/atom).
    csb_fluor_line_kissel_radiative_cascade(line, e) => CSb_FluorLine_Kissel_Radiative_Cascade,
    /// Fluorescent-line cross section, Kissel without cascade (cm²/g).
    cs_fluor_line_kissel_no_cascade(line, e) => CS_FluorLine_Kissel_no_Cascade,
    /// Fluorescent-line cross section, Kissel without cascade (barn/atom).
    csb_fluor_line_kissel_no_cascade(line, e) => CSb_FluorLine_Kissel_no_Cascade,
    /// Shell fluorescence cross section, Kissel (cm²/g).
    cs_fluor_shell_kissel(shell, e) => CS_FluorShell_Kissel,
    /// Shell fluorescence cross section, Kissel (barn/atom).
    csb_fluor_shell_kissel(shell, e) => CSb_FluorShell_Kissel,
    /// Shell fluorescence cross section, Kissel with full cascade (cm²/g).
    cs_fluor_shell_kissel_cascade(shell, e) => CS_FluorShell_Kissel_Cascade,
    /// Shell fluorescence cross section, Kissel with full cascade (barn/atom).
    csb_fluor_shell_kissel_cascade(shell, e) => CSb_FluorShell_Kissel_Cascade,
    /// Shell fluorescence cross section, Kissel non-radiative cascade (cm²/g).
    cs_fluor_shell_kissel_nonradiative_cascade(shell, e) => CS_FluorShell_Kissel_Nonradiative_Cascade,
    /// Shell fluorescence cross section, Kissel non-radiative cascade (barn/atom).
    csb_fluor_shell_kissel_nonradiative_cascade(shell, e) => CSb_FluorShell_Kissel_Nonradiative_Cascade,
    /// Shell fluorescence cross section, Kissel radiative cascade (cm²/g).
    cs_fluor_shell_kissel_radiative_cascade(shell, e) => CS_FluorShell_Kissel_Radiative_Cascade,
    /// Shell fluorescence cross section, Kissel radiative cascade (barn/atom).
    csb_fluor_shell_kissel_radiative_cascade(shell, e) => CSb_FluorShell_Kissel_Radiative_Cascade,
    /// Shell fluorescence cross section, Kissel without cascade (cm²/g).
    cs_fluor_shell_kissel_no_cascade(shell, e) => CS_FluorShell_Kissel_no_Cascade,
    /// Shell fluorescence cross section, Kissel without cascade (barn/atom).
    csb_fluor_shell_kissel_no_cascade(shell, e) => CSb_FluorShell_Kissel_no_Cascade,
}

// --- (Z, f64, f64) ---------------------------------------------------------
wrap_zdd! {
    /// Differential Rayleigh cross section at energy `e`, angle `theta` (cm²/g/sr).
    dcs_rayl(e, theta) => DCS_Rayl,
    /// Differential Compton cross section at energy `e`, angle `theta` (cm²/g/sr).
    dcs_compt(e, theta) => DCS_Compt,
    /// Differential Rayleigh cross section (barn/atom/sr).
    dcsb_rayl(e, theta) => DCSb_Rayl,
    /// Differential Compton cross section (barn/atom/sr).
    dcsb_compt(e, theta) => DCSb_Compt,
}

// --- (Z, f64, f64, f64) ----------------------------------------------------
wrap_zddd! {
    /// Polarized differential Rayleigh cross section (cm²/g/sr).
    dcsp_rayl(e, theta, phi) => DCSP_Rayl,
    /// Polarized differential Compton cross section (cm²/g/sr).
    dcsp_compt(e, theta, phi) => DCSP_Compt,
    /// Polarized differential Rayleigh cross section (barn/atom/sr).
    dcspb_rayl(e, theta, phi) => DCSPb_Rayl,
    /// Polarized differential Compton cross section (barn/atom/sr).
    dcspb_compt(e, theta, phi) => DCSPb_Compt,
}

// --- (f64) -----------------------------------------------------------------
wrap_d! {
    /// Klein–Nishina total cross section at energy `e` (barn).
    cs_kn(e) => CS_KN,
    /// Thomson differential cross section at scattering angle `theta`.
    dcs_thoms(theta) => DCS_Thoms,
}

// --- (f64, f64) ------------------------------------------------------------
wrap_dd! {
    /// Klein–Nishina differential cross section at energy `e`, angle `theta`.
    dcs_kn(e, theta) => DCS_KN,
    /// Momentum transfer for energy `e` and scattering angle `theta`.
    moment_transf(e, theta) => MomentTransf,
    /// Photon energy after Compton scattering of `e0` at angle `theta`.
    compton_energy(e0, theta) => ComptonEnergy,
    /// Polarized Thomson differential cross section at `theta`, `phi`.
    dcsp_thoms(theta, phi) => DCSP_Thoms,
}

// --- (f64, f64, f64) -------------------------------------------------------
wrap_ddd! {
    /// Polarized Klein–Nishina differential cross section at `e`, `theta`, `phi`.
    dcsp_kn(e, theta, phi) => DCSP_KN,
}

// --- compound parser variants: (compound, f64) -----------------------------
wrap_cp_d! {
    /// Total cross section of a compound (cm²/g).
    cs_total_cp(e) => CS_Total_CP,
    /// Photoelectric cross section of a compound (cm²/g).
    cs_photo_cp(e) => CS_Photo_CP,
    /// Rayleigh cross section of a compound (cm²/g).
    cs_rayl_cp(e) => CS_Rayl_CP,
    /// Compton cross section of a compound (cm²/g).
    cs_compt_cp(e) => CS_Compt_CP,
    /// Total cross section of a compound (barn/atom).
    csb_total_cp(e) => CSb_Total_CP,
    /// Photoelectric cross section of a compound (barn/atom).
    csb_photo_cp(e) => CSb_Photo_CP,
    /// Rayleigh cross section of a compound (barn/atom).
    csb_rayl_cp(e) => CSb_Rayl_CP,
    /// Compton cross section of a compound (barn/atom).
    csb_compt_cp(e) => CSb_Compt_CP,
    /// Total photoelectric cross section of a compound, Kissel (cm²/g).
    cs_photo_total_cp(e) => CS_Photo_Total_CP,
    /// Total photoelectric cross section of a compound, Kissel (barn/atom).
    csb_photo_total_cp(e) => CSb_Photo_Total_CP,
    /// Total cross section of a compound, Kissel (cm²/g).
    cs_total_kissel_cp(e) => CS_Total_Kissel_CP,
    /// Total cross section of a compound, Kissel (barn/atom).
    csb_total_kissel_cp(e) => CSb_Total_Kissel_CP,
    /// Mass-energy absorption cross section of a compound (cm²/g).
    cs_energy_cp(e) => CS_Energy_CP,
}

// --- compound parser variants: (compound, f64, f64) ------------------------
wrap_cp_dd! {
    /// Differential Rayleigh cross section of a compound (cm²/g/sr).
    dcs_rayl_cp(e, theta) => DCS_Rayl_CP,
    /// Differential Compton cross section of a compound (cm²/g/sr).
    dcs_compt_cp(e, theta) => DCS_Compt_CP,
    /// Differential Rayleigh cross section of a compound (barn/atom/sr).
    dcsb_rayl_cp(e, theta) => DCSb_Rayl_CP,
    /// Differential Compton cross section of a compound (barn/atom/sr).
    dcsb_compt_cp(e, theta) => DCSb_Compt_CP,
    /// Real part of the refractive index of a compound at energy `e`, `density` (g/cm³).
    refractive_index_re(e, density) => Refractive_Index_Re,
    /// Imaginary part of the refractive index of a compound at energy `e`, `density` (g/cm³).
    refractive_index_im(e, density) => Refractive_Index_Im,
}

// --- compound parser variants: (compound, f64, f64, f64) -------------------
wrap_cp_ddd! {
    /// Polarized differential Rayleigh cross section of a compound (cm²/g/sr).
    dcsp_rayl_cp(e, theta, phi) => DCSP_Rayl_CP,
    /// Polarized differential Compton cross section of a compound (cm²/g/sr).
    dcsp_compt_cp(e, theta, phi) => DCSP_Compt_CP,
    /// Polarized differential Rayleigh cross section of a compound (barn/atom/sr).
    dcspb_rayl_cp(e, theta, phi) => DCSPb_Rayl_CP,
    /// Polarized differential Compton cross section of a compound (barn/atom/sr).
    dcspb_compt_cp(e, theta, phi) => DCSPb_Compt_CP,
}

/// Complex refractive index of a compound at energy `e` (keV) and `density`
/// (g/cm³).
pub fn refractive_index(compound: &str, e: f64, density: f64) -> Result<Complex> {
    let s = cstring(compound)?;
    let mut err: *mut sys::xrl_error = std::ptr::null_mut();
    let v = unsafe { sys::Refractive_Index(s.as_ptr(), e, density, &mut err) };
    unsafe { check(Complex::from(v), err) }
}
