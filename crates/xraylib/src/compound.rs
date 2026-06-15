//! Compound parsing, NIST compound database, and element symbol/number
//! conversion.

use std::os::raw::c_void;
use std::ptr;

use crate::error::{check, cstring, null_error, string_from, take_string_list, vec_f64, vec_i32};
use crate::{Error, ErrorCode, Result, sys};

/// Result of parsing a chemical formula with [`compound_parser`].
///
/// `elements`, `mass_fractions`, and `n_atoms` are parallel arrays ordered by
/// ascending atomic number. For `SiO2`: elements `[8, 14]`, mass fractions
/// `[0.4675, 0.5325]`, n_atoms `[2.0, 1.0]`.
#[derive(Debug, Clone, PartialEq)]
pub struct CompoundData {
    /// Atomic numbers of the elements present, ascending.
    pub elements: Vec<i32>,
    /// Mass fraction of each element (sums to 1).
    pub mass_fractions: Vec<f64>,
    /// Number of atoms of each element in the formula unit.
    pub n_atoms: Vec<f64>,
    /// Total number of atoms in the formula unit.
    pub n_atoms_all: f64,
    /// Molar mass of the compound (g/mol).
    pub molar_mass: f64,
}

/// # Safety
/// `p` must be a valid `compoundData` produced by xraylib.
unsafe fn read_compound_data(p: *const sys::compoundData) -> CompoundData {
    let cd = unsafe { &*p };
    let n = cd.nElements.max(0) as usize;
    CompoundData {
        elements: unsafe { vec_i32(cd.Elements, n) },
        mass_fractions: unsafe { vec_f64(cd.massFractions, n) },
        n_atoms: unsafe { vec_f64(cd.nAtoms, n) },
        n_atoms_all: cd.nAtomsAll,
        molar_mass: cd.molarMass,
    }
}

/// Parse a chemical formula such as `"Ca5(PO4)3"` or `"SiO2"`.
pub fn compound_parser(compound: &str) -> Result<CompoundData> {
    let s = cstring(compound)?;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::CompoundParser(s.as_ptr(), &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("CompoundParser"));
    }
    let cd = unsafe { read_compound_data(p) };
    unsafe { sys::FreeCompoundData(p) };
    Ok(cd)
}

/// Combine two parsed compounds weighted by mass (`weight_a + weight_b`
/// typically ≤ 1.0).
pub fn add_compound_data(
    a: &CompoundData,
    weight_a: f64,
    b: &CompoundData,
    weight_b: f64,
) -> Result<CompoundData> {
    let a_c = to_c_compound(a)?;
    let b_c = to_c_compound(b)?;
    // The C routine reads but does not retain these borrowed arrays.
    let p = unsafe { sys::add_compound_data(a_c, weight_a, b_c, weight_b) };
    if p.is_null() {
        return Err(null_error("add_compound_data"));
    }
    let cd = unsafe { read_compound_data(p) };
    // Result's inner arrays are heap-allocated; FreeCompoundData frees them all.
    unsafe { sys::FreeCompoundData(p) };
    Ok(cd)
}

/// Build a borrowed C `compoundData` view over a Rust [`CompoundData`].
///
/// The returned struct points into `cd`'s `Vec`s and is only valid while `cd`
/// is borrowed; it must not outlive this call's arguments.
fn to_c_compound(cd: &CompoundData) -> Result<sys::compoundData> {
    let n = cd.elements.len();
    if cd.mass_fractions.len() != n || cd.n_atoms.len() != n {
        return Err(Error {
            code: ErrorCode::InvalidArgument,
            message: "CompoundData elements/mass_fractions/n_atoms length mismatch".to_string(),
        });
    }
    Ok(sys::compoundData {
        nElements: n as i32,
        nAtomsAll: cd.n_atoms_all,
        Elements: cd.elements.as_ptr() as *mut i32,
        massFractions: cd.mass_fractions.as_ptr() as *mut f64,
        nAtoms: cd.n_atoms.as_ptr() as *mut f64,
        molarMass: cd.molar_mass,
    })
}

/// A compound from the built-in NIST database.
#[derive(Debug, Clone, PartialEq)]
pub struct CompoundDataNist {
    /// Compound name.
    pub name: String,
    /// Atomic numbers of the elements present.
    pub elements: Vec<i32>,
    /// Mass fraction of each element.
    pub mass_fractions: Vec<f64>,
    /// Density (g/cm³).
    pub density: f64,
}

/// # Safety
/// `p` must be a valid `compoundDataNIST` produced by xraylib.
unsafe fn read_nist(p: *const sys::compoundDataNIST) -> CompoundDataNist {
    let cd = unsafe { &*p };
    let n = cd.nElements.max(0) as usize;
    CompoundDataNist {
        name: unsafe { string_from(cd.name) },
        elements: unsafe { vec_i32(cd.Elements, n) },
        mass_fractions: unsafe { vec_f64(cd.massFractions, n) },
        density: cd.density,
    }
}

/// Look up a NIST compound by name (e.g. `"Water, Liquid"`).
pub fn get_compound_data_nist_by_name(name: &str) -> Result<CompoundDataNist> {
    let s = cstring(name)?;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetCompoundDataNISTByName(s.as_ptr(), &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("GetCompoundDataNISTByName"));
    }
    let r = unsafe { read_nist(p) };
    unsafe { sys::FreeCompoundDataNIST(p) };
    Ok(r)
}

/// Look up a NIST compound by its table index (see the `NIST_COMPOUND_*`
/// constants in [`xraylib_sys`]).
pub fn get_compound_data_nist_by_index(index: i32) -> Result<CompoundDataNist> {
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetCompoundDataNISTByIndex(index, &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("GetCompoundDataNISTByIndex"));
    }
    let r = unsafe { read_nist(p) };
    unsafe { sys::FreeCompoundDataNIST(p) };
    Ok(r)
}

/// Names of every compound in the built-in NIST database.
pub fn get_compound_data_nist_list() -> Result<Vec<String>> {
    let mut n: i32 = 0;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::GetCompoundDataNISTList(&mut n, &mut err) };
    unsafe { check((), err)? };
    Ok(unsafe { take_string_list(p, n) })
}

/// Atomic number for an element symbol (e.g. `"Fe"` → `26`).
pub fn symbol_to_atomic_number(symbol: &str) -> Result<i32> {
    let s = cstring(symbol)?;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let z = unsafe { sys::SymbolToAtomicNumber(s.as_ptr(), &mut err) };
    unsafe { check(z, err) }
}

/// Element symbol for an atomic number (e.g. `26` → `"Fe"`).
pub fn atomic_number_to_symbol(z: i32) -> Result<String> {
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::AtomicNumberToSymbol(z, &mut err) };
    unsafe { check((), err)? };
    if p.is_null() {
        return Err(null_error("AtomicNumberToSymbol"));
    }
    let s = unsafe { string_from(p) };
    unsafe { sys::xrlFree(p as *mut c_void) };
    Ok(s)
}
