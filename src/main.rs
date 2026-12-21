// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, error::Error, rc::Rc};

mod class;
mod constant;
mod help;
mod storage;

use class::{Todo, TodoProject};

slint::include_modules!();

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
        }
    }
}

/// Saves one project and logs failures instead of crashing the UI.
fn save(projects: &[TodoProject], todos: &[Todo], project_id: u32) {
    if let Err(e) = storage::save_project(projects, todos, project_id) {
        eprintln!("Could not save project {project_id}: {e}");
    }
}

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

    logic.on_add_todo({
        let (todos, projects, model) = (todos.clone(), projects.clone(), todo_model.clone());
        move |project_id, title, description| {
            let title = title.trim();
            let description = description.trim();

            if title.is_empty() {
                return;
            }

            let mut list = todos.borrow_mut();

            let todo = Todo {
                id: help::get_id(&list),
                project_id: project_id as u32,
                title: title.to_string(),
                description: (!description.is_empty()).then(|| description.to_string()),
                done: false,
            };

            model.push(TodoItem::from(&todo));
            list.push(todo);
            save(&projects.borrow(), &list, project_id as u32);
        }
    });

    logic.on_toggle({
        let (todos, projects, model) = (todos.clone(), projects.clone(), todo_model.clone());
        move |todo_id| {
            let mut list = todos.borrow_mut();

            if let Some((index, t)) = list
                .iter_mut()
                .enumerate()
                .find(|(_, t)| t.id as i32 == todo_id)
            {
                t.done = !t.done;
                model.set_row_data(index, TodoItem::from(&*t));
                let project_id = t.project_id;
                save(&projects.borrow(), &list, project_id);
            }
        }
    });

    logic.on_add_project({
        let (projects, todos, model) = (projects.clone(), todos.clone(), project_model.clone());
        let app_weak = app.as_weak();
        move |title, description| {
            let mut project_list = projects.borrow_mut();

            let project = TodoProject {
                id: help::get_id(&project_list),
                title: title.to_string(),
                description: (!description.is_empty()).then(|| description.to_string()),
            };

            let id = project.id;

            let item = Project::from(&project);
            model.push(item.clone());
            project_list.push(project);
            save(&project_list, &todos.borrow(), id);
            drop(project_list);

            if let Some(app) = app_weak.upgrade() {
                app.global::<Logic>().set_current_project(item);
            }
        }
    });

    logic.on_clamp(|s, max| s.chars().take(max as usize).collect::<String>().into());

    app.run()?;

    Ok(())
}
