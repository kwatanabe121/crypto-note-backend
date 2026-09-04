use toasty::Executor;

#[derive(Clone)]
pub struct ToastyRepositories<E: Executor> {
    pub executor: E,
}

impl<E: Executor> ToastyRepositories<E> {
    pub fn new(executor: E) -> Self {
        Self { executor }
    }
}
