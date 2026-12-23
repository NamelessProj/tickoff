use slint::{SharedString, VecModel};
use std::{cell::RefCell, rc::Rc};

use crate::{
    Project, TodoItem,
    class::{Todo, TodoProject},
};

// Rust -> Slint
impl From<&Todo> for TodoItem {
    fn from(t: &Todo) -> Self {
        TodoItem {
            id: t.id as i32,
            project_id: t.project_id as i32,
            title: SharedString::from(t.title.as_str()),
            description: SharedString::from(t.description.as_deref().unwrap_or("")),
            done: t.done,
        }
    }
}

impl From<&TodoProject> for Project {
    fn from(t: &TodoProject) -> Self {
        Project {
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
    pub projects: Rc<RefCell<Vec<TodoProject>>>,
    pub todo_model: Rc<VecModel<TodoItem>>,
    pub project_model: Rc<VecModel<Project>>,
}
