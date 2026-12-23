// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, error::Error, rc::Rc};

mod class;
mod constant;
mod handlers;
mod help;
mod state;
mod storage;

use class::{Todo, TodoProject};

use crate::state::AppState;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let app = App::new()?;

    let (loaded_projects, loaded_todos) = storage::load_all()?;
    let todo_model = Rc::new(VecModel::from(
        loaded_todos.iter().map(TodoItem::from).collect::<Vec<_>>(),
    ));
    let project_model = Rc::new(VecModel::from(
        loaded_projects
            .iter()
            .map(Project::from)
            .collect::<Vec<_>>(),
    ));

    let todos: Rc<RefCell<Vec<Todo>>> = Rc::new(RefCell::new(loaded_todos));
    let projects: Rc<RefCell<Vec<TodoProject>>> = Rc::new(RefCell::new(loaded_projects));

    let logic = app.global::<Logic>();

    logic.set_app_name(SharedString::from(constant::APP_NAME));

    logic.set_todos(ModelRc::from(todo_model.clone()));
    logic.set_projects(ModelRc::from(project_model.clone()));

    if let Some(first) = project_model.row_data(0) {
        logic.set_current_project(first);
    }

    let app_state = AppState {
        todos,
        projects,
        todo_model,
        project_model,
    };
    handlers::register_all(&app_state, &app);

    logic.on_clamp(|s, max| s.chars().take(max as usize).collect::<String>().into());

    app.run()?;

    Ok(())
}
