#[cfg(feature = "critical-section")]
mod critical_section_impl;
#[cfg(feature = "critical-section")]
pub use critical_section_impl::Xl9555Shared;
