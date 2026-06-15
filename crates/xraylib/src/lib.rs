//! Safe Rust bindings to [xraylib](https://github.com/tschoonj/xraylib), the C
//! library for X-ray–matter interaction data: cross sections, fluorescence
//! lines and yields, edge energies, atomic fundamental parameters, anomalous
//! and form factors, Compton profiles, compound and NIST databases,
//! radionuclides, and crystal diffraction.
//!
//! Every xraylib routine reports failure through an `xrl_error` out-parameter;
//! this crate maps that to [`Result`], returning [`Error`] on failure. All data
//! tables are compiled into the library, so functions work without any
//! initialization or runtime data files.
//!
//! ```
//! use xraylib::consts;
//!
//! // Iron: Z = 26
//! let w = xraylib::atomic_weight(26).unwrap();
//! assert!((w - 55.845).abs() < 0.01);
//!
//! // Fe Kα1 fluorescence line energy (keV)
//! let e = xraylib::line_energy(26, consts::KA1_LINE).unwrap();
//! assert!((e - 6.40).abs() < 0.05);
//! ```
//!
//! Identifier constants for shells, lines, and transitions live in [`consts`];
//! the complete raw binding set (including every `#define` and the unsafe FFI)
//! is re-exported as [`sys`].

pub use xraylib_sys as sys;

#[macro_use]
mod macros;

mod compound;
pub mod consts;
mod crystal;
mod error;
mod radionuclide;
mod scalar;

pub use compound::{
    CompoundData, CompoundDataNist, add_compound_data, atomic_number_to_symbol, compound_parser,
    get_compound_data_nist_by_index, get_compound_data_nist_by_name, get_compound_data_nist_list,
    symbol_to_atomic_number,
};
pub use crystal::{
    AtomicFactors, Crystal, CrystalArray, CrystalAtom, atomic_factors, crystal_get_crystals_list,
    read_crystal_file,
};
pub use error::{Error, ErrorCode};
pub use radionuclide::{
    RadioNuclideData, get_radionuclide_data_by_index, get_radionuclide_data_by_name,
    get_radionuclide_data_list,
};
pub use scalar::*;

/// Result alias for fallible xraylib calls.
pub type Result<T> = std::result::Result<T, Error>;

/// A complex number (real + imaginary parts), mirroring xraylib's `xrlComplex`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    /// Real part.
    pub re: f64,
    /// Imaginary part.
    pub im: f64,
}

impl Complex {
    /// Modulus `|z|`.
    pub fn abs(self) -> f64 {
        unsafe { sys::c_abs(self.into()) }
    }
}

impl std::ops::Mul for Complex {
    type Output = Complex;

    /// Complex multiplication via xraylib's `c_mul`.
    fn mul(self, rhs: Complex) -> Complex {
        Complex::from(unsafe { sys::c_mul(self.into(), rhs.into()) })
    }
}

impl From<sys::xrlComplex> for Complex {
    fn from(c: sys::xrlComplex) -> Self {
        Complex { re: c.re, im: c.im }
    }
}

impl From<Complex> for sys::xrlComplex {
    fn from(c: Complex) -> Self {
        sys::xrlComplex { re: c.re, im: c.im }
    }
}

/// Initialize xraylib. With statically baked data tables this is a no-op and
/// library functions work without it; provided for API parity.
pub fn init() {
    unsafe { sys::XRayInit() }
}
