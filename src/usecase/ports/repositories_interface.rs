use crate::usecase::ports::notes_repository_interface::NotesRepositoryInterface;

pub trait RepositoriesInterface: NotesRepositoryInterface + Send {}

impl<T> RepositoriesInterface for T where T: NotesRepositoryInterface + Send {}
