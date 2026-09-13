pub trait RepositoriesInterface: Send {}

impl<T> RepositoriesInterface for T where T: Send {}
