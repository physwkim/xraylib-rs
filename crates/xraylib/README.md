# xraylib

Safe Rust bindings to [xraylib](https://github.com/tschoonj/xraylib), the C
library for X-ray–matter interaction data: cross sections (photoelectric,
Rayleigh, Compton, total), fluorescence line and edge energies, fluorescence
yields, atomic fundamental parameters, and more.

All data tables are compiled into the library, so functions work without any
initialization or runtime data files. Fallible routines return
[`Result`](https://doc.rust-lang.org/std/result/), mapping xraylib's
`xrl_error` to a typed [`Error`].

```rust
use xraylib::consts;

let w = xraylib::atomic_weight(26)?;                   // Fe: 55.845 g/mol
let cs = xraylib::cs_total(29, 10.0)?;                 // Cu @ 10 keV, cm²/g
let ka1 = xraylib::line_energy(26, consts::KL3_LINE)?; // Fe Kα1 ≈ 6.40 keV
# Ok::<(), xraylib::Error>(())
```

See the [workspace README](https://github.com/physwkim/xraylib-rs) for build
details. Licensed under MIT OR Apache-2.0; xraylib itself is BSD-3-Clause
(© Tom Schoonjans and contributors).
