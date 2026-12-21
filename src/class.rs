pub trait HasId {
    fn id(&self) -> u32;
}

#[derive(Debug, Clone)]
pub struct Todo {
    pub id: u32,
    pub project_id: u32,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct TodoProject {
    pub id: u32,
    pub title: String,
    pub description: Option<String>,
}

macro_rules! impl_has_id {
    ($($t:ty),*) => {
        $(impl HasId for $t {
            fn id(&self) -> u32 { self.id }
        })*
    };
}

impl_has_id!(Todo, TodoProject);
