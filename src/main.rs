// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, error::Error, rc::Rc};

mod todo;
use todo::Todo;

slint::include_modules!();

// Rust -> Slint
impl From<&Todo> for TodoItem {
    fn from(t: &Todo) -> Self {
        TodoItem {
            id: t.id as i32,
            title: SharedString::from(t.title.as_str()),
            description: SharedString::from(t.description.as_deref().unwrap_or("")),
            done: t.done,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let app = App::new()?;

    let todos: Rc<RefCell<Vec<Todo>>> = Rc::new(RefCell::new(vec![]));
    let model = Rc::new(VecModel::<TodoItem>::default());

    let logic = app.global::<Logic>();

    logic.set_todos(ModelRc::from(model.clone()));

    logic.on_add_todo({
        let (todos, model) = (todos.clone(), model.clone());
        move |title, description| {
            let title = title.trim();
            let description = description.trim();

            if title.is_empty() { return; }
    
            let mut list = todos.borrow_mut();
    
            let todo = Todo {
                id: list.last().map(|t| t.id + 1).unwrap_or(1),
                title: title.to_string(),
                description: (!description.is_empty()).then(|| description.to_string()),
                done: false,
            };
    
            model.push(TodoItem::from(&todo));
            list.push(todo);
        }
    });

    logic.on_toggle({
        let (todos, model) = (todos.clone(), model.clone());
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

    app.run()?;

    Ok(())
}
