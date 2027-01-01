//! The only code that pays a seller, plus refunds. Design: section 5.9.
//! Tasks: C-11, C-14.
//!
//! To build:
//! - `pay_accepted()`, used by review, resolve and raise_acceptance
//! - write state, then transfer, then emit
