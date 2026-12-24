use slint::{SharedString, VecModel};
use std::{cell::RefCell, rc::Rc};

use crate::{
    ProjectSlint, TodoSlint,
    class::{Project, Todo},
};

// Rust -> Slint
impl From<&Todo> for TodoSlint {
    fn from(t: &Todo) -> Self {
        TodoSlint {
            id: t.id as i32,
            project_id: t.project_id as i32,
            title: SharedString::from(t.title.as_str()),
            description: SharedString::from(t.description.as_deref().unwrap_or("")),
            done: t.done,
        }
    }
}

impl From<&Project> for ProjectSlint {
    fn from(t: &Project) -> Self {
        ProjectSlint {
            id: t.id as i32,
            title: SharedString::from(t.title.as_str()),
            description: SharedString::from(t.description.as_deref().unwrap_or("")),
            count_check: t.count_check as i32,
            count_uncheck: t.count_uncheck as i32,
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub todos: Rc<RefCell<Vec<Todo>>>,
    pub projects: Rc<RefCell<Vec<Project>>>,
    pub todo_model: Rc<VecModel<TodoSlint>>,
    pub project_model: Rc<VecModel<ProjectSlint>>,
}
