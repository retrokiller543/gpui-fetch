#[cfg(feature = "gpui")]
mod official;
#[cfg(all(feature = "gpui-pre", not(feature = "gpui")))]
mod pre;

#[cfg(feature = "gpui")]
pub use official::{StageElement, stage_element};
#[cfg(all(feature = "gpui-pre", not(feature = "gpui")))]
pub use pre::{StageElement, stage_element};
