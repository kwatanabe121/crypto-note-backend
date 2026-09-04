pub mod infrastructure;
pub mod presentation;
pub mod usecase;

pub fn models() -> toasty::ModelSet {
    toasty::models!(crate::*)
}
