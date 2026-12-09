//! Coverage-exception audit macros extracted from `types_error`:
//! `types_error` is depended on by ~800 crates, so any edit inside it
//! rebuilds most of the workspace (measured: touching a 54-line leaf
//! file there rebuilt 767/873 check-fast units). The audit macros are
//! the only piece nothing inside `types_error` uses, so they live here;
//! touching this crate rebuilds only its direct users.

pub mod exceptions;
