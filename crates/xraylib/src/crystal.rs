//! Crystal diffraction: crystal structures, structure factors, Bragg angles,
//! and d-spacings.
//!
//! [`Crystal`] and [`CrystalArray`] are owning handles around the C structs and
//! free their memory on drop. They hold raw pointers and are therefore neither
//! `Send` nor `Sync` (xraylib's crystal routines are not thread-safe).

use std::ptr;

use crate::error::{check, check_status, cstring, null_error, string_from, take_string_list};
use crate::{Complex, Result, sys};

/// One atom within a crystal unit cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrystalAtom {
    /// Atomic number.
    pub z_atom: i32,
    /// Fractional contribution (normally 1.0).
    pub fraction: f64,
    /// Position along `a`, in fractions of the unit cell.
    pub x: f64,
    /// Position along `b`, in fractions of the unit cell.
    pub y: f64,
    /// Position along `c`, in fractions of the unit cell.
    pub z: f64,
}

impl From<sys::Crystal_Atom> for CrystalAtom {
    fn from(a: sys::Crystal_Atom) -> Self {
        CrystalAtom {
            z_atom: a.Zatom,
            fraction: a.fraction,
            x: a.x,
            y: a.y,
            z: a.z,
        }
    }
}

/// Atomic scattering factors returned by [`atomic_factors`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtomicFactors {
    /// Non-resonant form factor `f0`.
    pub f0: f64,
    /// Real anomalous correction `f'`.
    pub f_prime: f64,
    /// Imaginary anomalous correction `f''`.
    pub f_prime2: f64,
}

/// Compute the atomic scattering factors `f0`, `f'`, `f''` for element `z` at
/// the given `energy` (keV), momentum transfer `q`, and `debye_factor`.
pub fn atomic_factors(z: i32, energy: f64, q: f64, debye_factor: f64) -> Result<AtomicFactors> {
    let mut f0 = 0.0;
    let mut f_prime = 0.0;
    let mut f_prime2 = 0.0;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let rc = unsafe {
        sys::Atomic_Factors(
            z,
            energy,
            q,
            debye_factor,
            &mut f0,
            &mut f_prime,
            &mut f_prime2,
            &mut err,
        )
    };
    unsafe { check_status(rc, err, "Atomic_Factors")? };
    Ok(AtomicFactors {
        f0,
        f_prime,
        f_prime2,
    })
}

/// An owning handle to a crystal structure (frees via `Crystal_Free` on drop).
pub struct Crystal {
    ptr: *mut sys::Crystal_Struct,
}

impl Crystal {
    /// Look up a crystal by material name from the built-in database
    /// (e.g. `"Si"`, `"Ge"`, `"Diamond"`).
    pub fn get(material: &str) -> Result<Crystal> {
        let s = cstring(material)?;
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let p = unsafe { sys::Crystal_GetCrystal(s.as_ptr(), ptr::null_mut(), &mut err) };
        unsafe { check((), err)? };
        if p.is_null() {
            return Err(null_error("Crystal_GetCrystal"));
        }
        Ok(Crystal { ptr: p })
    }

    fn as_ref(&self) -> &sys::Crystal_Struct {
        unsafe { &*self.ptr }
    }

    /// Crystal name.
    pub fn name(&self) -> String {
        unsafe { string_from(self.as_ref().name) }
    }
    /// Unit cell length `a` (Å).
    pub fn a(&self) -> f64 {
        self.as_ref().a
    }
    /// Unit cell length `b` (Å).
    pub fn b(&self) -> f64 {
        self.as_ref().b
    }
    /// Unit cell length `c` (Å).
    pub fn c(&self) -> f64 {
        self.as_ref().c
    }
    /// Unit cell angle `alpha` (degrees).
    pub fn alpha(&self) -> f64 {
        self.as_ref().alpha
    }
    /// Unit cell angle `beta` (degrees).
    pub fn beta(&self) -> f64 {
        self.as_ref().beta
    }
    /// Unit cell angle `gamma` (degrees).
    pub fn gamma(&self) -> f64 {
        self.as_ref().gamma
    }
    /// Cached unit cell volume (Å³); may be zero until computed.
    pub fn volume(&self) -> f64 {
        self.as_ref().volume
    }

    /// Atoms in the unit cell.
    pub fn atoms(&self) -> Vec<CrystalAtom> {
        let c = self.as_ref();
        let n = c.n_atom.max(0) as usize;
        if c.atom.is_null() || n == 0 {
            return Vec::new();
        }
        unsafe { std::slice::from_raw_parts(c.atom, n) }
            .iter()
            .map(|a| CrystalAtom::from(*a))
            .collect()
    }

    /// Make an independent copy of this crystal.
    pub fn make_copy(&self) -> Result<Crystal> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let p = unsafe { sys::Crystal_MakeCopy(self.ptr, &mut err) };
        unsafe { check((), err)? };
        if p.is_null() {
            return Err(null_error("Crystal_MakeCopy"));
        }
        Ok(Crystal { ptr: p })
    }

    /// Unit cell volume (Å³).
    pub fn unit_cell_volume(&self) -> Result<f64> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v = unsafe { sys::Crystal_UnitCellVolume(self.ptr, &mut err) };
        unsafe { check(v, err) }
    }

    /// d-spacing (Å) between the `(i, j, k)` planes.
    pub fn d_spacing(&self, i_miller: i32, j_miller: i32, k_miller: i32) -> Result<f64> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v = unsafe { sys::Crystal_dSpacing(self.ptr, i_miller, j_miller, k_miller, &mut err) };
        unsafe { check(v, err) }
    }

    /// Bragg angle (radians) for the `(i, j, k)` reflection at `energy` (keV).
    pub fn bragg_angle(
        &self,
        energy: f64,
        i_miller: i32,
        j_miller: i32,
        k_miller: i32,
    ) -> Result<f64> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v =
            unsafe { sys::Bragg_angle(self.ptr, energy, i_miller, j_miller, k_miller, &mut err) };
        unsafe { check(v, err) }
    }

    /// Q scattering amplitude `sin(theta) / wavelength` for the reflection.
    pub fn q_scattering_amplitude(
        &self,
        energy: f64,
        i_miller: i32,
        j_miller: i32,
        k_miller: i32,
        rel_angle: f64,
    ) -> Result<f64> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v = unsafe {
            sys::Q_scattering_amplitude(
                self.ptr, energy, i_miller, j_miller, k_miller, rel_angle, &mut err,
            )
        };
        unsafe { check(v, err) }
    }

    /// Structure factor `F_H` for the `(i, j, k)` reflection.
    pub fn f_h_structure_factor(
        &self,
        energy: f64,
        i_miller: i32,
        j_miller: i32,
        k_miller: i32,
        debye_factor: f64,
        rel_angle: f64,
    ) -> Result<Complex> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v = unsafe {
            sys::Crystal_F_H_StructureFactor(
                self.ptr,
                energy,
                i_miller,
                j_miller,
                k_miller,
                debye_factor,
                rel_angle,
                &mut err,
            )
        };
        unsafe { check(Complex::from(v), err) }
    }

    /// Structure factor `F_H` with per-term flags (`0` = drop term, `1` = unit
    /// `f0`, `2` = use computed value).
    #[allow(clippy::too_many_arguments)]
    pub fn f_h_structure_factor_partial(
        &self,
        energy: f64,
        i_miller: i32,
        j_miller: i32,
        k_miller: i32,
        debye_factor: f64,
        rel_angle: f64,
        f0_flag: i32,
        f_prime_flag: i32,
        f_prime2_flag: i32,
    ) -> Result<Complex> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let v = unsafe {
            sys::Crystal_F_H_StructureFactor_Partial(
                self.ptr,
                energy,
                i_miller,
                j_miller,
                k_miller,
                debye_factor,
                rel_angle,
                f0_flag,
                f_prime_flag,
                f_prime2_flag,
                &mut err,
            )
        };
        unsafe { check(Complex::from(v), err) }
    }

    /// Add a copy of this crystal to the built-in crystal array. Not
    /// thread-safe with respect to other accesses of the built-in array.
    pub fn add_to_builtin(&self) -> Result<()> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let rc = unsafe { sys::Crystal_AddCrystal(self.ptr, ptr::null_mut(), &mut err) };
        unsafe { check_status(rc, err, "Crystal_AddCrystal") }
    }
}

impl Drop for Crystal {
    fn drop(&mut self) {
        unsafe { sys::Crystal_Free(self.ptr) };
    }
}

/// An owning, user-managed array of crystal structures (frees via
/// `Crystal_ArrayFree` on drop).
pub struct CrystalArray {
    ptr: *mut sys::Crystal_Array,
}

impl CrystalArray {
    /// Allocate a new crystal array with capacity `n_crystal_alloc`.
    pub fn new(n_crystal_alloc: i32) -> Result<CrystalArray> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let p = unsafe { sys::Crystal_ArrayInit(n_crystal_alloc, &mut err) };
        unsafe { check((), err)? };
        if p.is_null() {
            return Err(null_error("Crystal_ArrayInit"));
        }
        Ok(CrystalArray { ptr: p })
    }

    /// Look up a crystal by material name within this array.
    pub fn get_crystal(&self, material: &str) -> Result<Crystal> {
        let s = cstring(material)?;
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let p = unsafe { sys::Crystal_GetCrystal(s.as_ptr(), self.ptr, &mut err) };
        unsafe { check((), err)? };
        if p.is_null() {
            return Err(null_error("Crystal_GetCrystal"));
        }
        Ok(Crystal { ptr: p })
    }

    /// Add a copy of `crystal` to this array.
    pub fn add_crystal(&self, crystal: &Crystal) -> Result<()> {
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let rc = unsafe { sys::Crystal_AddCrystal(crystal.ptr, self.ptr, &mut err) };
        unsafe { check_status(rc, err, "Crystal_AddCrystal") }
    }

    /// Read crystal definitions from `file_name` into this array.
    pub fn read_file(&self, file_name: &str) -> Result<()> {
        let s = cstring(file_name)?;
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let rc = unsafe { sys::Crystal_ReadFile(s.as_ptr(), self.ptr, &mut err) };
        unsafe { check_status(rc, err, "Crystal_ReadFile") }
    }

    /// Names of the crystals in this array.
    pub fn crystals_list(&self) -> Result<Vec<String>> {
        let mut n: i32 = 0;
        let mut err: *mut sys::xrl_error = ptr::null_mut();
        let p = unsafe { sys::Crystal_GetCrystalsList(self.ptr, &mut n, &mut err) };
        unsafe { check((), err)? };
        Ok(unsafe { take_string_list(p, n) })
    }
}

impl Drop for CrystalArray {
    fn drop(&mut self) {
        unsafe { sys::Crystal_ArrayFree(self.ptr) };
    }
}

/// Names of all crystals in the built-in database.
pub fn crystal_get_crystals_list() -> Result<Vec<String>> {
    let mut n: i32 = 0;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let p = unsafe { sys::Crystal_GetCrystalsList(ptr::null_mut(), &mut n, &mut err) };
    unsafe { check((), err)? };
    Ok(unsafe { take_string_list(p, n) })
}

/// Read crystal definitions from `file_name` into the built-in crystal array.
/// Not thread-safe with respect to other accesses of the built-in array.
pub fn read_crystal_file(file_name: &str) -> Result<()> {
    let s = cstring(file_name)?;
    let mut err: *mut sys::xrl_error = ptr::null_mut();
    let rc = unsafe { sys::Crystal_ReadFile(s.as_ptr(), ptr::null_mut(), &mut err) };
    unsafe { check_status(rc, err, "Crystal_ReadFile") }
}
