pub mod infrastructure;
pub mod presentation;
pub mod usecase;
pub mod utility;

pub fn models() -> toasty::ModelSet {
    toasty::models!(crate::*)
}
