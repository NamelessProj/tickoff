use serde::{Deserialize, Serialize};

pub trait HasId {
    fn id(&self) -> u32;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Todo {
    pub id: u32,
    pub project_id: u32,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub done: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TodoProject {
    pub id: u32,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub count_check: u32,
    pub count_uncheck: u32,
}

macro_rules! impl_has_id {
    ($($t:ty),*) => {
        $(impl HasId for $t {
            fn id(&self) -> u32 { self.id }
        })*
    };
}

impl_has_id!(Todo, TodoProject);
