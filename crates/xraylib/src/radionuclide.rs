//! Radionuclide database (emitted X-ray lines and gamma rays per decay).

use std::ptr;

use crate::error::{check, cstring, null_error, string_from, take_string_list, vec_f64, vec_i32};
use crate::{Result, sys};

/// A radionuclide and its emission spectrum, from the built-in database.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioNuclideData {
    /// Name, e.g. `"55Fe"`.
    pub name: String,
    /// Atomic number of the radionuclide.
    pub z: i32,
    /// Mass number.
    pub a: i32,
    /// Neutron number.
    pub n: i32,
    /// Atomic number of the nuclide after decay (use for X-ray line energies).
    pub z_xray: i32,
    /// Emitted characteristic X-ray line identifiers (`*_LINE` constants).
    pub xray_lines: Vec<i32>,
    /// Photons per disintegration for each X-ray line.
    pub xray_intensities: Vec<f64>,
    /// Emitted gamma-ray energies (keV).
    pub gamma_energies: Vec<f64>,
    /// Photons per disintegration for each gamma ray.
    pub gamma_intensities: Vec<f64>,
}

/// # Safety
/// `p` must be a valid `radioNuclideData` produced by xraylib.
unsafe fn read_radionuclide(p: *const sys::radioNuclideData) -> RadioNuclideData {
    let rn = unsafe { &*p };
    let n_xrays = rn.nXrays.max(0) as usize;
    let n_gammas = rn.nGammas.max(0) as usize;
    RadioNuclideData {
        name: unsafe { string_from(rn.name) },
        z: rn.Z,
        a: rn.A,
        n: rn.N,
        z_xray: rn.Z_xray,
        xray_lines: unsafe { vec_i32(rn.XrayLines, n_xrays) },
        xray_intensities: unsafe { vec_f64(rn.XrayIntensities, n_xrays) },
        gamma_energies: unsafe { vec_f64(rn.GammaEnergies, n_gammas) },
        gamma_intensities: unsafe { vec_f64(rn.GammaIntensities, n_gammas) },
    }
}

/// Look up a radionuclide by name (e.g. `"55Fe"`).
pub fn get_radionuclide_data_by_name(name: &str) -> Result<RadioNuclideData> {
    let s = cstring(name)?;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetRadioNuclideDataByName(s.as_ptr(), &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("GetRadioNuclideDataByName"));
    }
    let r = unsafe { read_radionuclide(p) };
    unsafe { sys::FreeRadioNuclideData(p) };
    Ok(r)
}

/// Look up a radionuclide by its table index (see the `RADIO_NUCLIDE_*`
/// constants in [`xraylib_sys`]).
pub fn get_radionuclide_data_by_index(index: i32) -> Result<RadioNuclideData> {
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetRadioNuclideDataByIndex(index, &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("GetRadioNuclideDataByIndex"));
    }
    let r = unsafe { read_radionuclide(p) };
    unsafe { sys::FreeRadioNuclideData(p) };
    Ok(r)
}

/// Names of every radionuclide in the built-in database.
pub fn get_radionuclide_data_list() -> Result<Vec<String>> {
    let mut n: i32 = 0;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetRadioNuclideDataList(&mut n, &mut err) };
    unsafe { check((), err)? };
    Ok(unsafe { take_string_list(p, n) })
}
