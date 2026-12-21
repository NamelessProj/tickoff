// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, error::Error, rc::Rc};

mod class;
mod help;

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

fn main() -> Result<(), Box<dyn Error>> {
    let app = App::new()?;

    let todos: Rc<RefCell<Vec<Todo>>> = Rc::new(RefCell::new(vec![]));
    let todo_model = Rc::new(VecModel::<TodoItem>::default());

    let projects: Rc<RefCell<Vec<TodoProject>>> = Rc::new(RefCell::new(vec![]));
    let project_model = Rc::new(VecModel::<Project>::default());

    let logic = app.global::<Logic>();

    logic.set_todos(ModelRc::from(todo_model.clone()));
    logic.set_projects(ModelRc::from(project_model.clone()));

    logic.on_add_todo({
        let (todos, model) = (todos.clone(), todo_model.clone());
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
        }
    });

    logic.on_toggle({
        let (todos, model) = (todos.clone(), todo_model.clone());
        move |todo_id| {
            let mut list = todos.borrow_mut();

            if let Some((index, t)) = list
                .iter_mut()
                .enumerate()
                .find(|(_, t)| t.id as i32 == todo_id)
            {
                t.done = !t.done;
                model.set_row_data(index, TodoItem::from(&*t));
            }
        }
    });

    logic.on_add_project({
        let (projects, model) = (projects.clone(), project_model.clone());
        let app_weak = app.as_weak();
        move |title, description| {
            let mut project_list = projects.borrow_mut();

            let project = TodoProject {
                id: help::get_id(&project_list),
                title: title.to_string(),
                description: (!description.is_empty()).then(|| description.to_string()),
            };

            let item = Project::from(&project);
            model.push(item.clone());
            project_list.push(project);

            if let Some(app) = app_weak.upgrade() {
                app.global::<Logic>().set_current_project(item);
            }
        }
    });

    logic.on_clamp(|s, max| s.chars().take(max as usize).collect::<String>().into());

    app.run()?;

    Ok(())
}
