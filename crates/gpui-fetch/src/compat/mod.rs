//! The places where the official `gpui` crate and `gpui-pre` differ, one module per flavor.

#[cfg(feature = "gpui")]
mod official;
#[cfg(all(feature = "gpui-pre", not(feature = "gpui")))]
mod pre;

#[cfg(feature = "gpui")]
pub use official::{StageElement, stage_element, update};
#[cfg(all(feature = "gpui-pre", not(feature = "gpui")))]
pub use pre::{StageElement, stage_element, update};
