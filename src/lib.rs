//! Windows utilities

pub mod prelude {
    pub use windows::core::{Error, PCWSTR};

    #[cfg(feature = "console")]
    pub use crate::console::prelude::*;
    #[cfg(feature = "dialog")]
    pub use crate::dialog::prelude::*;
    #[cfg(feature = "io")]
    pub use crate::io::prelude::*;
}

#[cfg(feature = "console")]
pub mod console;
#[cfg(feature = "dialog")]
pub mod dialog;
#[cfg(feature = "io")]
pub mod io;
pub mod string;
#[cfg(feature = "log")]
#[macro_use]
pub mod tracing;
#[cfg(feature = "log")]
pub mod time;
